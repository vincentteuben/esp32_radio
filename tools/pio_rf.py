"""PlatformIO front-end for the freestanding Rust/Xtensa firmware."""
import os
from pathlib import Path
import subprocess
import sys

Import("env")

ROOT = Path(env.subst("$PROJECT_DIR"))
FIRMWARE = ROOT / "firmware"
ELF = FIRMWARE / "target/xtensa-esp32s3-none-elf/release/bankoe-rf"


def run(argv, cwd=ROOT, **kwargs):
    print("+", " ".join(map(str, argv)), flush=True)
    subprocess.run(list(map(str, argv)), cwd=cwd, check=True, **kwargs)


def build(target=None, source=None, env=None):
    run(["cargo", "+esp", "build", "--release", "--locked"], FIRMWARE)
    run([sys.executable, ROOT / "tools/audit.py", ELF])


def upload(target, source, env):
    port = os.environ.get("BANKOE_PORT") or env.subst("$UPLOAD_PORT")
    if not port:
        raise RuntimeError("Set BANKOE_PORT=/dev/ttyACM... or use --upload-port.")
    build()
    run(["espflash", "flash", "--chip", "esp32s3", "--port", port,
         "--flash-size", "4mb", "--flash-mode", "dio", "--flash-freq", "40mhz", ELF])


def contact(target, source, env):
    a = os.environ.get("BANKOE_PORT_A")
    b = os.environ.get("BANKOE_PORT_B")
    if not a or not b or os.environ.get("BANKOE_SHIELDED") != "1":
        raise RuntimeError("Set BANKOE_PORT_A, BANKOE_PORT_B and BANKOE_SHIELDED=1 for the isolated RF test.")
    run([sys.executable, ROOT / "tools/contact.py", a, b, "--shielded"])


env.AddCustomTarget("rf_build", None, build, title="Build RF", description="Build and audit S3 Rust ELF")
env.AddCustomTarget("rf_upload", None, upload, title="Flash RF", description="Build, audit and flash S3")
env.AddCustomTarget("rf_contact", None, contact, title="First contact", description="Test two physical S3 USB ports")
