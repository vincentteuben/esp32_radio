# NODE 0 — physical reference node

Registered: 2026-12-15. Owner: PocketOS Radio / BANKOE project.

- Logical laboratory node number: 0 (not a MAC address or a NEITH on-air identity).
- Hardware: probable classic ESP32 DevKit with ESP32-WROOM-32 family module, based on photos; exact module and flash size unverified.
- Interface: micro-USB, board USB-to-UART bridge; PlatformIO profile `esp32dev`, provisional.
- Power: USB 5 V adapter for standalone operation; use a data-capable USB cable to a computer for programming. Disconnect the wall adapter first; use a nonconductive surface.
- Firmware stage: M0, wired serial heartbeat only. Wi-Fi/Bluetooth/radio are not initialized by the application; no intentional RF transmission. Arduino/ESP-IDF remains a temporary diagnostic dependency, not the freestanding radio implementation.
- No new physical node identities are assigned to the existing ESP32-S3 profile.

## Flash and test

From the repository root:

```sh
pio run -e node0
pio run -e node0 -t upload
pio device monitor -e node0
```

If automatic upload fails, confirm the serial port, data cable and USB-to-UART driver. Hold BOOT while initiating upload, then release when connection succeeds. If the target chip is not a classic ESP32, stop and correct the board profile.

Expected output (uptime varies):

```
BANKOE M0: NODE 0 | USB hardware smoke test | RF disabled (not initialized)
BANKOE NODE 0 heartbeat: 1500 ms
BANKOE NODE 0 heartbeat: 2500 ms
```

Acceptance: build succeeds; upload succeeds; boot banner identifies node 0; at least ten successive heartbeats at roughly one-second intervals; reset and repeat. Standalone wall-adapter power does not provide a serial monitor, and there is no dedicated status LED or RF heartbeat in M0.

Status: configuration prepared; actual PlatformIO build, flash, physical validation, RF/Radio MAC and NEITH integration pending. Do not equate logical node 0 with a reserved protocol address. Before RF work, verify hardware variant and physical identity.
