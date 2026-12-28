#!/usr/bin/env python3
"""Prepare a checkout or worktree for work.

    python scripts/setup_worktree.py              # environment, pinned pyBYD, extension
    python scripts/setup_worktree.py --no-build   # skip building the extension

Makes ``.venv``, installs maturin, what the tests need and pyBYD at the commit
named in ``parity/UPSTREAM_COMMIT`` (from ``parity/UPSTREAM_REPO``), checks that
this is the commit that got installed, and builds the extension into the
environment with ``parity/dev_install.py``, which honours ``CARGO_TARGET_DIR``.
Safe to run again: run it after the pin moves.

Par3 offers it as "Setup Worktree" (``par3.json``) and runs it in the background,
so an agent can start before it ends. ``.t3/setup-running`` holds this process's
PID while it works. It ends with ``.t3/setup-done``, or ``.t3/setup-failed``
holding the end of the output of the step that failed.

Standard library only: it runs before anything is installed.
"""

from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
from collections import deque
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
VENV = ROOT / ".venv"
MARKERS = ROOT / ".t3"
# What CI installs. SQLAlchemy is only for the tests of the replay exporter's
# statements; Windows has no time zone database of its own.
TOOLS = [
    "maturin>=1.9,<2",
    "pytest>=8",
    "pytest-cov>=5",
    "pytest-asyncio",
    "sqlalchemy",
    "psutil",
    "tzdata; platform_system == 'Windows'",
]

# Prints the commit the installed pyBYD was built from, or nothing.
INSTALLED_COMMIT = (
    "import importlib.metadata as m, json\n"
    "try:\n"
    "    text = m.distribution('pybyd').read_text('direct_url.json')\n"
    "except m.PackageNotFoundError:\n"
    "    text = None\n"
    "print(json.loads(text).get('vcs_info', {}).get('commit_id', '') if text else '')\n"
)


class StepFailed(Exception):
    """A step ended badly; the message is what to tell the reader."""


def run(step: str, command: list[str], env: dict[str, str]) -> None:
    """Runs a command, echoing its output and keeping the end of it for the marker."""
    print(f"\n== {step}", flush=True)
    tail: deque[str] = deque(maxlen=40)
    with subprocess.Popen(
        command,
        cwd=ROOT,
        env=env,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        encoding="utf-8",
        errors="replace",
    ) as process:
        assert process.stdout is not None
        for line in process.stdout:
            sys.stdout.write(line)
            sys.stdout.flush()
            tail.append(line)
    if process.returncode != 0:
        raise StepFailed(f"{step} failed with exit code {process.returncode}.\n{''.join(tail)}")


def venv_python() -> Path:
    if os.name == "nt":
        return VENV / "Scripts" / "python.exe"
    return VENV / "bin" / "python"


def installed_commit(python: Path, env: dict[str, str]) -> str:
    result = subprocess.run(
        [str(python), "-c", INSTALLED_COMMIT], cwd=ROOT, env=env, capture_output=True, text=True
    )
    return result.stdout.strip() if result.returncode == 0 else ""


def find_cargo() -> Path | None:
    """cargo on PATH, or in CARGO_HOME when the toolchain is installed off PATH."""
    found = shutil.which("cargo")
    if found:
        return Path(found)
    home = os.environ.get("CARGO_HOME")
    if home:
        candidate = Path(home) / "bin" / ("cargo.exe" if os.name == "nt" else "cargo")
        if candidate.exists():
            return candidate
    return None


def setup(build: bool) -> None:
    if sys.version_info < (3, 11):
        raise StepFailed(f"Python 3.11 or newer is needed; this is {sys.version.split()[0]}.")

    pin = (ROOT / "parity" / "UPSTREAM_COMMIT").read_text(encoding="utf-8").strip()
    repo = (ROOT / "parity" / "UPSTREAM_REPO").read_text(encoding="utf-8").strip()
    env = dict(os.environ)
    python = venv_python()

    if not python.exists():
        run("Create .venv", [sys.executable, "-m", "venv", str(VENV)], env)
    env["VIRTUAL_ENV"] = str(VENV)
    env["PATH"] = str(python.parent) + os.pathsep + env.get("PATH", "")

    pybyd = f"pybyd @ git+{repo}@{pin}"
    pip = [str(python), "-m", "pip", "install", "--disable-pip-version-check"]
    run("Install the tools and the pinned pyBYD", [*pip, *TOOLS, pybyd], env)
    if installed_commit(python, env) != pin:
        # An environment that already had another commit keeps it without this.
        run("Replace pyBYD with the pinned commit", [*pip, "--force-reinstall", "--no-deps", pybyd], env)
    found = installed_commit(python, env)
    if found != pin:
        raise StepFailed(
            f"pyBYD is installed from {found or 'an unknown source'}, not from the pinned commit {pin}. "
            "Vectors recorded now would be wrong."
        )
    print(f"\npyBYD is at the pinned commit {pin}.", flush=True)

    if not build:
        print("Skipped building the extension (--no-build).", flush=True)
        return
    cargo = find_cargo()
    if cargo is None:
        raise StepFailed(
            "No Rust toolchain found: cargo is not on PATH and CARGO_HOME does not hold one. "
            "Install it from https://rustup.rs, then run this again."
        )
    env["PATH"] = str(cargo.parent) + os.pathsep + env["PATH"]
    run("Build the extension into .venv", [str(python), "parity/dev_install.py"], env)
    print(f"\nReady. Activate {VENV.name} or call {python.relative_to(ROOT)} directly.", flush=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--no-build", action="store_true", help="do not build the extension")
    args = parser.parse_args()
    # maturin prints characters a Windows console's code page cannot encode.
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(errors="replace")

    running, done, failed = (MARKERS / name for name in ("setup-running", "setup-done", "setup-failed"))
    MARKERS.mkdir(exist_ok=True)
    done.unlink(missing_ok=True)
    failed.unlink(missing_ok=True)
    running.write_text(f"{os.getpid()}\n", encoding="utf-8")

    problem = ""
    try:
        setup(build=not args.no_build)
    except StepFailed as error:
        problem = str(error)
    except KeyboardInterrupt:
        problem = "Cancelled."
    except Exception as error:  # A marker must appear whatever went wrong, or agents wait forever.
        problem = f"{type(error).__name__}: {error}"
    finally:
        if problem:
            failed.write_text(problem.rstrip() + "\n", encoding="utf-8")
        else:
            done.write_text("", encoding="utf-8")
        running.unlink(missing_ok=True)

    if problem:
        print(f"\nSetup failed: {problem}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
