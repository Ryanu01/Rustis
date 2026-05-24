use std::sync::OnceLock;

#[derive(Debug)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

static CONFIG: OnceLock<Config> = OnceLock::new();

pub fn set_config(host: String, port: u16) {
    CONFIG
        .set(Config { host, port })
        .expect("Config already initialized");
}

pub fn get_config() -> &'static Config {
    CONFIG.get().expect("Config not initialized")
}
