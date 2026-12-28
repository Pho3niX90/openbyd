"""pybyd/_api/vehicle.py: the vehicle lists and a guest's grant, compared by trace."""

from __future__ import annotations

from pybyd._api import vehicle
from pybyd.models.vehicle import Vehicle

from parity.api_support import error_reply, flow_oracle, ok_reply, scenario
from parity.flow_cases import (
    code_replies,
    corpus,
    data_source,
    dumped,
    keep_representable,
    model_cases,
    model_payloads,
    shape_replies,
    token_fuzz,
    token_recorded,
)
from parity.framework import Group, random_text
from parity.groups.pyjson import random_json
from parity.models_support import TIMESTAMP_VALUES, timestamp_safe
from parity.groups.config import SAMPLE_SESSION

group = Group("api_vehicle", crate="client")

flow_oracle(group, "api.vehicle.fetch_vehicle_list", dumped(vehicle.fetch_vehicle_list))
flow_oracle(group, "api.vehicle.fetch_paged_vehicle_list", dumped(vehicle.fetch_paged_vehicle_list))
flow_oracle(group, "api.vehicle.fetch_empower_detail_by_vin", dumped(vehicle.fetch_empower_detail_by_vin))

EMPOWER = "api.vehicle.fetch_empower_detail_by_vin"
#: The reply of pyBYD's empower detail test, with nothing identifying.
RANGE_TREE = [
    {"code": "2", "name": "Keys & Control", "childList": [{"code": "21", "name": "Basic control", "childList": []}]},
    {"code": "4", "name": "More control", "childList": [{"code": "41", "name": "Scheduled charging", "childList": []}]},
]
EMPOWER_REPLIES = [
    {
        "empowerControlPwdStatus": False,
        "data": {"empowerId": 114149, "empowerStatus": 0, "ownerEmail": "owner@example.com",
                 "email": "user@example.com", "authPeriod": 4, "expireDate": 1799999999000, "detailList": RANGE_TREE},
    },
    {"empowerControlPwdStatus": True, "data": {"detailList": []}},
    {"empowerControlPwdStatus": "yes", "data": "x"},
    {"empowerControlPwdStatus": 0, "data": None},
    {"data": {"vin": "OTHER", "empowerControlPwdStatus": True, "raw": 5}},
    {"data": {"detailList": [None]}},
    {"data": {"expireDate": "--", "authPeriod": "4"}},
    {"empowerControlPwdStatus": [1]},
    {},
]
EMPOWER_ARGS = [{"vin": "TESTVIN0000000001", "empower_id": 114149}, {"vin": "", "empower_id": 0},
                {"vin": "TESTVIN0000000002", "empower_id": -5}, {"vin": "TESTVIN0000000001", "empower_id": 2**40}]

CALL = "api.vehicle.fetch_vehicle_list"
CASES = model_cases(Vehicle, "Vehicle")
LISTS = [
    corpus("Vehicle"),
    [],
    [{}],
    [{"vin": "TESTVIN0000000001", "modelName": "SEALION 7", "energyType": "2", "totalMileage": "1234.5"}],
    [{"vin": "TESTVIN0000000001"}, {"vin": "TESTVIN0000000002", "empowerType": 3}],
    [*corpus("Vehicle"), 5],
    [None],
    ["x"],
    [[]],
    [{"vin": "TESTVIN0000000001", "totalMileage": "abc"}],
    [{"vin": "TESTVIN0000000001"}, {"vin": None}, {"vin": ""}, {"vin": "--"}],
]


PAGED = "api.vehicle.fetch_paged_vehicle_list"
#: Values of ``totalVehicle`` around a page of two cars: missing, falsy, every
#: way ``int()`` reads or refuses a value, and more cars than the page holds.
#: (A float past ``i128`` is left out: openbyd's page size is an ``i128``.)
TOTALS = [
    None, 0, "", "0", False, True, 1, 2, "2", " 2 ", "+2", "0_2", "\u0662", 2.9, 3, "3", -1, "-7", 150, 151, "151", 180, 1e20,
    2**64, "2.0", "x", "--", [], [1], {}, {"a": 1},
]


def page(count: int, total=None, **extra) -> list[dict]:
    """``count`` cars as the paged list has them, each repeating the account's ``total``."""
    cars = [{"vin": f"TESTVIN{n:010d}", "modelName": "SEAL", "empowerType": 2, **extra} for n in range(1, count + 1)]
    return [car if total is None else {**car, "totalVehicle": total} for car in cars]


