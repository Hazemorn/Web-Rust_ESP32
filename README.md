# ESP32 + Rust: умный шлюз (каркас)

Минимальный проект под `std + ESP-IDF`. Логика намеренно оставлена как TODO — ты реализуешь её сам.

## Структура

```text
.cargo/config.toml   таргет xtensa-esp32-espidf, ldproxy, espflash
build.rs             вызов embuild только для ESP-таргета
rust-toolchain.toml  канал esp (устанавливается через espup)
sdkconfig.defaults   стек, FreeRTOS, длина HTTP-заголовков
src/main.rs          wiring компонентов (TODO)
src/config.rs        константы: UART, Wi-Fi, HTTP
src/protocol.rs      кадры $DATA / $LED (TODO)
src/sensor.rs        Arc<Mutex<SensorState>> (TODO)
src/uart.rs          UART2: чтение и отправка (TODO, только espidf)
src/wifi.rs          точка доступа (TODO, только espidf)
src/http.rs          маршруты ESP-IDF (TODO, только espidf)
web/                 HTML/CSS/JS, вшиваются через include_str!
```

## Подготовка окружения

```sh
cargo install espup ldproxy espflash
espup install
. "$HOME/export-esp.sh"

cargo build --release
cargo run              # прошить и открыть монитор (espflash)
```

Если ESP-IDF уже есть в `PATH`, его лучше убрать оттуда: `esp-idf-sys` управляет своей версией через `ESP_IDF_VERSION` в `.cargo/config.toml`.

## Проверка на хосте без железа

ESP-зависимости подключены только для `cfg(target_os = "espidf")`, поэтому сигнатуры и будущую чистую логику можно компилировать на хосте:

```sh
cargo +stable test-host
cargo +stable clippy --target x86_64-apple-darwin --all-targets -- -D warnings
```

> `rust-toolchain.toml` включает канал `esp`, поэтому без префикса `+stable` Cargo попытается использовать ESP-тулчейн.

## Что реализовать

1. `protocol.rs`: XOR-контрольная сумма, парсер `$DATA,adc,aux*CS\n`, сборка `$LED,0/1*CS\n`.
2. `sensor.rs`: обновление состояния, `age_ms`, `fresh`.
3. `uart.rs`: `UartDriver` на 115200, поток чтения строк и поток команд.
4. `wifi.rs`: AP `esp32-gateway` / `12345678` (поменять в `src/config.rs`).
5. `http.rs`: маршруты ниже.
6. `main.rs`: связать state, каналы, UART, Wi-Fi, HTTP и удержать сервер в `loop`.
7. `web/app.js`: polling и кнопки.

## Контракт API

| Маршрут | Ответ |
| --- | --- |
| `GET /` | `web/index.html` |
| `GET /style.css` | `web/style.css` |
| `GET /app.js` | `web/app.js` |
| `GET /api/data` | `{"adc":258,"aux":60,"packets":12,"age_ms":140,"fresh":true}` |
| `POST /api/cmd` | тело `{"led":true}`, ответ `{"ok":true,"frame":"$LED,1*50\n"}` |

## Соединение с STM32 Blue Pill

| STM32 | ESP32 | Примечание |
| --- | --- | --- |
| TX (PA9) | RX2 (GPIO16) | уровни 3.3 В |
| RX (PA10) | TX2 (GPIO17) | уровни 3.3 В |
| GND | GND | общая земля |

Если плата использует другие пины, поменять их в `src/main.rs` при создании `UartDriver`.

После прошивки: подключиться к Wi-Fi `esp32-gateway`, открыть `http://192.168.4.1/`.
