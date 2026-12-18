#![warn(clippy::all, clippy::pedantic)]

#[cfg(target_os = "espidf")]
fn main() -> anyhow::Result<()> {
    use esp_idf_svc::{hal::peripherals::Peripherals, log::EspLogger, sys};

    sys::link_patches();
    EspLogger::initialize_default();

    let _peripherals = Peripherals::take()?;

    // TODO: связать модули:
    //   1. state = sensor::shared_state()
    //   2. let (cmd_tx, cmd_rx) = mpsc::channel()
    //   3. uart::new_uart(...) + uart::spawn(...)
    //   4. wifi::start(peripherals.modem)
    //   5. http::start(state, cmd_tx)
    //   6. вместо выхода — loop { thread::park() }
    todo!("wiring компонентов")
}

#[cfg(not(target_os = "espidf"))]
fn main() {
    eprintln!("Каркас прошивки ESP32.");
    eprintln!("Сборка: cargo build (тар xtensa-esp32-espidf).");
    eprintln!("Хост-проверка сигнатур: cargo +stable test-host.");
}
