pub mod collections;

use std::{fs::{self, OpenOptions}, path::PathBuf};

use anyhow::{Context, Result};

pub struct ConfigPaths {
    pub directory: PathBuf,
    pub config: PathBuf,
    pub collections: PathBuf,
    // ui
}

pub struct ConfigManager;

impl ConfigManager {
    pub fn initialize() -> Result<ConfigPaths> {
        let directory = Self::config_directory()?;

        fs::create_dir_all(&directory)
            .with_context(|| {
                format!("Could not create config directory at {}", directory.display())
            })?;

        let config = directory.join("config.toml");
        let collections = directory.join("collections.toml");

        Self::create_if_missing(&config)?;
        Self::create_if_missing(&collections)?;

        Ok(ConfigPaths {
            directory,
            config,
            collections,
        })
    }

    #[cfg(unix)]
    fn config_directory() -> Result<PathBuf> {
        let home = std::env::var_os("HOME")
            .context("Could not determine home directory")?;

        Ok(PathBuf::from(home).join(".config/mosaic"))
    }

    #[cfg(windows)]
    fn config_directory() -> Result<PathBuf> {
        let app_data = std::env::var_os("APPDATA")
            .context("Could not determine application data directory")?;

        Ok(PathBuf::from(app_data).join("Mosaic"))
    }

    fn create_if_missing(path: &PathBuf) -> Result<bool> {
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
        {
            Ok(_) => Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
            Err(e) => Err(e).with_context(|| {
                format!("Could not create file at {}", path.display())
            }),
        }
    }
}
