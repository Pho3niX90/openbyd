//! TLS for the one broker whose certificate BYD let expire (pyBYD's
//! `_build_tls_context`).
//!
//! The certificate of `nxmqoversea-tr.byd.auto` ran out on 2025-10-20, and
//! its chain ends in a root that newer certificate stores have dropped. For
//! that host alone ([`ignores_certificate_expiry`]) the expiry is ignored
//! and the root trusted. Chain, signatures and host name are still checked,
//! otherwise anyone in between could collect the MQTT login.
//!
//! Remove this once BYD replaces the certificate; a warning is logged when
//! that happens.
//!
//! [`ignores_certificate_expiry`]: openbyd_protocol::mqtt::ignores_certificate_expiry

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use rustls::client::WebPkiServerVerifier;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, Error, RootCertStore, SignatureScheme,
};

/// DigiCert Global Root CA, valid until 2031-11-10.
const DIGICERT_GLOBAL_ROOT_CA: &str = "\
-----BEGIN CERTIFICATE-----
MIIDrzCCApegAwIBAgIQCDvgVpBCRrGhdWrJWZHHSjANBgkqhkiG9w0BAQUFADBh
MQswCQYDVQQGEwJVUzEVMBMGA1UEChMMRGlnaUNlcnQgSW5jMRkwFwYDVQQLExB3
d3cuZGlnaWNlcnQuY29tMSAwHgYDVQQDExdEaWdpQ2VydCBHbG9iYWwgUm9vdCBD
QTAeFw0wNjExMTAwMDAwMDBaFw0zMTExMTAwMDAwMDBaMGExCzAJBgNVBAYTAlVT
MRUwEwYDVQQKEwxEaWdpQ2VydCBJbmMxGTAXBgNVBAsTEHd3dy5kaWdpY2VydC5j
b20xIDAeBgNVBAMTF0RpZ2lDZXJ0IEdsb2JhbCBSb290IENBMIIBIjANBgkqhkiG
9w0BAQEFAAOCAQ8AMIIBCgKCAQEA4jvhEXLeqKTTo1eqUKKPC3eQyaKl7hLOllsB
CSDMAZOnTjC3U/dDxGkAV53ijSLdhwZAAIEJzs4bg7/fzTtxRuLWZscFs3YnFo97
nh6Vfe63SKMI2tavegw5BmV/Sl0fvBf4q77uKNd0f3p4mVmFaG5cIzJLv07A6Fpt
43C/dxC//AH2hdmoRBBYMql1GNXRor5H4idq9Joz+EkIYIvUX7Q6hL+hqkpMfT7P
T19sdl6gSzeRntwi5m3OFBqOasv+zbMUZBfHWymeMr/y7vrTC0LUq7dBMtoM1O/4
gdW7jVg/tRvoSSiicNoxBN33shbyTApOB6jtSj1etX+jkMOvJwIDAQABo2MwYTAO
BgNVHQ8BAf8EBAMCAYYwDwYDVR0TAQH/BAUwAwEB/zAdBgNVHQ4EFgQUA95QNVbR
TLtm8KPiGxvDl7I90VUwHwYDVR0jBBgwFoAUA95QNVbRTLtm8KPiGxvDl7I90VUw
DQYJKoZIhvcNAQEFBQADggEBAMucN6pIExIK+t1EnE9SsPTfrgT1eXkIoyQY/Esr
hMAtudXH/vTBH1jLuG2cenTnmCmrEbXjcKChzUyImZOMkXDiqw8cvpOp/2PV5Adg
06O/nVsJ8dWO41P0jmP6P6fbtGbfYmbW0W5BjfIttep3Sp+dWOIrWcBAI+0tKIJF
PnlUkiaY4IBIqDfv8NZ5YBberOgOzW6sRBc4L0na4UU+Krk2U886UAb3LujEV0ls
YSEY1QSteDwsOoBrp+uvFRTp2InBuThs4pFsiv9kuXclVzDAGySj4dzp30d8tbQk
CAUw7C29C79Fv1C5qfPrmAESrciIxpg0X40KPMbp1ZWVbd4=
-----END CERTIFICATE-----
";

/// The configuration for a broker whose certificate has expired, built once:
/// `platform_roots` (none is fine, the broker needs only its own root) and
/// [`DIGICERT_GLOBAL_ROOT_CA`], with the expiry ignored.
pub(super) fn expired_broker_tls(
    platform_roots: impl FnOnce() -> RootCertStore,
) -> Result<Arc<ClientConfig>, String> {
    static CONFIG: OnceLock<Result<Arc<ClientConfig>, String>> = OnceLock::new();
    CONFIG
        .get_or_init(|| {
            let mut roots = platform_roots();
            let root = CertificateDer::from_pem_slice(DIGICERT_GLOBAL_ROOT_CA.as_bytes())
                .map_err(|error| error.to_string())?;
            roots.add(root).map_err(|error| error.to_string())?;
            ignore_expiry_config(roots)
        })
        .clone()
}

