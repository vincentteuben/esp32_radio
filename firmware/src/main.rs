// BANKOE — First Physical Contact
// One board, one core, one byte, no ESP-IDF runtime.

#![no_std]
#![no_main]

mod protocol;
mod radio;
mod usb;

use core::fmt::Write;
use esp_hal::clock::CpuClock;
use esp_hal::rtc_cntl::{Rtc, Rwdt, RwdtStage};
use esp_hal::time::Duration;
use protocol::{Frame, INIT, REPLY};
use radio::Receiver;
use usb::Usb;

esp_bootloader_esp_idf::esp_app_desc!();

const RX_COUNT: usize = 16000;
const SECOND: u64 = 16_000_000;
const ATTEMPTS: u32 = 24;
const SESSION: u64 = 12 * SECOND;

fn log(args: core::fmt::Arguments<'_>) {
    let _ = Usb.write_fmt(args);
    let _ = Usb.write_str("\r\n");
}

fn receive(radio: &mut Receiver, kind: u8) -> Option<Frame> {
    match radio.record(radio::clock() + 100, RX_COUNT) {
        Ok((_, samples)) => protocol::decode(samples, kind),
        Err(error) => {
            log(format_args!("RF RX ERROR {:08X}", error.0));
            None
        }
    }
}

fn initiate(radio: &mut Receiver, watchdog: &mut Rwdt, challenge: u8) {
    log(format_args!("READY I"));
    let end = radio::clock() + SESSION;
    for _ in 0..ATTEMPTS {
        watchdog.feed();
        if radio::clock() >= end || Usb.poll() == Some(b'X') {
            break;
        }
        radio.send(Frame { kind: INIT, byte: challenge });
        log(format_args!("I TX {:02X}", challenge));

        let until = (radio::clock() + SECOND / 15).min(end);
        while radio::clock() < until {
            watchdog.feed();
            if let Some(frame) = receive(radio, REPLY) {
                if frame.byte == !challenge {
                    log(format_args!("I RX {:02X}", frame.byte));
                    log(format_args!("I PASS"));
                    return;
                }
            }
        }
    }
    log(format_args!("I FAIL"));
}

fn respond(radio: &mut Receiver, watchdog: &mut Rwdt) {
    log(format_args!("READY R"));
    let end = radio::clock() + SESSION;
    while radio::clock() < end {
        watchdog.feed();
        if Usb.poll() == Some(b'X') {
            break;
        }
        if let Some(frame) = receive(radio, INIT) {
            log(format_args!("R RX {:02X}", frame.byte));
            // Give the initiator time to switch back to RX. Send a bounded
            // reply; duplicates are only in response to further valid requests.
            esp_hal::delay::Delay::new().delay_millis(2);
            radio.send(Frame { kind: REPLY, byte: !frame.byte });
            log(format_args!("R TX {:02X}", !frame.byte));
        }
    }
    log(format_args!("DONE R"));
}

#[esp_hal::main]
fn main() -> ! {
    let chip = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    let mut watchdog = Rtc::new(chip.RTC_TIMER).rwdt;
    watchdog.set_timeout(RwdtStage::Stage0, Duration::from_secs(5));
    watchdog.enable();

    log(format_args!("BANKOE RF | ESP32-S3 | WAITING FOR ARM"));
    let mut radio = None;
    loop {
        watchdog.feed();
        let Some(command) = Usb.poll() else { continue };
        let challenge = match command {
            b'R' => 0,
            b'I' => {
                let deadline = radio::clock() + SECOND;
                let value = loop {
                    if let Some(value) = Usb.poll() { break Some(value); }
                    if radio::clock() >= deadline { break None; }
                };
                match value {
                    Some(value) => value,
                    None => { log(format_args!("I FAIL")); continue; }
                }
            }
            _ => continue,
        };
        // No RF initialization on ordinary boot; only explicitly armed tests.
        let rf = radio.get_or_insert_with(|| {
            let radio = Receiver::new(|step| log(format_args!("RF INIT {step}")));
            log(format_args!("RF INITIALIZATION OK"));
            radio
        });
        if command == b'I' {
            initiate(rf, &mut watchdog, challenge);
        } else {
            respond(rf, &mut watchdog);
        }
    }
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo<'_>) -> ! {
    let _ = write!(Usb, "PANIC {}\r\n", info);
    // The enabled watchdog resets the chip if a test hangs.
    loop {}
}
