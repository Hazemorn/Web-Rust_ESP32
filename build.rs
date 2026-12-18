fn main() {
    // build.rs выполняется на хосте, поэтому проверяем таргет через CARGO_CFG_TARGET_OS,
    // а не через cfg(target_os).
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("espidf") {
        embuild::espidf::sysenv::output();
    }
}
