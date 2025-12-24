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
    // Load environment variables from .env file
    // dotenvy will not override variables that are already set
    dotenvy::dotenv().ok();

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
            "generate-secret" => {
                run_generate_secret()?;
                return Ok(());
            }
            "create-user" => {
                run_create_user().await?;
                return Ok(());
            }
            "list-users" => {
                run_list_users().await?;
                return Ok(());
            }
            "renew-user" => {
                run_renew_user().await?;
                return Ok(());
            }
            "revoke-user" => {
                run_revoke_user().await?;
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

    // Initialize camera ping service
    let _ping_service = sec_cam_api::ping::start_ping_service(
        pool.clone(),
        config.clone()
    );
    info!("Camera ping service initialized");

    // Initialize MediaMTX client if enabled
    let mediamtx_client = if config.read().mediamtx.enabled {
        use sec_cam_api::mediamtx::MediaMtxClient;

        let client = MediaMtxClient::new(&config.read().mediamtx);

        // Try health check (requires MediaMTX v1.16+ with HTTP API)
        match client.health_check().await {
            Ok(true) => {
                info!("MediaMTX HTTP API is available and healthy");

                // Sync camera paths for live preview cameras via API
                let cameras_to_sync: Vec<_> = config
                    .read()
                    .cameras
                    .iter()
                    .filter(|c| c.preview.enabled && c.preview.mode == "live")
                    .map(|c| (c.id.clone(), c.rtsp_url.clone()))
                    .collect();

                for (camera_id, rtsp_url) in cameras_to_sync {
                    if let Err(e) = client.create_or_update_path(&camera_id, &rtsp_url).await {
                        tracing::warn!(
                            camera = %camera_id,
                            error = %e,
                            "Failed to sync MediaMTX path for camera"
                        );
                    }
                }
            }
            Ok(false) | Err(_) => {
                tracing::info!("MediaMTX HTTP API not available (using v1.15 or below without API)");
                tracing::info!("Camera paths must be configured manually in mediamtx.yml");
                tracing::info!("WebRTC live preview will still work using configured paths");
            }
        }

        // Always create client - it can generate WHEP URLs even without API
        Some(std::sync::Arc::new(client))
    } else {
        info!("MediaMTX is disabled");
        None
    };

    // Start session cleanup service
    sec_cam_api::services::start_session_cleanup_service(pool.clone());
    info!("WebRTC session cleanup service started");

    // Initialize JWT secret
    let jwt_secret = {
        let secret_hex = std::env::var("JWT_SECRET")
            .expect("JWT_SECRET environment variable must be set");

        let secret_bytes = hex::decode(&secret_hex)
            .expect("JWT_SECRET must be valid hex-encoded bytes");

        if secret_bytes.len() < 32 {
            panic!("JWT_SECRET must be at least 32 bytes (64 hex characters)");
        }

        std::sync::Arc::new(sec_cam_api::auth::JwtSecret::from_secret(&secret_bytes))
    };

    info!("JWT authentication initialized");

    // Get bind address from config, with environment variable overrides
    let host = std::env::var("API_HOST")
        .unwrap_or_else(|_| config.read().server.host.clone());
    let port = std::env::var("API_PORT")
        .ok()
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or_else(|| config.read().server.port);

    // Create API router
    let app = Router::new()
        .route("/", axum::routing::get(|| async { "sec-cam API" }))
        .nest("/api/v1", api::create_router(pool, worker_pool, config, config_path_buf, jwt_secret, mediamtx_client))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .layer(TraceLayer::new_for_http());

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
    println!("  help              Show this help");
    println!("  cleanup           Delete recordings (from config storage.base_directory) and ./exports (prompts for confirmation)");
    println!("  merge-test        Merge last two recordings of first camera, output to ./exports/tests/merge_real_half_each.mp4");
    println!();
    println!("User Management:");
    println!("  generate-secret   Generate a new JWT secret for authentication");
    println!("  create-user       Create a new user (interactive)");
    println!("  list-users        List all users");
    println!("  renew-user        Reset user password (interactive)");
    println!("  revoke-user       Delete user (interactive)");
    println!();
    println!("Environment:");
    println!("  CONFIG_PATH   Path to config.json (default: ./config.json)");
    println!("  DATABASE_URL  Database URL (default: sqlite://./sec-cam-api.db)");
    println!("  JWT_SECRET    JWT signing secret (hex-encoded, required for auth)");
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

// ===== User Management CLI Commands =====

fn run_generate_secret() -> anyhow::Result<()> {
    use sec_cam_api::auth::jwt::generate_secret;

    let secret = generate_secret();
    let secret_hex = hex::encode(&secret);

    println!("Generated JWT secret (add to .env or environment):");
    println!("JWT_SECRET={}", secret_hex);
    println!();
    println!("Keep this secret secure and never commit it to version control!");

    Ok(())
}

async fn run_create_user() -> anyhow::Result<()> {
    use std::io::{self, Write};
    use sec_cam_api::auth::hash_password;
    use sec_cam_api::db::models::{User, NewUser};

    // Initialize database
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://./sec-cam-api.db".to_string());
    let pool = db::init_database(&database_url).await?;

    println!("=== Create New User ===");
    println!();

    // Get username
    print!("Username: ");
    io::stdout().flush()?;
    let mut username = String::new();
    io::stdin().read_line(&mut username)?;
    let username = username.trim().to_string();

    if username.is_empty() {
        anyhow::bail!("Username cannot be empty");
    }

    // Check if user exists
    if User::find_by_username(&pool, &username).await?.is_some() {
        anyhow::bail!("User '{}' already exists", username);
    }

    // Get password
    let password = rpassword::prompt_password("Password: ")?;
    let password_confirm = rpassword::prompt_password("Confirm password: ")?;

    if password != password_confirm {
        anyhow::bail!("Passwords do not match");
    }

    if password.len() < 8 {
        anyhow::bail!("Password must be at least 8 characters");
    }

    // Get role
    print!("Role (admin/viewer) [viewer]: ");
    io::stdout().flush()?;
    let mut role = String::new();
    io::stdin().read_line(&mut role)?;
    let role = role.trim();
    let role = if role.is_empty() { "viewer" } else { role };

    if role != "admin" && role != "viewer" {
        anyhow::bail!("Role must be 'admin' or 'viewer'");
    }

    // Get token expiration
    print!("Token expiration (hours) [24]: ");
    io::stdout().flush()?;
    let mut expiration = String::new();
    io::stdin().read_line(&mut expiration)?;
    let expiration = expiration.trim();
    let token_expiration_hours: i64 = if expiration.is_empty() {
        24
    } else {
        expiration
            .parse()
            .map_err(|_| anyhow::anyhow!("Invalid number"))?
    };

    if token_expiration_hours < 1 || token_expiration_hours > 8760 {
        anyhow::bail!("Token expiration must be between 1 and 8760 hours");
    }

    // Hash password
    let password_hash = hash_password(&password)
        .map_err(|e| anyhow::anyhow!("Failed to hash password: {}", e))?;

    // Create user
    let new_user = NewUser {
        username: username.clone(),
        password_hash,
        role: role.to_string(),
        token_expiration_hours,
    };

    User::insert(&pool, new_user).await?;

    println!();
    println!("✓ User '{}' created successfully", username);
    println!("  Role: {}", role);
    println!("  Token expiration: {} hours", token_expiration_hours);

    Ok(())
}

async fn run_list_users() -> anyhow::Result<()> {
    use sec_cam_api::db::models::User;

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://./sec-cam-api.db".to_string());
    let pool = db::init_database(&database_url).await?;

    let users = User::list_all(&pool).await?;

    if users.is_empty() {
        println!("No users found.");
        return Ok(());
    }

    println!();
    println!(
        "{:<20} {:<10} {:<15} {:<20} {:<10}",
        "Username", "Role", "Token Exp (h)", "Created", "Active"
    );
    println!("{:-<80}", "");

    for user in users {
        println!(
            "{:<20} {:<10} {:<15} {:<20} {:<10}",
            user.username,
            user.role,
            user.token_expiration_hours,
            user.created_at.format("%Y-%m-%d %H:%M"),
            if user.active { "Yes" } else { "No" }
        );
    }
    println!();

    Ok(())
}

async fn run_renew_user() -> anyhow::Result<()> {
    use std::io::{self, Write};
    use sec_cam_api::auth::hash_password;
    use sec_cam_api::db::models::User;

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://./sec-cam-api.db".to_string());
    let pool = db::init_database(&database_url).await?;

    println!("=== Renew User Password ===");
    println!();

    print!("Username: ");
    io::stdout().flush()?;
    let mut username = String::new();
    io::stdin().read_line(&mut username)?;
    let username = username.trim().to_string();

    // Check if user exists
    if User::find_by_username(&pool, &username).await?.is_none() {
        anyhow::bail!("User '{}' not found", username);
    }

    let password = rpassword::prompt_password("New password: ")?;
    let password_confirm = rpassword::prompt_password("Confirm password: ")?;

    if password != password_confirm {
        anyhow::bail!("Passwords do not match");
    }

    if password.len() < 8 {
        anyhow::bail!("Password must be at least 8 characters");
    }

    let password_hash = hash_password(&password)
        .map_err(|e| anyhow::anyhow!("Failed to hash password: {}", e))?;

    User::update_password(&pool, &username, &password_hash).await?;

    println!();
    println!("✓ Password for user '{}' updated successfully", username);

    Ok(())
}

async fn run_revoke_user() -> anyhow::Result<()> {
    use std::io::{self, Write};
    use sec_cam_api::db::models::User;

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://./sec-cam-api.db".to_string());
    let pool = db::init_database(&database_url).await?;

    println!("=== Revoke User ===");
    println!();

    print!("Username: ");
    io::stdout().flush()?;
    let mut username = String::new();
    io::stdin().read_line(&mut username)?;
    let username = username.trim().to_string();

    // Check if user exists
    if User::find_by_username(&pool, &username).await?.is_none() {
        anyhow::bail!("User '{}' not found", username);
    }

    print!(
        "Are you sure you want to delete user '{}'? (yes/no): ",
        username
    );
    io::stdout().flush()?;
    let mut confirm = String::new();
    io::stdin().read_line(&mut confirm)?;

    if confirm.trim() != "yes" {
        println!("Aborted.");
        return Ok(());
    }

    User::delete_permanently(&pool, &username).await?;

    println!();
    println!("✓ User '{}' deleted successfully", username);

    Ok(())
}