/// A client configuration trusting `roots` that ignores a certificate's expiry.
fn ignore_expiry_config(roots: RootCertStore) -> Result<Arc<ClientConfig>, String> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let verifier = IgnoreExpiry::new(roots)?;
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|error| error.to_string())?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier))
        .with_no_client_auth();
    Ok(Arc::new(config))
}

/// rustls' own verifier, except that an expired certificate is judged as of
/// the moment it expired: everything but the expiry is checked as usual.
#[derive(Debug)]
struct IgnoreExpiry {
    inner: Arc<WebPkiServerVerifier>,
    /// Whether the warning about a renewed certificate was logged. pyBYD logs
    /// it once per connection; here once per process, which may hold
    /// thousands of them.
    renewal_logged: AtomicBool,
}

impl IgnoreExpiry {
    fn new(roots: RootCertStore) -> Result<Self, String> {
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let inner = WebPkiServerVerifier::builder_with_provider(Arc::new(roots), provider)
            .build()
            .map_err(|error| error.to_string())?;
        Ok(Self {
            inner,
            renewal_logged: AtomicBool::new(false),
        })
    }

    /// Says once that BYD has renewed the certificate, so this module can go
    /// (pyBYD's `_warn_if_cert_renewed`).
    fn warn_renewed(&self, server_name: &ServerName<'_>) {
        if !self.renewal_logged.swap(true, Ordering::Relaxed) {
            log::warn!(
                "BYD has renewed the certificate on {}, so openbyd no longer needs to ignore its \
                 expiry. Please let us know at https://github.com/Pho3niX90/openbyd/issues so we \
                 can update the code",
                server_name.to_str()
            );
        }
    }
}

impl ServerCertVerifier for IgnoreExpiry {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        let verify_at = |time| {
            self.inner.verify_server_cert(
                end_entity,
                intermediates,
                server_name,
                ocsp_response,
                time,
            )
        };
        match verify_at(now) {
            Err(Error::InvalidCertificate(CertificateError::ExpiredContext {
                not_after, ..
            })) => verify_at(not_after),
            Ok(verified) => {
                self.warn_renewed(server_name);
                Ok(verified)
            }
            refused => refused,
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        self.inner.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        self.inner.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.inner.supported_verify_schemes()
    }
}

