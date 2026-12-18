//! Wi-Fi AP.
//!
//! TODO: NVS + event loop + EspWifi + BlockingWifi, конфигурация из `src/config.rs`,
//! затем `set_configuration`, `start`, `wait_netif_up`.

use esp_idf_svc::{
    hal::modem::Modem,
    wifi::{BlockingWifi, EspWifi},
};

pub fn start(modem: Modem) -> anyhow::Result<BlockingWifi<EspWifi<'static>>> {
    let _ = modem;
    todo!("поднять AP esp32-gateway и вернуть живой wifi-объект")
}
