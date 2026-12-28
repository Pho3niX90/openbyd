"""Log in, list the account's cars and read each one's battery, range and position.

Run it against BYD with your own account:

    BYD_USERNAME=you@example.com BYD_PASSWORD=... python quickstart.py

Without BYD_USERNAME it runs against openbyd's fake BYD server on 127.0.0.1,
which needs a development build of openbyd (`python parity/dev_install.py`).

It only reads: it sends no command to a car.
"""

from __future__ import annotations

import asyncio
import os
import sys
from contextlib import ExitStack

import openbyd

DEMO_USERNAME = "user@example.com"
DEMO_PASSWORD = "secret"


def start_fake_server(stack: ExitStack) -> str:
    """Start the fake BYD server with one demo car and return its URL."""
    try:
        from openbyd.testing import FakeServer, Reply
    except ImportError:
        sys.exit(
            "Set BYD_USERNAME and BYD_PASSWORD to use your BYD account. The demo mode needs "
            "openbyd built with the fake server: run `python parity/dev_install.py` in the repository."
        )
    server = stack.enter_context(FakeServer([(DEMO_USERNAME, DEMO_PASSWORD)]))
    server.reply(
        "/app/account/getAllListByUserId",
        Reply.data([{"vin": "TESTVIN0000000001", "modelName": "SEALION 7"}]),
    )
    # A realtime or GPS read is a request that the car answers a moment later: the
    # client sends the trigger, then polls for the result.
    server.reply("/vehicleInfo/vehicle/vehicleRealTimeRequest", Reply.data({"requestSerial": "DEMO-RT"}))
    server.reply(
        "/vehicleInfo/vehicle/vehicleRealTimeResult",
        Reply.data({"onlineState": 1, "elecPercent": 78, "enduranceMileage": 412, "totalMileage": 12345}),
    )
    server.reply("/control/getGpsInfo", Reply.data({"requestSerial": "DEMO-GPS"}))
    server.reply("/control/getGpsInfoResult", Reply.data({"latitude": 52.0, "longitude": 4.0, "speed": 0.0}))
    return server.url


async def run(config: dict[str, object]) -> None:
    async with openbyd.Client(config) as client:
        await client.login()
        vehicles = await client.get_vehicles()
        print(f"{len(vehicles)} vehicle(s)")
        for vehicle in vehicles:
            vin = vehicle["vin"]
            print(f"\n{vin}  {vehicle.get('model_name') or ''}")
            try:
                realtime = await client.get_vehicle_realtime(vin)
                print(f"  battery   {realtime['elec_percent']} %")
                print(f"  range     {realtime['endurance_mileage']} km")
                print(f"  odometer  {realtime['total_mileage']} km")
                gps = await client.get_gps_info(vin)
                print(f"  position  {gps['latitude']}, {gps['longitude']}")
            except openbyd.BydApiError as error:
                # BYD refused the read (the car is asleep, the feature is missing, ...).
                print(f"  BYD said {error.code} at {error.endpoint}")


def main() -> None:
    with ExitStack() as stack:
        username = os.environ.get("BYD_USERNAME")
        if username:
            config: dict[str, object] = {"username": username, "password": os.environ.get("BYD_PASSWORD", "")}
            if country := os.environ.get("BYD_COUNTRY"):
                config["country_code"] = country
        else:
            print("BYD_USERNAME is not set: using the fake BYD server.")
            url = start_fake_server(stack)
            config = {"username": DEMO_USERNAME, "password": DEMO_PASSWORD, "base_url": url, "mqtt_enabled": False}
        try:
            asyncio.run(run(config))
        except openbyd.BydAuthenticationError as error:
            sys.exit(f"Login failed: BYD said {error.code}")


if __name__ == "__main__":
    main()
