#!/usr/bin/env python3
"""Run the two-port hardware acceptance test; never simulate an RF PASS."""

import argparse
import secrets
import sys
import time


def expected(challenge):
    return {
        "I": [f"I TX {challenge:02X}", f"I RX {challenge ^ 0xff:02X}", "I PASS"],
        "R": [f"R RX {challenge:02X}", f"R TX {challenge ^ 0xff:02X}"],
    }


def ordered(lines, wanted):
    cursor = iter(lines)
    return all(any(line == item for line in cursor) for item in wanted)


def verify(logs, challenge):
    if any(line.startswith(("PANIC", "RF RX ERROR")) or line == "I FAIL"
           for lines in logs.values() for line in lines):
        return False
    return all(ordered(logs[role], lines) for role, lines in expected(challenge).items())


def run(initiator, responder, challenge, timeout=22):
    ports = {"I": initiator, "R": responder}
    logs = {"I": [], "R": []}
    pending = {"I": bytearray(), "R": bytearray()}

    def poll():
        for role, port in ports.items():
            data = port.read(port.in_waiting or 1)
            for byte in data:
                if byte == 10:
                    line = pending[role].decode("ascii", "replace").strip()
                    pending[role].clear()
                    if line:
                        logs[role].append(line)
                        print(f"[{role}] {line}", flush=True)
                elif len(pending[role]) < 512:
                    pending[role].append(byte)

    try:
        # Arm the responder first; do not start RF from the initiator until
        # the responder has confirmed initialization.
        responder.write(b"R")
        end = time.monotonic() + 7
        while "READY R" not in logs["R"] and time.monotonic() < end:
            poll()
        if "READY R" not in logs["R"]:
            return False
        initiator.write(bytes([ord("I"), challenge]))
        end = time.monotonic() + timeout
        while time.monotonic() < end:
            poll()
            if verify(logs, challenge):
                return True
            if any(line.startswith("PANIC") or line == "I FAIL" for line in logs["I"] + logs["R"]):
                return False
        return False
    finally:
        # Both sessions also have their own firmware deadline.
        for port in ports.values():
            try:
                port.write(b"X")
            except OSError:
                pass


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("initiator")
    parser.add_argument("responder")
    parser.add_argument("--shielded", action="store_true", help="confirm isolated RF test setup")
    args = parser.parse_args()
    if not args.shielded:
        parser.error("Use an isolated/shielded RF setup and explicitly pass --shielded.")
    if args.initiator == args.responder:
        parser.error("Two different physical USB ports required.")
    import serial

    def open_port(path):
        port = serial.Serial(port=None, baudrate=115200, timeout=0.02, write_timeout=1)
        port.port = path
        port.dtr = False
        port.rts = False
        port.open()
        port.reset_input_buffer()
        return port

    challenge = secrets.randbelow(256)
    print(f"BANKOE challenge {challenge:02X}", flush=True)
    with open_port(args.initiator) as first, open_port(args.responder) as second:
        result = run(first, second, challenge)
    print(f"FIRST PHYSICAL CONTACT {'PASS' if result else 'FAIL'}")
    return 0 if result else 1


if __name__ == "__main__":
    sys.exit(main())
