use axum::Router;
use std::net::SocketAddr;
use std::fs::File;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing::info;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};
use fs2::FileExt;

use sec_cam_api::{api, db};
use sec_cam_common::config::loader::ConfigLoader;

fn acquire_single_instance(lock_path: &str) -> std::io::Result<File> {
    let file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .open(lock_path)?;

    if let Err(err) = file.try_lock_exclusive() {
        if err.kind() == std::io::ErrorKind::WouldBlock {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                format!("another instance is already running (lock: {})", lock_path),
            ));
        }
        return Err(err);
    }

    Ok(file)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    if let Some(arg1) = std::env::args().nth(1) {
        match arg1.as_str() {
            "cleanup" => {
                run_cleanup()?;
                return Ok(());
            }
            "merge-test" => {
                run_merge_test()?;
                return Ok(());
            }
            "help" | "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            _ => {}
        }
    }

    // Initialize logging
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,sec_cam_api=debug")),
        )
        .init();

    // Ensure single instance
    let _instance_lock = match acquire_single_instance("/tmp/sec-cam-api.lock") {
        Ok(lock) => lock,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            tracing::warn!("{}", e);
            return Ok(());
        }
        Err(e) => {
            tracing::error!("Failed to acquire instance lock: {}", e);
            return Err(e.into());
        }
    };

    info!("Starting sec-cam-api server");

    // Load configuration
    let config_path = std::env::var("CONFIG_PATH")
        .unwrap_or_else(|_| "config.json".to_string());

    info!("Loading configuration from: {}", config_path);
    let config_loader = ConfigLoader::load(&config_path)?;
    let config = config_loader.get_config_ref();
    let config_path_buf = std::path::PathBuf::from(config_path);
    info!("Configuration loaded successfully");

    // Get database path from environment or use default
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://./sec-cam-api.db".to_string());

    // Initialize database
    let pool = db::init_database(&database_url).await?;

    // Verify database health
    db::health_check(&pool).await?;
    info!("Database health check passed");

    // Initialize worker pool for export processing
    let worker_pool = sec_cam_api::exports::start_worker_pool(pool.clone(), 3).await;
    info!("Export worker pool initialized with 3 workers");

    // Create API router
    let app = Router::new()
        .route("/", axum::routing::get(|| async { "sec-cam API" }))
        .nest("/api/v1", api::create_router(pool, worker_pool, config, config_path_buf))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .layer(TraceLayer::new_for_http());

    // Get bind address from environment or use default
    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse::<u16>()?;

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("Server listening on http://{}:{}", host, port);
    info!("API available at http://{}:{}/api/v1", host, port);
    info!("Health check: http://{}:{}/api/v1/health", host, port);

    // Start server
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

fn print_help() {
    println!("sec-cam-api - REST API server for sec-cam");
    println!();
    println!("Usage:");
    println!("  sec-cam-api [command]");
    println!();
    println!("Commands:");
    println!("  help       Show this help");
    println!("  cleanup    Delete recordings (from config storage.base_directory) and ./exports (prompts for confirmation)");
    println!("  merge-test Merge last two recordings of first camera, output to ./exports/tests/merge_real_half_each.mp4");
    println!();
    println!("Environment:");
    println!("  CONFIG_PATH   Path to config.json (default: ./config.json)");
    println!("  DATABASE_URL  Database URL (default: sqlite://./sec-cam-api.db)");
    println!();
    println!("Testing:");
    println!("  Merge/trim via binary: sec-cam-api merge-test");
    println!("  Merge/trim via cargo test: cargo test -p sec-cam-api --test exports_merge --release");
}

fn run_merge_test() -> anyhow::Result<()> {
    use std::fs;

    let mut base_dir = PathBuf::from("./recordings");
    if let Ok(config_path) = std::env::var("CONFIG_PATH") {
        if let Ok(cfg) = std::fs::read_to_string(&config_path) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&cfg) {
                if let Some(dir) = val
                    .get("storage")
                    .and_then(|s| s.get("base_directory"))
                    .and_then(|d| d.as_str())
                {
                    base_dir = PathBuf::from(dir);
                }
            }
        }
    }

    let mut cameras: Vec<_> = fs::read_dir(&base_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|ft| ft.is_dir()).unwrap_or(false))
        .collect();
    cameras.sort_by_key(|e| e.path());
    let first_cam = cameras
        .first()
        .ok_or_else(|| anyhow::anyhow!("no camera directories under {:?}", base_dir))?
        .path();

    let mut dates: Vec<_> = fs::read_dir(&first_cam)?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|ft| ft.is_dir()).unwrap_or(false))
        .collect();
    dates.sort_by_key(|e| e.path());

    let mut files: Vec<PathBuf> = Vec::new();
    let now = SystemTime::now();
    for date_dir in dates {
        let date_path = date_dir.path();
        let mut day_files: Vec<_> = fs::read_dir(&date_path)?
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.file_type()
                    .map(|ft| ft.is_file())
                    .unwrap_or(false)
                    && e.path().extension().map(|ext| ext == "mp4").unwrap_or(false)
            })
            .map(|e| e.path())
            .collect();
        day_files.sort();
        for f in day_files {
            if is_complete_recording(&f, now).unwrap_or(false) {
                files.push(f);
            }
        }
    }

    if files.len() < 2 {
        return Err(anyhow::anyhow!(
            "need at least two completed mp4 recordings under {:?}, found {}",
            first_cam,
            files.len()
        ));
    }

    files.sort();
    let newest = files.pop().unwrap();
    let prev = files.pop().unwrap();
    let clip1 = prev;
    let clip2 = newest;

    println!("Using recordings:\n  clip1: {}\n  clip2: {}", clip1.display(), clip2.display());

    let dur1 = probe_duration(&clip1)?;
    let dur2 = probe_duration(&clip2)?;
    let half1 = dur1 / 2.0;
    let half2 = dur2 / 2.0;
    let total = (dur1 - half1) + half2;

    let output_dir = PathBuf::from("./exports/tests");
    fs::create_dir_all(&output_dir)?;
    let output_path = output_dir.join("merge_real_half_each.mp4");

    let has_audio = has_audio(&clip1)? && has_audio(&clip2)?;
    run_ffmpeg_merge(&clip1, &clip2, half1, half2, has_audio, &output_path)?;

    let merged_duration = probe_duration(&output_path)?;
    let delta = (merged_duration - total).abs();
    println!(
        "Merged output: {} (duration {:.3}s, expected {:.3}s, delta {:.3}s)",
        output_path.display(),
        merged_duration,
        total,
        delta
    );

    Ok(())
}

