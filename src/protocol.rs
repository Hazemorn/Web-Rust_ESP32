//! Контракт обмена с STM32.
//!
//! Формат кадра: `$<PAYLOAD>*<CS>\n`, где `CS` — XOR байт `PAYLOAD`.
//! Примеры: `$DATA,258,60*29\n`, `$LED,1*50\n`.
//!
//! TODO: реализовать `checksum`, `parse_frame` и `Command::frame`,
//! добавить юнит-тесты на валидные/битые кадры.

use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Telemetry {
    pub adc: u16,
    pub aux: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Led(bool),
}

/// Тело POST `/api/cmd`: `{"led": true}`.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
pub struct CommandPayload {
    pub led: bool,
}

#[must_use]
pub fn checksum(payload: &[u8]) -> u8 {
    let _ = payload;
    todo!("XOR всех байт payload")
}

#[must_use]
pub fn parse_frame(line: &str) -> Option<Telemetry> {
    let _ = line;
    todo!("проверить $, *, CS, тип DATA и два числовых поля")
}

impl Command {
    /// Кадр для STM32, включая завершающий `\n`.
    #[must_use]
    pub fn frame(self) -> String {
        todo!("собрать $LED,0/1*CS\\n")
    }
}
