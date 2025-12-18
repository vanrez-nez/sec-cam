use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, SystemTime};

/// Returns true if ffmpeg/ffprobe are available.
fn has_ffmpeg() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
        && Command::new("ffprobe")
            .arg("-version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
}

fn run_cmd(mut cmd: Command) {
    let output = cmd.output().expect("failed to spawn command");
    if !output.status.success() {
        panic!(
            "command failed: {:?}\nstdout: {}\nstderr: {}",
            cmd,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

fn probe_duration_seconds(path: &PathBuf) -> f64 {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            path.to_str().unwrap(),
        ])
        .output()
        .expect("ffprobe failed");

    assert!(
        output.status.success(),
        "ffprobe duration failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse::<f64>()
        .expect("failed to parse duration")
}

fn has_audio(path: &PathBuf) -> bool {
    Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "a:0",
            "-show_entries",
            "stream=index",
            "-of",
            "csv=p=0",
            path.to_str().unwrap(),
        ])
        .output()
        .map(|o| o.status.success() && !o.stdout.is_empty())
        .unwrap_or(false)
}

fn is_complete_recording(path: &PathBuf, now: SystemTime) -> anyhow::Result<bool> {
    let meta = fs::metadata(path)?;
    if let Ok(modified) = meta.modified() {
        if modified + Duration::from_secs(5) > now {
            return Ok(false);
        }
    }
    let dur = probe_duration_seconds(path);
    Ok(dur > 0.5)
}

fn find_last_two_recordings() -> anyhow::Result<(PathBuf, PathBuf)> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workspace_root = manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .ok_or_else(|| anyhow::anyhow!("workspace root not found"))?;

    // Try config.json base_directory; fallback to ./recordings
    let mut base_dir = workspace_root.join("recordings");
    let config_path = workspace_root.join("config.json");
    if config_path.exists() {
        if let Ok(text) = fs::read_to_string(&config_path) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) {
                if let Some(dir) = val
                    .get("storage")
                    .and_then(|s| s.get("base_directory"))
                    .and_then(|d| d.as_str())
                {
                    base_dir = workspace_root.join(dir);
                }
            }
        }
    }

    let mut cameras: Vec<_> = fs::read_dir(&base_dir)
        .map_err(|e| anyhow::anyhow!("cannot read base dir {:?}: {}", base_dir, e))?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|ft| ft.is_dir()).unwrap_or(false))
        .collect();
    cameras.sort_by_key(|e| e.path());
    let first_cam = cameras
        .first()
        .ok_or_else(|| anyhow::anyhow!("no camera directories under {:?}", base_dir))?
        .path();

    let mut dates: Vec<_> = fs::read_dir(&first_cam)
        .map_err(|e| anyhow::anyhow!("cannot read camera dir {:?}: {}", first_cam, e))?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|ft| ft.is_dir()).unwrap_or(false))
        .collect();
    dates.sort_by_key(|e| e.path());

    let mut files: Vec<PathBuf> = Vec::new();
    let now = SystemTime::now();
    for date_dir in dates {
        let date_path = date_dir.path();
        let mut day_files: Vec<_> = fs::read_dir(&date_path)
            .map_err(|e| anyhow::anyhow!("cannot read date dir {:?}: {}", date_path, e))?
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
    let last = files.pop().unwrap();
    let prev = files.pop().unwrap();
    Ok((prev, last))
}

#[test]
fn merge_trim_two_real_clips_half_each() {
    if !has_ffmpeg() {
        eprintln!("Skipping test: ffmpeg/ffprobe not available");
        return;
    }

    let (clip1, clip2) = find_last_two_recordings().expect("need two recordings under recordings/<camera>/<date>");
    eprintln!("Using recordings:\n  clip1: {}\n  clip2: {}", clip1.display(), clip2.display());

    let dur1 = probe_duration_seconds(&clip1);
    let dur2 = probe_duration_seconds(&clip2);
    assert!(dur1 > 1.0 && dur2 > 1.0, "recordings too short to trim halves");

    let half1 = dur1 / 2.0;
    let half2 = dur2 / 2.0;
    let total = (dur1 - half1) + half2;

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workspace_root = manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root");
    let output_dir = workspace_root.join("exports/tests");
    fs::create_dir_all(&output_dir).expect("create exports/tests dir");
    let output_path = output_dir.join("merge_real_half_each.mp4");
    eprintln!("Writing merged test artifact to {}", output_path.display());

    let mut merge_cmd = Command::new("ffmpeg");
    let video_filter = format!(
        "[0:v]trim=start={:.3},setpts=PTS-STARTPTS[v0];\
         [1:v]trim=end={:.3},setpts=PTS-STARTPTS[v1];\
         [v0][v1]concat=n=2:v=1:a=0[outv]",
        half1, half2
    );

    let has_audio1 = has_audio(&clip1);
    let has_audio2 = has_audio(&clip2);
    let use_audio = has_audio1 && has_audio2;

    let mut filter_complex = video_filter;
    if use_audio {
        filter_complex = format!(
            "{};[0:a]atrim=start={:.3},asetpts=PTS-STARTPTS[a0];\
             [1:a]atrim=end={:.3},asetpts=PTS-STARTPTS[a1];\
             [a0][a1]concat=n=2:v=0:a=1[outa]",
            filter_complex, half1, half2
        );
    }

    merge_cmd.args([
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
        merge_cmd.args(["-map", "[outa]"]);
    }

    merge_cmd.args([
        "-c:v",
        "libx264",
        "-preset",
        "ultrafast",
        "-crf",
        "18",
    ]);

    if use_audio {
        merge_cmd.args(["-c:a", "aac", "-b:a", "128k"]);
    }

    merge_cmd.args(["-movflags", "+faststart", output_path.to_str().unwrap()]);

    run_cmd(merge_cmd);

    let merged_duration = probe_duration_seconds(&output_path);
    let delta = (merged_duration - total).abs();
    assert!(
        delta < 0.3,
        "duration mismatch: got {:.3}s expected {:.3}s (delta {:.3}s)",
        merged_duration,
        total,
        delta
    );
}
