// Log in, list the account's cars and read each one's battery, range and position.
//
// Run it against BYD with your own account:
//
//     BYD_USERNAME=you@example.com BYD_PASSWORD=... npm start
//
// Without BYD_USERNAME it runs against openbyd's fake BYD server on 127.0.0.1,
// which needs the add-on built with the fake server (see README.md).
//
// It only reads: it sends no command to a car.

import { BydApiError, BydAuthenticationError, Client, type ClientOptions } from "openbyd";
import { FakeServer, hasTesting } from "openbyd/testing";

const DEMO_USERNAME = "user@example.com";
const DEMO_PASSWORD = "secret";

/** Start the fake BYD server with one demo car. */
function startFakeServer(): FakeServer {
  if (!hasTesting) {
    console.error(
      "Set BYD_USERNAME and BYD_PASSWORD to use your BYD account. The demo mode needs the add-on " +
        "built with the fake server: `npm run build:native -- --testing` in bindings/node.",
    );
    process.exit(1);
  }
  const server = new FakeServer([{ username: DEMO_USERNAME, password: DEMO_PASSWORD }]);
  server.reply("/app/account/getAllListByUserId", {
    data: [{ vin: "TESTVIN0000000001", modelName: "SEALION 7" }],
  });
  // A realtime or GPS read is a request that the car answers a moment later: the
  // client sends the trigger, then polls for the result.
  server.reply("/vehicleInfo/vehicle/vehicleRealTimeRequest", { data: { requestSerial: "DEMO-RT" } });
  server.reply("/vehicleInfo/vehicle/vehicleRealTimeResult", {
    data: { onlineState: 1, elecPercent: 78, enduranceMileage: 412, totalMileage: 12345 },
  });
  server.reply("/control/getGpsInfo", { data: { requestSerial: "DEMO-GPS" } });
  server.reply("/control/getGpsInfoResult", { data: { latitude: 52.0, longitude: 4.0, speed: 0.0 } });
  return server;
}

async function run(options: ClientOptions): Promise<void> {
  using client = new Client(options);
  await client.login();
  const vehicles = await client.getVehicles();
  console.log(`${vehicles.length} vehicle(s)`);
  for (const vehicle of vehicles) {
    console.log(`\n${vehicle.vin}  ${vehicle.model_name ?? ""}`);
    try {
      const realtime = await client.getVehicleRealtime(vehicle.vin);
      console.log(`  battery   ${realtime.elec_percent} %`);
      console.log(`  range     ${realtime.endurance_mileage} km`);
      console.log(`  odometer  ${realtime.total_mileage} km`);
      const gps = await client.getGpsInfo(vehicle.vin);
      console.log(`  position  ${gps.latitude}, ${gps.longitude}`);
    } catch (error) {
      // BYD refused the read (the car is asleep, the feature is missing, ...).
      if (error instanceof BydApiError) console.log(`  BYD said ${error.code} at ${error.endpoint}`);
      else throw error;
    }
  }
}

async function main(): Promise<void> {
  const username = process.env.BYD_USERNAME;
  let server: FakeServer | undefined;
  let options: ClientOptions;
  if (username) {
    options = { username, password: process.env.BYD_PASSWORD ?? "" };
    if (process.env.BYD_COUNTRY) options.countryCode = process.env.BYD_COUNTRY;
  } else {
    console.log("BYD_USERNAME is not set: using the fake BYD server.");
    server = startFakeServer();
    options = { username: DEMO_USERNAME, password: DEMO_PASSWORD, baseUrl: server.url, mqttEnabled: false };
  }
  try {
    await run(options);
  } catch (error) {
    if (error instanceof BydAuthenticationError) {
      console.error(`Login failed: BYD said ${error.code}`);
      process.exitCode = 1;
    } else {
      throw error;
    }
  } finally {
    server?.stop();
  }
}

await main();
