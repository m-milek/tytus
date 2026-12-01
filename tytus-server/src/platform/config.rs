use std::{
    fs,
    io::{ErrorKind, Write},
    net::SocketAddr,
    path::{Path, PathBuf},
};

use serde::Deserialize;

const DEFAULT_PATH: &str = "tytus.toml";
const DEFAULT_CONFIG: &str = include_str!("../../../tytus.example.toml");

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub listen: SocketAddr,
    pub database: PathBuf,
    pub key_file: PathBuf,
    pub secure_cookies: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            listen: SocketAddr::from(([0, 0, 0, 0], 1923)),
            database: PathBuf::from("tytus.db"),
            key_file: PathBuf::from("tytus.key"),
            secure_cookies: false,
        }
    }
}

pub fn load() -> Result<Config, String> {
    let path = std::env::var_os("TYTUS_CONFIG").map_or_else(|| DEFAULT_PATH.into(), PathBuf::from);
    load_from(&path)
}

fn load_from(path: &Path) -> Result<Config, String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => {
            write_default(path)?;
            DEFAULT_CONFIG.to_owned()
        }
        Err(e) => return Err(format!("cannot read config {}: {e}", path.display())),
    };
    toml::from_str(&text).map_err(|e| format!("invalid config {}: {e}", path.display()))
}

fn write_default(path: &Path) -> Result<(), String> {
    fs::File::create_new(path)
        .and_then(|mut file| file.write_all(DEFAULT_CONFIG.as_bytes()))
        .map_err(|e| format!("cannot write default config {}: {e}", path.display()))?;
    tracing::info!("wrote default config to {}", path.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_matches_default() {
        assert_eq!(
            toml::from_str::<Config>(DEFAULT_CONFIG),
            Ok(Config::default())
        );
    }

    #[test]
    fn missing_keys_use_defaults() {
        assert_eq!(toml::from_str::<Config>(""), Ok(Config::default()));
    }

    #[test]
    fn rejects_unknown_key() {
        assert!(toml::from_str::<Config>("lsten = \"0.0.0.0:1923\"").is_err());
    }

    #[test]
    fn rejects_invalid_listen() {
        assert!(toml::from_str::<Config>("listen = \"0.0.0.0\"").is_err());
    }

    #[test]
    fn writes_default_when_missing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tytus.toml");

        assert_eq!(load_from(&path), Ok(Config::default()));
        assert_eq!(fs::read_to_string(&path).unwrap(), DEFAULT_CONFIG);
    }

    #[test]
    fn reads_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tytus.toml");
        fs::write(&path, "listen = \"127.0.0.1:8080\"").unwrap();

        let config = load_from(&path).unwrap();
        assert_eq!(config.listen, SocketAddr::from(([127, 0, 0, 1], 8080)));
    }
}
