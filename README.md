# ESP32 + Rust: умный шлюз (RU)

Минимальный проект под `std + ESP-IDF`.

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

# ESP32 + Rust: Smart Gateway (ENG)

A minimal project using `std + ESP-IDF`.

## Structure

```text
.cargo/config.toml   Target: xtensa-esp32-espidf, ldproxy, espflash
build.rs             Invokes `embuild` (only for the ESP target)
rust-toolchain.toml  `esp` toolchain channel (installed via `espup`)
sdkconfig.defaults   Stack settings, FreeRTOS, HTTP header length
src/main.rs          Component wiring (TODO)
src/config.rs        Constants: UART, Wi-Fi, HTTP
src/protocol.rs      $DATA / $LED frames (TODO)
src/sensor.rs        `Arc<Mutex<SensorState>>` (TODO)
src/uart.rs          UART2: reading and sending (TODO, ESP-IDF only)
src/wifi.rs          Access point (TODO, ESP-IDF only)
src/http.rs          ESP-IDF routes (TODO, ESP-IDF only)
web/                 HTML/CSS/JS, embedded via `include_str!`
```

## Environment Setup

```sh
cargo install espup ldproxy espflash
espup install
. "$HOME/export-esp.sh"

cargo build --release
cargo run              # Flash and open the monitor (via `espflash`)
```

## Testing on Host (Without Hardware)

ESP-specific dependencies are included only when `cfg(target_os = "espidf")` is active. This allows you to compile function signatures and core logic on your host machine:

```sh
cargo +stable test-host
cargo +stable clippy --target x86_64-apple-darwin --all-targets -- -D warnings
```

> Since `rust-toolchain.toml` specifies the `esp` channel, running `cargo` without the `+stable` prefix will cause it to attempt to use the ESP toolchain. ## Implementation Tasks

1. `protocol.rs`: XOR checksum, parser for `$DATA,adc,aux*CS\n`, and assembler for `$LED,0/1*CS\n`.
2. `sensor.rs`: State updates, `age_ms`, and `fresh` status.
3. `uart.rs`: `UartDriver` configured for 115200 baud, with a stream for reading lines and a stream for sending commands.
4. `wifi.rs`: Access Point (AP) `esp32-gateway` / `12345678` (configurable in `src/config.rs`).
5. `http.rs`: Routes as specified below.
6. `main.rs`: Integrate state, channels, UART, Wi-Fi, and HTTP; maintain the server within a `loop`.
7. `web/app.js`: Polling logic and button handlers.

## API Contract

| Route | Response |
| --- | --- |
| `GET /` | `web/index.html` |
| `GET /style.css` | `web/style.css` |
| `GET /app.js` | `web/app.js` |
| `GET /api/data` | `{"adc":258,"aux":60,"packets":12,"age_ms":140,"fresh":true}` |
| `POST /api/cmd` | Request body: `{"led":true}`, Response: `{"ok":true,"frame":"$LED,1*50\n"}` |

## Connection to STM32 Blue Pill

| STM32 | ESP32 | Note |
| --- | --- | --- |
| TX (PA9) | RX2 (GPIO16) | 3.3V logic levels |
| RX (PA10) | TX2 (GPIO17) | 3.3V logic levels |
| GND | GND | Common ground | If the board uses different pins, update them in `src/main.rs` when creating the `UartDriver`.

After flashing: connect to the `esp32-gateway` Wi-Fi network and open `http://192.168.4.1/`.
