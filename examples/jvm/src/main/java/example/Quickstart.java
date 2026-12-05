package example;

import io.github.pho3nix90.openbyd.BydApiException;
import io.github.pho3nix90.openbyd.BydAuthenticationException;
import io.github.pho3nix90.openbyd.Client;
import io.github.pho3nix90.openbyd.model.BydConfig;
import io.github.pho3nix90.openbyd.model.GpsInfo;
import io.github.pho3nix90.openbyd.model.Vehicle;
import io.github.pho3nix90.openbyd.model.VehicleRealtimeData;
import io.github.pho3nix90.openbyd.testing.Account;
import io.github.pho3nix90.openbyd.testing.FakeServer;
import io.github.pho3nix90.openbyd.testing.Reply;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ExecutionException;

/**
 * Logs in, lists the account's cars and reads each one's battery, range and position.
 *
 * <p>Run it against BYD with your own account by setting {@code BYD_USERNAME} and {@code
 * BYD_PASSWORD}. Without {@code BYD_USERNAME} it runs against openbyd's fake BYD server on
 * 127.0.0.1, which needs the native library built with the fake server (see README.md).
 *
 * <p>It only reads: it sends no command to a car.
 */
public final class Quickstart {
    static final String DEMO_USERNAME = "user@example.com";
    static final String DEMO_PASSWORD = "secret";

    public static void main(String[] args) throws Exception {
        String username = System.getenv("BYD_USERNAME");
        FakeServer server = null;
        BydConfig config;
        if (username != null && !username.isEmpty()) {
            String password = System.getenv("BYD_PASSWORD");
            config = new BydConfig(username, password == null ? "" : password);
            String country = System.getenv("BYD_COUNTRY");
            if (country != null && !country.isEmpty()) {
                config.countryCode(country);
            }
        } else {
            System.out.println("BYD_USERNAME is not set: using the fake BYD server.");
            server = startFakeServer();
            config = new BydConfig(DEMO_USERNAME, DEMO_PASSWORD).baseUrl(server.url()).mqttEnabled(false);
        }
        try {
            run(config);
        } catch (ExecutionException failed) {
            if (failed.getCause() instanceof BydAuthenticationException error) {
                System.err.println("Login failed: BYD said " + error.code());
                System.exit(1);
            }
            throw failed;
        } finally {
            if (server != null) {
                server.close();
            }
        }
    }

    static void run(BydConfig config) throws Exception {
        try (Client client = new Client(config)) {
            client.login().get();
            List<Vehicle> vehicles = client.getVehicles().get();
            System.out.println(vehicles.size() + " vehicle(s)");
            for (Vehicle vehicle : vehicles) {
                System.out.println();
                System.out.println(vehicle.vin() + "  " + vehicle.modelName());
                try {
                    VehicleRealtimeData realtime = client.getVehicleRealtime(vehicle.vin()).get();
                    System.out.println("  battery   " + realtime.elecPercent() + " %");
                    System.out.println("  range     " + realtime.enduranceMileage() + " km");
                    System.out.println("  odometer  " + realtime.totalMileage() + " km");
                    GpsInfo gps = client.getGpsInfo(vehicle.vin()).get();
                    System.out.println("  position  " + gps.latitude() + ", " + gps.longitude());
                } catch (ExecutionException failed) {
                    // BYD refused the read (the car is asleep, the feature is missing, ...).
                    if (failed.getCause() instanceof BydApiException error) {
                        System.out.println("  BYD said " + error.code() + " at " + error.endpoint());
                    } else {
                        throw failed;
                    }
                }
            }
        }
    }

    /** Starts the fake BYD server with one demo car. */
    static FakeServer startFakeServer() {
        if (!FakeServer.isAvailable()) {
            System.err.println("Set BYD_USERNAME and BYD_PASSWORD to use your BYD account. The demo mode needs"
                    + " the native library built with the fake server:"
                    + " `cargo build -p openbyd-capi --features testing` in the repository.");
            System.exit(1);
        }
        FakeServer server = new FakeServer(new Account(DEMO_USERNAME, DEMO_PASSWORD));
        server.reply(
                "/app/account/getAllListByUserId",
                Reply.data(List.of(Map.of("vin", "TESTVIN0000000001", "modelName", "SEALION 7"))));
        // A realtime or GPS read is a request that the car answers a moment later: the
        // client sends the trigger, then polls for the result.
        server.reply("/vehicleInfo/vehicle/vehicleRealTimeRequest", Reply.data(Map.of("requestSerial", "DEMO-RT")));
        server.reply(
                "/vehicleInfo/vehicle/vehicleRealTimeResult",
                Reply.data(Map.of("onlineState", 1, "elecPercent", 78, "enduranceMileage", 412, "totalMileage", 12345)));
        server.reply("/control/getGpsInfo", Reply.data(Map.of("requestSerial", "DEMO-GPS")));
        server.reply(
                "/control/getGpsInfoResult", Reply.data(Map.of("latitude", 52.0, "longitude", 4.0, "speed", 0.0)));
        return server;
    }

    private Quickstart() {}
}