#[cfg(test)]
mod tests {
    use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair, date_time_ymd};
    use rustls::pki_types::PrivateKeyDer;
    use rustls::{ClientConnection, ServerConfig, ServerConnection, SupportedProtocolVersion};

    use super::*;

    const HOST: &str = "nxmqoversea-tr.byd.auto";

    /// A certificate authority made for one test.
    struct Authority {
        issuer: Issuer<'static, KeyPair>,
        cert: CertificateDer<'static>,
    }

    impl Authority {
        fn new() -> Self {
            let key = KeyPair::generate().unwrap();
            let mut params = CertificateParams::new(Vec::new()).unwrap();
            params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
            let cert = params.self_signed(&key).unwrap().der().clone();
            Self {
                issuer: Issuer::new(params, key),
                cert,
            }
        }

        fn roots(&self) -> RootCertStore {
            let mut roots = RootCertStore::empty();
            roots.add(self.cert.clone()).unwrap();
            roots
        }

        /// A certificate for `*.byd.auto`, as BYD's, valid between two years.
        fn issue(&self, from: i32, to: i32) -> (CertificateDer<'static>, PrivateKeyDer<'static>) {
            let key = KeyPair::generate().unwrap();
            let mut params = CertificateParams::new(vec!["*.byd.auto".to_owned()]).unwrap();
            params.not_before = date_time_ymd(from, 1, 1);
            params.not_after = date_time_ymd(to, 1, 1);
            let cert = params.signed_by(&key, &self.issuer).unwrap();
            let key = PrivateKeyDer::Pkcs8(key.serialize_der().into());
            (cert.der().clone(), key)
        }
    }

    fn verify(
        verifier: &IgnoreExpiry,
        cert: &CertificateDer<'_>,
        host: &'static str,
    ) -> Result<(), Error> {
        let name = ServerName::try_from(host).unwrap();
        verifier
            .verify_server_cert(cert, &[], &name, &[], UnixTime::now())
            .map(drop)
    }

    fn renewed(verifier: &IgnoreExpiry) -> bool {
        verifier.renewal_logged.load(Ordering::Relaxed)
    }

    #[test]
    fn only_the_expiry_is_ignored() {
        let authority = Authority::new();
        let verifier = IgnoreExpiry::new(authority.roots()).unwrap();
        let (expired, _) = authority.issue(2020, 2021);
        assert_eq!(verify(&verifier, &expired, HOST), Ok(()));

        assert!(matches!(
            verify(&verifier, &expired, "emq.example.com"),
            Err(Error::InvalidCertificate(
                CertificateError::NotValidForNameContext { .. }
            ))
        ));
        // The same names, from an authority nobody trusts.
        let (forged, _) = Authority::new().issue(2020, 2021);
        assert!(matches!(
            verify(&verifier, &forged, HOST),
            Err(Error::InvalidCertificate(
                CertificateError::UnknownIssuer | CertificateError::BadSignature
            ))
        ));
        let (future, _) = authority.issue(2090, 2091);
        assert!(matches!(
            verify(&verifier, &future, HOST),
            Err(Error::InvalidCertificate(
                CertificateError::NotValidYetContext { .. }
            ))
        ));
        assert!(!renewed(&verifier));
    }

    #[test]
    fn a_renewed_certificate_is_noticed() {
        let authority = Authority::new();
        let verifier = IgnoreExpiry::new(authority.roots()).unwrap();
        let (valid, _) = authority.issue(2020, 2090);
        assert!(verify(&verifier, &valid, "emq.example.com").is_err());
        assert!(!renewed(&verifier));
        assert_eq!(verify(&verifier, &valid, HOST), Ok(()));
        assert!(renewed(&verifier));
        assert_eq!(verify(&verifier, &valid, HOST), Ok(()));
    }

    /// Runs a whole handshake in memory.
    fn handshake(
        client: Arc<ClientConfig>,
        cert: CertificateDer<'static>,
        key: PrivateKeyDer<'static>,
        version: &'static SupportedProtocolVersion,
    ) -> Result<(), Error> {
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let server = ServerConfig::builder_with_provider(provider)
            .with_protocol_versions(&[version])
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![cert], key)
            .unwrap();
        let mut server = ServerConnection::new(Arc::new(server)).unwrap();
        let mut client = ClientConnection::new(client, HOST.try_into().unwrap()).unwrap();
        while client.is_handshaking() || server.is_handshaking() {
            let mut wire = Vec::new();
            client.write_tls(&mut wire).unwrap();
            server.read_tls(&mut wire.as_slice()).unwrap();
            server.process_new_packets()?;
            let mut wire = Vec::new();
            server.write_tls(&mut wire).unwrap();
            client.read_tls(&mut wire.as_slice()).unwrap();
            client.process_new_packets()?;
        }
        Ok(())
    }

    #[test]
    fn a_connection_to_an_expired_broker_works() {
        let authority = Authority::new();
        for version in [&rustls::version::TLS12, &rustls::version::TLS13] {
            let (cert, key) = authority.issue(2020, 2021);
            let config = ignore_expiry_config(authority.roots()).unwrap();
            assert_eq!(handshake(config, cert, key, version), Ok(()));

            // Any other broker's configuration refuses the same certificate.
            let (cert, key) = authority.issue(2020, 2021);
            let config = super::super::client_config(authority.roots()).unwrap();
            assert!(handshake(config, cert, key, version).is_err());
            // And this one a certificate from an authority it does not trust.
            let (cert, key) = Authority::new().issue(2020, 2021);
            let config = ignore_expiry_config(authority.roots()).unwrap();
            assert!(handshake(config, cert, key, version).is_err());
        }
    }

    #[test]
    fn the_dropped_root_is_trusted() {
        let root = CertificateDer::from_pem_slice(DIGICERT_GLOBAL_ROOT_CA.as_bytes()).unwrap();
        // DigiCert Global Root CA's serial number, 083BE056904246B1A1756AC95991C74A.
        let serial = 0x083B_E056_9042_46B1_A175_6AC9_5991_C74A_u128.to_be_bytes();
        assert!(root.windows(serial.len()).any(|bytes| bytes == serial));
        // No platform certificates are needed, and the configuration is made once.
        let config = expired_broker_tls(RootCertStore::empty).unwrap();
        let again = expired_broker_tls(|| unreachable!("made once")).unwrap();
        assert!(Arc::ptr_eq(&config, &again));
        assert!(IgnoreExpiry::new(RootCertStore::empty()).is_err());
    }
}