fn has_audio(path: &PathBuf) -> anyhow::Result<bool> {
    let output = std::process::Command::new("ffprobe")
        .args([
            "-v", "error",
            "-select_streams", "a:0",
            "-show_entries", "stream=index",
            "-of", "csv=p=0",
            path.to_str().unwrap(),
        ])
        .output()?;
    Ok(output.status.success() && !output.stdout.is_empty())
}

fn probe_duration(path: &PathBuf) -> anyhow::Result<f64> {
    let output = std::process::Command::new("ffprobe")
        .args([
            "-v", "error",
            "-show_entries", "format=duration",
            "-of", "default=noprint_wrappers=1:nokey=1",
            path.to_str().unwrap(),
        ])
        .output()?;

    if !output.status.success() {
        return Err(anyhow::anyhow!(
            "ffprobe failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let dur = String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse::<f64>()
        .map_err(|e| anyhow::anyhow!("parse duration: {}", e))?;
    Ok(dur)
}

fn is_complete_recording(path: &PathBuf, now: SystemTime) -> anyhow::Result<bool> {
    let meta = std::fs::metadata(path)?;
    if let Ok(modified) = meta.modified() {
        if modified + Duration::from_secs(5) > now {
            return Ok(false);
        }
    }
    let dur = probe_duration(path).unwrap_or(0.0);
    Ok(dur > 0.5)
}

fn run_ffmpeg_merge(
    clip1: &PathBuf,
    clip2: &PathBuf,
    half1: f64,
    half2: f64,
    use_audio: bool,
    output_path: &PathBuf,
) -> anyhow::Result<()> {
    let mut filter_complex = format!(
        "[0:v]trim=start={:.3},setpts=PTS-STARTPTS[v0];\
         [1:v]trim=end={:.3},setpts=PTS-STARTPTS[v1];\
         [v0][v1]concat=n=2:v=1:a=0[outv]",
        half1, half2
    );

    if use_audio {
        filter_complex = format!(
            "{};[0:a]atrim=start={:.3},asetpts=PTS-STARTPTS[a0];\
             [1:a]atrim=end={:.3},asetpts=PTS-STARTPTS[a1];\
             [a0][a1]concat=n=2:v=0:a=1[outa]",
            filter_complex, half1, half2
        );
    }

    let mut cmd = std::process::Command::new("ffmpeg");
    cmd.args([
        "-y",
        "-i",
        clip1.to_str().unwrap(),
        "-i",
        clip2.to_str().unwrap(),
        "-filter_complex",
        &filter_complex,
        "-map",
        "[outv]",
    ]);

    if use_audio {
        cmd.args(["-map", "[outa]"]);
    }

    cmd.args(["-c:v", "libx264", "-preset", "ultrafast", "-crf", "18"]);

    if use_audio {
        cmd.args(["-c:a", "aac", "-b:a", "128k"]);
    }

    cmd.args(["-movflags", "+faststart", output_path.to_str().unwrap()]);

    let output = cmd.output()?;
    if !output.status.success() {
        return Err(anyhow::anyhow!(
            "ffmpeg merge failed:\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    Ok(())
}

fn run_cleanup() -> anyhow::Result<()> {
    let config_path = std::env::var("CONFIG_PATH").unwrap_or_else(|_| "config.json".to_string());
    let config = ConfigLoader::load(&config_path)?.get_config();
    let recordings_dir = std::path::PathBuf::from(&config.storage.base_directory);
    let exports_dir = std::path::PathBuf::from("./exports");

    println!(
        "Cleanup will remove recordings at '{}' and exports at '{}'.",
        recordings_dir.display(),
        exports_dir.display()
    );
    println!("Are you sure? Type 'yes' to confirm:");

    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    if input.trim() != "yes" {
        println!("Aborted.");
        return Ok(());
    }

    if recordings_dir.exists() {
        println!("Removing recordings: {}", recordings_dir.display());
        std::fs::remove_dir_all(&recordings_dir)?;
    }

    if exports_dir.exists() {
        println!("Removing exports: {}", exports_dir.display());
        std::fs::remove_dir_all(&exports_dir)?;
    }

    println!("Cleanup complete.");
    Ok(())
}
