//! Константы прошивки. PIN-ы задаются в `src/uart.rs` через типизированные GPIO.

pub const UART_BAUD: u32 = 115_200;
pub const UART_RX_BUFFER: usize = 128;

pub const WIFI_SSID: &str = "esp32-gateway";
pub const WIFI_PASSWORD: &str = "12345678";
pub const WIFI_CHANNEL: u8 = 1;
pub const WIFI_MAX_CONNECTIONS: u16 = 4;

pub const HTTP_PORT: u16 = 80;
pub const HTTP_STACK_SIZE: usize = 10_240;
pub const HTTP_MAX_URI_HANDLERS: usize = 8;

/// Данные считаются свежими, если телеметрия пришла не раньше этого интервала.
pub const STALE_AFTER_MS: u64 = 2_000;
