//! UART2 <-> STM32.
//!
//! TODO: поднять `UartDriver` на 115200, поток чтения строк и поток отправки команд.
//! Пин-конфигурация: ESP RX2 = GPIO16, ESP TX2 = GPIO17.

use std::sync::mpsc::Receiver;

use esp_idf_svc::hal::{
    gpio::{InputPin, OutputPin},
    uart::{Uart, UartDriver},
};

use crate::{protocol::Command, sensor::SharedState};

pub fn new_uart<U, T, R>(uart: U, tx: T, rx: R) -> anyhow::Result<UartDriver<'static>>
where
    U: Uart + 'static,
    T: OutputPin + 'static,
    R: InputPin + 'static,
{
    let _ = (uart, tx, rx);
    todo!("Config::new().baudrate(Hertz(UART_BAUD)) + UartDriver::new")
}

/// # Panics
/// Паникует, если потоки ОС не создались.
pub fn spawn(uart: UartDriver<'static>, state: SharedState, commands: Receiver<Command>) {
    let _ = (uart, state, commands);
    todo!("uart-rx: read -> parse_frame -> state.update; uart-tx: recv -> Command::frame -> write")
}
