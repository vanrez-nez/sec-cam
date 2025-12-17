use sec_cam_common::config::GlobalConfig;
use std::path::Path;
use tracing::Level;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

/// Initialize logging based on configuration
/// Returns a WorkerGuard that must be kept alive for the lifetime of the application
pub fn init_logging(config: &GlobalConfig) -> crate::Result<WorkerGuard> {
    // Create log directory if it doesn't exist
    let log_dir = Path::new(&config.log_directory);
    if !log_dir.exists() {
        std::fs::create_dir_all(log_dir).map_err(|e| {
            crate::SecCamError::DirectoryCreationFailed {
                path: config.log_directory.clone(),
                reason: e.to_string(),
            }
        })?;
    }

    // Setup file appender with daily rolling
    let file_appender = tracing_appender::rolling::daily(&config.log_directory, "sec-cam.log");
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

    // Parse log level
    let log_level = parse_log_level(&config.log_level);

    // Build env filter
    let env_filter = EnvFilter::from_default_env()
        .add_directive(log_level.into())
        // Filter out noisy dependencies if needed
        .add_directive("tokio=warn".parse().unwrap())
        .add_directive("runtime=warn".parse().unwrap());

    // Create file logging layer
    let file_layer = fmt::layer()
        .with_writer(non_blocking)
        .with_ansi(false)
        .with_target(true)
        .with_thread_ids(true)
        .with_line_number(true)
        .with_file(true)
        .json(); // JSON format for easier parsing

    // Create stdout logging layer (for development/debugging)
    let stdout_layer = fmt::layer()
        .with_ansi(true)
        .with_target(false)
        .with_thread_ids(false)
        .compact();

    // Initialize subscriber with both layers
    tracing_subscriber::registry()
        .with(env_filter)
        .with(file_layer)
        .with(stdout_layer)
        .init();

    Ok(guard)
}

fn parse_log_level(level: &str) -> Level {
    match level.to_lowercase().as_str() {
        "trace" => Level::TRACE,
        "debug" => Level::DEBUG,
        "info" => Level::INFO,
        "warn" | "warning" => Level::WARN,
        "error" => Level::ERROR,
        _ => {
            eprintln!(
                "Unknown log level '{}', defaulting to INFO",
                level
            );
            Level::INFO
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_log_level() {
        assert_eq!(parse_log_level("trace"), Level::TRACE);
        assert_eq!(parse_log_level("debug"), Level::DEBUG);
        assert_eq!(parse_log_level("info"), Level::INFO);
        assert_eq!(parse_log_level("warn"), Level::WARN);
        assert_eq!(parse_log_level("warning"), Level::WARN);
        assert_eq!(parse_log_level("error"), Level::ERROR);
        assert_eq!(parse_log_level("unknown"), Level::INFO);
    }
}
