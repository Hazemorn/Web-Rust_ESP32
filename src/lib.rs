#![warn(clippy::all, clippy::pedantic)]

//! Каркас шлюза ESP32 <-> STM32.
//!
//! Реализация оставлена за тобой: см. TODO в каждом модуле и README.md.

pub mod config;
pub mod protocol;
pub mod sensor;

#[cfg(target_os = "espidf")]
pub mod http;
#[cfg(target_os = "espidf")]
pub mod uart;
#[cfg(target_os = "espidf")]
pub mod wifi;
