"""Fail closed on accidental framework changes. PHY/ROM/bootloader remain."""
import pathlib
import re
import subprocess
import sys

elf = pathlib.Path(sys.argv[1]).resolve()
firmware = pathlib.Path(__file__).resolve().parents[1] / "firmware"
tree = subprocess.check_output(["cargo", "+esp", "tree", "--locked", "-e", "normal"], cwd=firmware, text=True)
for crate in ("esp-idf-sys", "esp-idf-hal", "esp-idf-svc", "esp-wifi", "freertos", "freertos-rust"):
    if re.search(r"(?<![\w-])" + re.escape(crate) + r" v\d", tree):
        raise SystemExit(f"Forbidden runtime dependency: {crate}")
header = subprocess.check_output(["readelf", "-h", str(elf)], text=True)
symbols = subprocess.check_output(["readelf", "-Ws", str(elf)], text=True)
segments = subprocess.check_output(["readelf", "-lW", str(elf)], text=True)
if "Xtensa" not in header:
    raise SystemExit("Expected an Xtensa ELF")
if "INTERP" in segments or "DYNAMIC" in segments:
    raise SystemExit("Unexpected dynamic runtime")
for symbol in ("esp_wifi_init", "esp_wifi_start", "vTaskStartScheduler",
               "xTaskCreate", "esp_netif_init", "esp_event_loop_create_default"):
    if re.search(r"\b" + symbol + r"\b", symbols):
        raise SystemExit(f"Forbidden runtime symbol: {symbol}")

# Linker symbol and every allocated/loadable segment must respect the bank.
match = re.search(r"^\s*\d+:\s*([0-9a-fA-F]+)\s+.*\s_stack_start\s*$", symbols, re.M)
if not match or int(match.group(1), 16) > 0x3FCC0000:
    raise SystemExit("RF bank overlaps the main stack or stack symbol missing")
for line in segments.splitlines():
    fields = line.strip().split()
    if fields and fields[0] == "LOAD":
        addr, size = int(fields[2], 16), int(fields[5], 16)
        # IRAM alias of the same physical SRAM also needs checking.
        if addr < 0x403C0000 and addr + size > 0x403B0000 and size:
            raise SystemExit("LOAD segment overlaps the RF bank (IRAM alias)")
        if addr < 0x3FCD0000 and addr + size > 0x3FCC0000 and size:
            raise SystemExit("LOAD segment overlaps the RF bank")

print(tree)
print(header)
print("AUDIT PASS: no ESP-IDF runtime or full Wi-Fi stack in dependency tree / tested ELF symbols.")
print("REMAINS: esp-phy, esp-wifi-sys-esp32s3, mask-ROM RF functions, ESP-IDF-format second-stage bootloader.")
print("PHYSICAL RF: NOT RUN")
