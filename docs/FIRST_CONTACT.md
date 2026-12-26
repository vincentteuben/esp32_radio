# BANKOE — First Physical Contact

## Two ESP32-S3 Super Mini boards

Experimental custom short FSK bursts centered on 2.412 GHz. Test only with
the two boards in an isolated/shielded RF setup. The firmware does not arm
the radio on boot; the runner starts bounded sessions via native USB Serial/JTAG.
The weakest upstream PHY gain step is used; output power is **not measured**.
Hardware support (including the provisional 4 MB Super Mini flash profile)
still needs acceptance. Do not use shared/public RF as the test bench.

Install PlatformIO, Rust (rustup), espup and espflash on Linux.
Run `espup install --targets esp32s3` and source the environment file espup
reports. `cargo install espflash --locked` if espflash is absent.
The `rf_s3` environment uses custom PlatformIO targets; the native platform
is only the build-system front end, not the firmware target.

```sh
./build.sh fast
pio run -e rf_s3 -t rf_build
BANKOE_PORT=/dev/ttyACM0 pio run -e rf_s3 -t rf_upload
BANKOE_PORT=/dev/ttyACM1 pio run -e rf_s3 -t rf_upload

# Close serial monitors before starting. Use actual distinct USB ports.
BANKOE_PORT_A=/dev/ttyACM0 BANKOE_PORT_B=/dev/ttyACM1 BANKOE_SHIELDED=1 \
    pio run -e rf_s3 -t rf_contact
```

The runner chooses a random byte, arms the receiver first, then the initiator.
It returns success ONLY if both actual USB transcripts contain the expected
ordered TX/RX evidence (byte and its complement), with no RX error/panic.
For example (illustrative, not measured):

```text
[I] I TX A5
[R] R RX A5
[R] R TX 5A
[I] I RX 5A
[I] I PASS
FIRST PHYSICAL CONTACT PASS
```

If it fails, save both logs. USB ports disappearing after flash can require
re-enumeration; the RF initialization log identifies the step. A test is not
a physical PASS just because FAST and the ELF build passed. Power cycle both
boards before repeating for cold-start evidence. Third S3/sniffer is optional
future work, not needed in this sprint.

## Design and dependencies

- MIT-licensed sample-engine/PHY portions derived from
  [HeroesLament/newmodem @ 68d3b533](https://github.com/HeroesLament/newmodem/tree/68d3b533c653906fca58b8353e505f27dad5e092),
  specifically `firmware/src/radio.rs`, USB FIFO and single-bank TX derived from
  `play.rs`. See [MIT notice](../licenses/newmodem-MIT.txt).
- Custom linker reserves the 64 KiB sample bank outside stack/static SRAM,
  adapted from esp-hal 1.2.3's memory.x; see [MIT notice](../licenses/esp-hal-MIT.txt).
- Pinned: esp-hal 1.2.3, esp-phy 0.3.0, esp-bootloader-esp-idf 0.6.0.
  esp-wifi-sys-esp32s3 0.3.0 is a **PHY binary dependency**, not the complete
  Wi-Fi driver. Mask-ROM RF helpers and the ESP-IDF-family second-stage
  bootloader remain. This is IDF-runtime-free, not blob-free; bootloader
  and PHY availability/calibration on this board still require hardware testing.
- Proprietary PHY analog gain, RX sampling, TX sample playback use upstream
  register sequences. The new one-bank timing, FSK waveform and receiver
  detector are unverified on hardware. FAST tests software/acceptance rules,
  not electromagnetic performance. No changes to PocketOS, NEITH or contracts.
