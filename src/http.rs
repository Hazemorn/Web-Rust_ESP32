//! Встроенный HTTP-сервер.
//!
//! TODO: зарегистрировать маршруты:
//!   GET  /            -> include_str!("../web/index.html")
//!   GET  /style.css   -> include_str!("../web/style.css")
//!   GET  /app.js      -> include_str!("../web/app.js")
//!   GET  /api/data    -> JSON из SharedState
//!   POST /api/cmd     -> CommandPayload -> Command -> mpsc::Sender

use std::sync::mpsc::Sender;

use esp_idf_svc::http::server::EspHttpServer;

use crate::{protocol::Command, sensor::SharedState};

pub fn start(
    state: SharedState,
    commands: Sender<Command>,
) -> anyhow::Result<EspHttpServer<'static>> {
    let _ = (state, commands);
    todo!("EspHttpServer::new + fn_handler'ы")
}
