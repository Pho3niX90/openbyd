//! Logs in, lists the account's cars and reads each one's battery, range and position.
//!
//! Run it against BYD with your own account:
//!
//! ```text
//! BYD_USERNAME=you@example.com BYD_PASSWORD=... cargo run -p openbyd-client --example quickstart
//! ```
//!
//! Without `BYD_USERNAME` it runs against openbyd's fake BYD server on 127.0.0.1,
//! which needs the feature `testing`:
//!
//! ```text
//! cargo run -p openbyd-client --features testing --example quickstart
//! ```
//!
//! It only reads: it sends no command to a car.

use openbyd_client::client::BydClient;
use openbyd_client::env::ClientEnv;
use openbyd_client::http::HttpPool;
use openbyd_protocol::config::BydConfig;
use openbyd_protocol::error::{Error, ErrorKind};

#[tokio::main]
async fn main() -> std::process::ExitCode {
    // Kept alive for as long as the client uses it.
    let mut _server = None;
    let config = match std::env::var("BYD_USERNAME") {
        Ok(username) if !username.is_empty() => {
            let password = std::env::var("BYD_PASSWORD").unwrap_or_default();
            let mut config = BydConfig::new(&username, &password);
            if let Ok(country) = std::env::var("BYD_COUNTRY")
                && !country.is_empty()
            {
                config.country_code = country;
            }
            config
        }
        _ => {
            println!("BYD_USERNAME is not set: using the fake BYD server.");
            let Some((server, config)) = demo::start().await else {
                eprintln!(
                    "Set BYD_USERNAME and BYD_PASSWORD to use your BYD account. The demo mode needs \
                     the feature `testing`: cargo run -p openbyd-client --features testing --example quickstart"
                );
                return std::process::ExitCode::FAILURE;
            };
            _server = Some(server);
            config
        }
    };

    match run(config).await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) if error.is_a(ErrorKind::BydAuthenticationError) => {
            eprintln!("Login failed: BYD said {}", error.code());
            std::process::ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}

async fn run(config: BydConfig) -> Result<(), Error> {
    let pool = HttpPool::new(); // one per process, shared by every client
    let client = BydClient::connect(config, &pool);
    client.login().await?;
    let vehicles = client.get_vehicles().await?;
    println!("{} vehicle(s)", vehicles.len());
    for vehicle in &vehicles {
        println!("\n{}  {}", vehicle.vin, vehicle.model_name);
        if let Err(error) = read_car(&client, &vehicle.vin).await {
            // BYD refused the read (the car is asleep, the feature is missing, ...).
            if !error.is_a(ErrorKind::BydApiError) || error.is_a(ErrorKind::BydAuthenticationError)
            {
                return Err(error);
            }
            println!("  BYD said {} at {}", error.code(), error.endpoint());
        }
    }
    client.async_close();
    Ok(())
}

async fn read_car<E: ClientEnv>(client: &BydClient<E>, vin: &str) -> Result<(), Error> {
    let realtime = client.get_vehicle_realtime(vin, Default::default()).await?;
    println!("  battery   {} %", show(realtime.elec_percent));
    println!("  range     {} km", show(realtime.endurance_mileage));
    println!("  odometer  {} km", show(realtime.total_mileage));
    let gps = client.get_gps_info(vin, Default::default()).await?;
    println!(
        "  position  {}, {}",
        show(gps.latitude),
        show(gps.longitude)
    );
    Ok(())
}

/// A value BYD may leave out, or `-` when it did.
fn show(value: Option<f64>) -> String {
    value.map_or_else(|| "-".to_owned(), |value| value.to_string())
}

#[cfg(feature = "testing")]
mod demo {
    use openbyd_client::testing::{Account, FakeBydServer, Reply};
    use openbyd_protocol::config::BydConfig;
    use serde_json::json;

    const USERNAME: &str = "user@example.com";
    const PASSWORD: &str = "secret";

    /// Starts the fake BYD server with one demo car, and a config that points at it.
    pub async fn start() -> Option<(FakeBydServer, BydConfig)> {
        let server = FakeBydServer::start([Account::new(USERNAME, PASSWORD)])
            .await
            .expect("the fake server starts");
        server.reply(
            "/app/account/getAllListByUserId",
            Reply::Data(json!([{"vin": "TESTVIN0000000001", "modelName": "SEALION 7"}])),
        );
        // A realtime or GPS read is a request that the car answers a moment later: the
        // client sends the trigger, then polls for the result.
        server.reply(
            "/vehicleInfo/vehicle/vehicleRealTimeRequest",
            Reply::Data(json!({"requestSerial": "DEMO-RT"})),
        );
        server.reply(
            "/vehicleInfo/vehicle/vehicleRealTimeResult",
            Reply::Data(json!({
                "onlineState": 1, "elecPercent": 78, "enduranceMileage": 412, "totalMileage": 12345,
            })),
        );
        server.reply(
            "/control/getGpsInfo",
            Reply::Data(json!({"requestSerial": "DEMO-GPS"})),
        );
        server.reply(
            "/control/getGpsInfoResult",
            Reply::Data(json!({"latitude": 52.0, "longitude": 4.0, "speed": 0.0})),
        );
        let mut config = BydConfig::new(USERNAME, PASSWORD);
        config.base_url = server.url();
        config.mqtt_enabled = false;
        Some((server, config))
    }
}

#[cfg(not(feature = "testing"))]
mod demo {
    use openbyd_protocol::config::BydConfig;

    /// Built without the fake server.
    pub async fn start() -> Option<((), BydConfig)> {
        None
    }
}
