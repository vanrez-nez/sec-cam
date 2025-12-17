use chrono::{DateTime, NaiveDateTime, Utc};
use std::path::{Path, PathBuf};
use tracing::debug;

/// Generates file paths based on configurable patterns
#[derive(Clone)]
pub struct PathGenerator {
    base_dir: PathBuf,
    directory_structure: String,
    filename_pattern: String,
}

impl PathGenerator {
    pub fn new(base_dir: PathBuf, directory_structure: String, filename_pattern: String) -> Self {
        Self {
            base_dir,
            directory_structure,
            filename_pattern,
        }
    }

    /// Generate directory path for a camera at a given timestamp
    /// Supports patterns: {camera_name}, {date}, {year}, {month}, {day}
    pub fn generate_directory(
        &self,
        camera_name: &str,
        timestamp: DateTime<Utc>,
    ) -> crate::Result<PathBuf> {
        let dir_str = self
            .directory_structure
            .replace("{camera_name}", camera_name)
            .replace("{date}", &timestamp.format("%Y-%m-%d").to_string())
            .replace("{year}", &timestamp.format("%Y").to_string())
            .replace("{month}", &timestamp.format("%m").to_string())
            .replace("{day}", &timestamp.format("%d").to_string());

        let dir_path = self.base_dir.join(dir_str);

        // Create directory if it doesn't exist
        if !dir_path.exists() {
            std::fs::create_dir_all(&dir_path).map_err(|e| {
                crate::SecCamError::DirectoryCreationFailed {
                    path: dir_path.display().to_string(),
                    reason: e.to_string(),
                }
            })?;
            debug!("Created directory: {:?}", dir_path);
        }

        Ok(dir_path)
    }

    /// Generate full file path for a recording
    /// Supports patterns: {camera_name}, {timestamp}, {date}, {time}
    pub fn generate_filepath(
        &self,
        camera_name: &str,
        timestamp: DateTime<Utc>,
    ) -> crate::Result<PathBuf> {
        let dir = self.generate_directory(camera_name, timestamp)?;

        let filename = self
            .filename_pattern
            .replace("{camera_name}", camera_name)
            .replace("{timestamp}", &timestamp.format("%Y%m%d_%H%M%S").to_string())
            .replace("{date}", &timestamp.format("%Y-%m-%d").to_string())
            .replace("{time}", &timestamp.format("%H%M%S").to_string());

        Ok(dir.join(filename))
    }

    /// Get the base directory
    pub fn base_dir(&self) -> &Path {
        &self.base_dir
    }
}

/// Parse timestamp from a filename with pattern: {prefix}_{start_YYYYMMDD}_{start_HHMMSS}_{end_YYYYMMDD}_{end_HHMMSS}_{seq}
/// Extracts the START timestamp from the filename
pub fn parse_timestamp_from_filename(filename: &str) -> crate::Result<DateTime<Utc>> {
    let parts: Vec<&str> = filename.split('_').collect();

    if parts.len() < 6 {
        return Err(crate::SecCamError::InvalidTimestamp {
            context: filename.to_string(),
            reason: format!("Expected at least 6 parts separated by underscores, got {}", parts.len()),
        });
    }

    // Format: {camera_name}_{start_date}_{start_time}_{end_date}_{end_time}_{seq}.mp4
    // For "Test_Camera_20251216_222629_20251216_222634_016.mp4":
    // parts[-5] = start_date (20251216)
    // parts[-4] = start_time (222629)
    let date_part = parts[parts.len() - 5]; // Start YYYYMMDD
    let time_part = parts[parts.len() - 4]; // Start HHMMSS
    let datetime_str = format!("{}{}", date_part, time_part);

    let naive_dt = NaiveDateTime::parse_from_str(&datetime_str, "%Y%m%d%H%M%S")
        .map_err(|e| crate::SecCamError::InvalidTimestamp {
            context: filename.to_string(),
            reason: format!("Failed to parse timestamp from '{}': {}", datetime_str, e),
        })?;

    Ok(DateTime::<Utc>::from_naive_utc_and_offset(naive_dt, Utc))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_generate_directory() {
        let temp_dir = tempfile::tempdir().unwrap();
        let generator = PathGenerator::new(
            temp_dir.path().to_path_buf(),
            "{camera_name}/{date}".to_string(),
            "{camera_name}_{timestamp}.mp4".to_string(),
        );

        let timestamp = Utc.with_ymd_and_hms(2024, 1, 15, 10, 30, 0).unwrap();
        let dir = generator.generate_directory("front_door", timestamp).unwrap();

        assert_eq!(
            dir,
            temp_dir.path().join("front_door").join("2024-01-15")
        );
        assert!(dir.exists());
    }

    #[test]
    fn test_generate_filepath() {
        let temp_dir = tempfile::tempdir().unwrap();
        let generator = PathGenerator::new(
            temp_dir.path().to_path_buf(),
            "{camera_name}/{date}".to_string(),
            "{camera_name}_{timestamp}.mp4".to_string(),
        );

        let timestamp = Utc.with_ymd_and_hms(2024, 1, 15, 10, 30, 0).unwrap();
        let filepath = generator.generate_filepath("front_door", timestamp).unwrap();

        let expected = temp_dir
            .path()
            .join("front_door")
            .join("2024-01-15")
            .join("front_door_20240115_103000.mp4");

        assert_eq!(filepath, expected);
    }

    #[test]
    fn test_pattern_replacements() {
        let temp_dir = tempfile::tempdir().unwrap();
        let generator = PathGenerator::new(
            temp_dir.path().to_path_buf(),
            "{year}/{month}".to_string(),
            "{date}_{time}.mp4".to_string(),
        );

        let timestamp = Utc.with_ymd_and_hms(2024, 3, 5, 14, 25, 30).unwrap();
        let filepath = generator.generate_filepath("cam", timestamp).unwrap();

        let expected = temp_dir
            .path()
            .join("2024")
            .join("03")
            .join("2024-03-05_142530.mp4");

        assert_eq!(filepath, expected);
    }
}
