# esp32_radio

BANKOE hardware bring-up for the PocketOS Radio project.

## Targets

- `esp32s3_supermini`: existing ESP32-S3 M0 diagnostic target.
- `node0`: provisional classic ESP32 DevKit, physical reference node 0.

For NODE 0, see [bring-up and acceptance](docs/NODE0.md).

```sh
pio run -e node0
pio run -e node0 -t upload
pio device monitor -e node0
```

M0 uses Arduino for board diagnostics only; no RF implementation is claimed.
