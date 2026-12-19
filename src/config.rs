use std::net::IpAddr;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Default)]
struct RawConfig {
    cert_path: Option<String>,
    key_path: Option<String>,
    proxy_ip: Option<String>,
    proxy_port: Option<u16>,
    dns_ip: Option<String>,
    dns_port: Option<u16>,
}

pub struct Config {
    pub cert_path: String,
    pub key_path: String,
    pub proxy_ip: IpAddr,
    pub proxy_port: u16,
    pub dns_ip: IpAddr,
    pub dns_port: u16,
}

pub fn load_config() -> Result<Config> {
    const CONFIG_FILE_PATH: &str = "./doh-proxy-config.toml";

    let raw_config = confy::load_path::<RawConfig>(CONFIG_FILE_PATH)
        .with_context(|| format!("failed to load {}", CONFIG_FILE_PATH))?;

    Ok(Config {
        cert_path: raw_config
            .cert_path
            .context("No cert_path specified in config")?,
        key_path: raw_config
            .key_path
            .context("No key_path specified in config")?,
        proxy_ip: raw_config
            .proxy_ip
            .context("No proxy_ip specified in config")?
            .parse()?,
        proxy_port: raw_config
            .proxy_port
            .context("No proxy_port specified in config")?,
        dns_ip: raw_config
            .dns_ip
            .context("No dns_ip specified in config")?
            .parse()?,
        dns_port: raw_config.dns_port.unwrap_or(53),
    })
}
