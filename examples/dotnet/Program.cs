// Logs in, lists the account's cars and reads each one's battery, range and position.
//
// Run it against BYD with your own account:
//
//     BYD_USERNAME=you@example.com BYD_PASSWORD=... dotnet run
//
// Without BYD_USERNAME it runs against openbyd's fake BYD server on 127.0.0.1,
// which needs the C library built with the fake server (see README.md).
//
// It only reads: it sends no command to a car.

using System.Text.Json.Nodes;
using OpenByd;
using OpenByd.Testing;

const string DemoUsername = "user@example.com";
const string DemoPassword = "secret";

FakeServer? server = null;
BydConfig config;
var username = Environment.GetEnvironmentVariable("BYD_USERNAME");
if (!string.IsNullOrEmpty(username))
{
    var country = Environment.GetEnvironmentVariable("BYD_COUNTRY");
    config = new BydConfig
    {
        Username = username,
        Password = Environment.GetEnvironmentVariable("BYD_PASSWORD") ?? "",
        CountryCode = string.IsNullOrEmpty(country) ? null : country,
    };
}
else
{
    Console.WriteLine("BYD_USERNAME is not set: using the fake BYD server.");
    server = StartFakeServer();
    config = new BydConfig { Username = DemoUsername, Password = DemoPassword, BaseUrl = server.Url, MqttEnabled = false };
}

try
{
    using var client = new Client(config);
    await client.LoginAsync();
    var vehicles = await client.GetVehiclesAsync();
    Console.WriteLine($"{vehicles.Count} vehicle(s)");
    foreach (var vehicle in vehicles)
    {
        Console.WriteLine($"\n{vehicle.Vin}  {vehicle.ModelName}");
        try
        {
            var realtime = await client.GetVehicleRealtimeAsync(vehicle.Vin);
            Console.WriteLine($"  battery   {realtime.ElecPercent} %");
            Console.WriteLine($"  range     {realtime.EnduranceMileage} km");
            Console.WriteLine($"  odometer  {realtime.TotalMileage} km");
            var gps = await client.GetGpsInfoAsync(vehicle.Vin);
            Console.WriteLine($"  position  {gps.Latitude}, {gps.Longitude}");
        }
        catch (BydApiException error) when (error is not BydAuthenticationException)
        {
            // BYD refused the read (the car is asleep, the feature is missing, ...).
            Console.WriteLine($"  BYD said {error.Code} at {error.Endpoint}");
        }
    }
}
catch (BydAuthenticationException error)
{
    Console.Error.WriteLine($"Login failed: BYD said {error.Code}");
    return 1;
}
finally
{
    server?.Dispose();
}
return 0;

// Starts the fake BYD server with one demo car.
static FakeServer StartFakeServer()
{
    if (!TestSupport.IsAvailable)
    {
        Console.Error.WriteLine(
            "Set BYD_USERNAME and BYD_PASSWORD to use your BYD account. The demo mode needs the C library "
            + "built with the fake server: `cargo build -p openbyd-capi --features testing` in the repository.");
        Environment.Exit(1);
    }
    var server = new FakeServer(new Account { Username = DemoUsername, Password = DemoPassword });
    server.Reply(
        "/app/account/getAllListByUserId",
        Reply.Data(new JsonArray(new JsonObject { ["vin"] = "TESTVIN0000000001", ["modelName"] = "SEALION 7" })));
    // A realtime or GPS read is a request that the car answers a moment later: the
    // client sends the trigger, then polls for the result.
    server.Reply("/vehicleInfo/vehicle/vehicleRealTimeRequest", Reply.Data(new JsonObject { ["requestSerial"] = "DEMO-RT" }));
    server.Reply(
        "/vehicleInfo/vehicle/vehicleRealTimeResult",
        Reply.Data(new JsonObject
        {
            ["onlineState"] = 1, ["elecPercent"] = 78, ["enduranceMileage"] = 412, ["totalMileage"] = 12345,
        }));
    server.Reply("/control/getGpsInfo", Reply.Data(new JsonObject { ["requestSerial"] = "DEMO-GPS" }));
    server.Reply(
        "/control/getGpsInfoResult",
        Reply.Data(new JsonObject { ["latitude"] = 52.0, ["longitude"] = 4.0, ["speed"] = 0.0 }));
    return server;
}
