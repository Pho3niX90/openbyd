// The Kotlin version of Quickstart.java: logs in, lists the account's cars and reads each
// one's battery, range and position. It only reads: it sends no command to a car.
//
// It uses the same environment variables, and the same fake BYD server when BYD_USERNAME
// is not set (see README.md).
package example

import io.github.pho3nix90.openbyd.BydApiException
import io.github.pho3nix90.openbyd.BydAuthenticationException
import io.github.pho3nix90.openbyd.Client
import io.github.pho3nix90.openbyd.model.BydConfig
import java.util.concurrent.ExecutionException
import kotlin.system.exitProcess

fun main() {
    val username = System.getenv("BYD_USERNAME")
    val server = if (username.isNullOrEmpty()) {
        println("BYD_USERNAME is not set: using the fake BYD server.")
        Quickstart.startFakeServer()
    } else {
        null
    }
    val config = if (server != null) {
        BydConfig(Quickstart.DEMO_USERNAME, Quickstart.DEMO_PASSWORD).baseUrl(server.url()).mqttEnabled(false)
    } else {
        BydConfig(username!!, System.getenv("BYD_PASSWORD") ?: "").apply {
            System.getenv("BYD_COUNTRY")?.takeIf { it.isNotEmpty() }?.let { countryCode(it) }
        }
    }
    try {
        Client(config).use { client ->
            client.login().get()
            val vehicles = client.getVehicles().get()
            println("${vehicles.size} vehicle(s)")
            for (vehicle in vehicles) {
                println("\n${vehicle.vin}  ${vehicle.modelName}")
                try {
                    val realtime = client.getVehicleRealtime(vehicle.vin).get()
                    println("  battery   ${realtime.elecPercent} %")
                    println("  range     ${realtime.enduranceMileage} km")
                    println("  odometer  ${realtime.totalMileage} km")
                    val gps = client.getGpsInfo(vehicle.vin).get()
                    println("  position  ${gps.latitude}, ${gps.longitude}")
                } catch (failed: ExecutionException) {
                    // BYD refused the read (the car is asleep, the feature is missing, ...).
                    val error = failed.cause as? BydApiException ?: throw failed
                    println("  BYD said ${error.code()} at ${error.endpoint()}")
                }
            }
        }
    } catch (failed: ExecutionException) {
        val error = failed.cause as? BydAuthenticationException ?: throw failed
        System.err.println("Login failed: BYD said ${error.code()}")
        exitProcess(1)
    } finally {
        server?.close()
    }
}
