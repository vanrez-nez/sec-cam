use crate::config::schema::AppConfig;
use crate::SecCamError;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use parking_lot::RwLock;
use tracing::info;

#[derive(Debug)]
pub struct ConfigLoader {
    config_path: PathBuf,
    config: Arc<RwLock<AppConfig>>,
}

impl ConfigLoader {
    /// Load configuration from file
    pub fn load<P: AsRef<Path>>(path: P) -> crate::Result<Self> {
        let config_path = path.as_ref().to_path_buf();

        info!("Loading configuration from: {:?}", config_path);

        if !config_path.exists() {
            return Err(SecCamError::ConfigFileNotFound(
                config_path.display().to_string(),
            ));
        }

        let content = fs::read_to_string(&config_path).map_err(|e| {
            SecCamError::ConfigError(format!("Failed to read config file: {}", e))
        })?;

        let app_config: AppConfig = serde_json::from_str(&content).map_err(|e| {
            SecCamError::ConfigError(format!("Failed to parse config JSON: {}", e))
        })?;

        // Validate configuration
        app_config.validate()?;

        info!("Configuration loaded successfully");
        info!("  - {} camera(s) configured", app_config.cameras.len());
        info!(
            "  - Base directory: {}",
            app_config.storage.base_directory
        );

        Ok(Self {
            config_path,
            config: Arc::new(RwLock::new(app_config)),
        })
    }

    /// Get a clone of the current configuration
    pub fn get_config(&self) -> AppConfig {
        self.config.read().clone()
    }

    /// Get shared reference to configuration (Arc<RwLock<>>)
    pub fn get_config_ref(&self) -> Arc<RwLock<AppConfig>> {
        Arc::clone(&self.config)
    }

    /// Reload configuration from file
    pub fn reload(&self) -> crate::Result<()> {
        info!("Reloading configuration from: {:?}", self.config_path);

        if !self.config_path.exists() {
            return Err(SecCamError::ConfigFileNotFound(
                self.config_path.display().to_string(),
            ));
        }

        let content = fs::read_to_string(&self.config_path).map_err(|e| {
            SecCamError::ConfigError(format!("Failed to read config file: {}", e))
        })?;

        let new_config: AppConfig = serde_json::from_str(&content).map_err(|e| {
            SecCamError::ConfigError(format!("Failed to parse config JSON: {}", e))
        })?;

        // Validate new configuration
        new_config.validate()?;

        // Update the config
        *self.config.write() = new_config;

        info!("Configuration reloaded successfully");
        Ok(())
    }

    /// Get the config file path
    pub fn config_path(&self) -> &Path {
        &self.config_path
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;
    use std::io::Write;

    #[test]
    fn test_load_valid_config() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let config_json = r#"
        {
            "global": {
                "log_level": "info",
                "log_directory": "./logs",
                "max_log_files": 7,
                "health_check_interval_secs": 30,
                "max_restart_attempts": 5,
                "restart_backoff_secs": [5, 10, 30, 60, 300]
            },
            "storage": {
                "base_directory": "/tmp/recordings",
                "directory_structure": "{camera_name}/{date}",
                "filename_pattern": "{camera_name}_{timestamp}.mp4"
            },
            "cameras": [
                {
                    "id": "cam-01",
                    "name": "Test Camera",
                    "enabled": true,
                    "rtsp_url": "rtsp://192.168.1.100:554/stream1",
                    "username": "admin",
                    "password": "password",
                    "recording": {
                        "enabled": true,
                        "split_method": "time",
                        "split_value": "1h",
                        "codec": "copy",
                        "container": "mp4"
                    },
                    "preview": {
                        "enabled": true,
                        "interval": "5m",
                        "resolution": "640x480",
                        "quality": 85
                    },
                    "retention": {
                        "enabled": true,
                        "keep_hours": 168,
                        "check_interval": "1h"
                    },
                    "reconnect": {
                        "max_attempts": 10,
                        "initial_delay_secs": 5,
                        "max_delay_secs": 300,
                        "backoff_multiplier": 2.0
                    }
                }
            ]
        }
        "#;

        temp_file.write_all(config_json.as_bytes()).unwrap();
        temp_file.flush().unwrap();

        let loader = ConfigLoader::load(temp_file.path()).unwrap();
        let config = loader.get_config();

        assert_eq!(config.cameras.len(), 1);
        assert_eq!(config.cameras[0].id, "cam-01");
        assert_eq!(config.cameras[0].name, "Test Camera");
        assert_eq!(config.storage.base_directory, "/tmp/recordings");
    }

    #[test]
    fn test_load_missing_file() {
        let result = ConfigLoader::load("/nonexistent/config.json");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SecCamError::ConfigFileNotFound(_)
        ));
    }

    #[test]
    fn test_load_invalid_json() {
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"{ invalid json }").unwrap();
        temp_file.flush().unwrap();

        let result = ConfigLoader::load(temp_file.path());
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), SecCamError::ConfigError(_)));
    }
}
