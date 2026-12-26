# esp32_radio

BANKOE hardware bring-up for the PocketOS Radio project.

## FIRST PHYSICAL CONTACT

Experimental ESP32-S3 internal RF ping/pong, without Arduino, FreeRTOS or ESP-IDF runtime.
One firmware for two boards. No 5G/Wi-Fi stack, no NEITH, no PSRAM.
See [RF bring-up](docs/FIRST_CONTACT.md) for the exact PlatformIO commands.

```sh
./build.sh fast
pio run -e rf_s3 -t rf_build
```

**Status:** experimental, physical hardware acceptance NOT RUN.
The factory ROM, Espressif PHY blob and second-stage bootloader remain.

## M0 targets (unchanged)

- `esp32s3_supermini`: existing ESP32-S3 M0 diagnostic target.
- `node0`: provisional classic ESP32 DevKit, physical reference node 0.

For NODE 0, see [bring-up and acceptance](docs/NODE0.md).

```sh
pio run -e node0
pio run -e node0 -t upload
pio device monitor -e node0
```

M0 uses Arduino for board diagnostics only; no RF implementation is claimed.
