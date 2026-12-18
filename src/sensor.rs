//! Общее состояние между потоком UART и HTTP-сервером.
//!
//! TODO: хранить время последнего пакета, считать возраст и флаг `fresh`.

use std::sync::{Arc, Mutex};

use serde::Serialize;

use crate::protocol::Telemetry;

pub type SharedState = Arc<Mutex<SensorState>>;

#[derive(Debug, Default)]
pub struct SensorState {
    pub adc: u16,
    pub aux: u16,
    pub packets: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SensorSnapshot {
    pub adc: u16,
    pub aux: u16,
    pub packets: u32,
    pub age_ms: Option<u128>,
    pub fresh: bool,
}

impl SensorState {
    pub fn update(&mut self, telemetry: Telemetry) {
        let _ = telemetry;
        todo!("записать значения, инкрементировать packets, обновить время")
    }

    #[must_use]
    pub fn snapshot(&self) -> SensorSnapshot {
        todo!("собрать JSON-снимок с age_ms и fresh")
    }
}

#[must_use]
pub fn shared_state() -> SharedState {
    Arc::new(Mutex::new(SensorState::default()))
}