def paged_scripts():
    """Replies of the paged list: complete, growing to the account's total, incomplete, not a list of cars."""
    for total in TOTALS:
        yield [ok_reply(SAMPLE_SESSION, page(2, total))]
        # A second, bigger page: complete, one short, and empty.
        yield [ok_reply(SAMPLE_SESSION, page(2, total)), ok_reply(SAMPLE_SESSION, page(3, 3))]
    grown = ok_reply(SAMPLE_SESSION, page(150, 153))
    yield [grown, ok_reply(SAMPLE_SESSION, page(153, 153))]
    yield [grown, ok_reply(SAMPLE_SESSION, page(150, 153))]
    yield [grown, ok_reply(SAMPLE_SESSION, page(153, 160)), ok_reply(SAMPLE_SESSION, page(160, 160))]
    yield [grown, ok_reply(SAMPLE_SESSION, [])]
    yield [grown, error_reply("1001")]
    yield [grown]
    # Only the first car's total counts, and only an object has one.
    yield [ok_reply(SAMPLE_SESSION, [*page(1, 2), *page(1, 9)])]
    yield [ok_reply(SAMPLE_SESSION, [*page(1), *page(1, 9)])]


@group.recorded
def recorded_paged():
    yield from token_recorded(PAGED, [{}], shape_replies(SAMPLE_SESSION, LISTS) + code_replies(), SAMPLE_SESSION)
    for replies in paged_scripts():
        yield PAGED, scenario(replies=replies)


def random_page(rng):
    """Some cars, mostly with a total near their number or past the page size."""
    if rng.random() < 0.15:
        return rng.choice(LISTS)
    count = rng.choice([0, 1, 2, 3, 5])
    total = rng.choice([count, count, str(count), count + 1, count - 1, 151, "160", rng.choice(TOTALS)])
    return page(count, total, **rng.choice([{}, {"energyType": "2"}, {"totalMileage": rng.choice(["5.5", "abc", None])}]))


@group.fuzz
def fuzz_paged(rng):
    yield from token_fuzz(rng, PAGED, lambda rng: {}, random_page)


@group.recorded
def recorded():
    replies = shape_replies(SAMPLE_SESSION, LISTS) + code_replies()
    replies += [ok_reply(SAMPLE_SESSION, [payload]) for payload in model_payloads(CASES)]
    for reply in replies:
        yield CALL, scenario(replies=[reply])
    yield CALL, scenario(replies=[ok_reply(SAMPLE_SESSION, LISTS[0]), ok_reply(SAMPLE_SESSION, [])])
    yield CALL, scenario(replies=[])
    yield CALL, scenario(guest_vins={"TESTVIN0000000001": True}, replies=[ok_reply(SAMPLE_SESSION, LISTS[0])])
    empower = shape_replies(SAMPLE_SESSION, EMPOWER_REPLIES) + code_replies()
    yield from token_recorded(EMPOWER, EMPOWER_ARGS, empower, SAMPLE_SESSION)


def vehicles(rng):
    return [data_source(CASES)(rng) for _ in range(rng.choice([0, 1, 1, 2, 3]))]


def empower_reply(rng):
    reply = dict(rng.choice(EMPOWER_REPLIES))
    if rng.random() < 0.5:
        data = dict(reply.get("data") if isinstance(reply.get("data"), dict) else {})
        key = rng.choice(["empowerId", "authPeriod", "email", "expireDate"])
        # A date Windows cannot convert fails there and parses on Linux; keep to the portable ones.
        value = random_json(rng) if key != "expireDate" else rng.choice([*TIMESTAMP_VALUES, random_json(rng)])
        if key != "expireDate" or timestamp_safe(value):
            data[key] = value
        reply["data"] = data
    return reply


@group.fuzz
def fuzz(rng):
    data = data_source(CASES, wrap=lambda payload: [payload, *CASES.samples[: rng.randint(0, 2)]])
    lists = token_fuzz(rng, CALL, lambda rng: {}, lambda rng: vehicles(rng) if rng.random() < 0.5 else data(rng))
    details = token_fuzz(rng, EMPOWER, lambda rng: {"vin": rng.choice(["TESTVIN0000000001", "", random_text(rng, 17)]),
                                                    "empower_id": rng.choice([114149, 0, -1, rng.randint(0, 2**40)])},
                         empower_reply)
    while True:
        yield next(lists)
        yield next(details)


# A grant id beyond i64 (docs/porting-models.md, "Representation limits").
keep_representable(group)
