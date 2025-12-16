# Quick Start Guide

Get sec-cam running in 5 minutes!

## Step 1: Test Locally with Docker

This tests the application with a simulated RTSP camera:

```bash
# Make sure you're in the sec-cam directory
cd /Users/vanrez/Documents/native_dev/sec-cam

# Start test environment
./scripts/test-local.sh

# Wait 30-60 seconds, then check recordings
ls -la recordings/Test_Camera/

# You should see .mp4 files being created!
```

**View logs**:
```bash
docker-compose logs -f sec-cam
```

**Stop test**:
```bash
docker-compose down
```

## Step 2: Cross-Compile for Raspberry Pi

Build the ARM64 binary for your Raspberry Pi:

```bash
# Build (takes 5-10 minutes first time, then cached)
./scripts/build-arm.sh

# Output will be in: dist/arm64/sec-cam
```

## Step 3: Deploy to Raspberry Pi

### Prerequisites on Raspberry Pi

SSH into your Pi and install FFmpeg:

```bash
ssh pi@192.168.1.100  # Replace with your Pi's IP

# On the Pi, install FFmpeg
sudo apt-get update
sudo apt-get install -y ffmpeg

# Exit SSH
exit
```

### Deploy

```bash
# From your Mac, deploy to Pi
./scripts/deploy-pi.sh pi@192.168.1.100  # Replace with your Pi's IP
```

This will:
- Upload the binary
- Create config file
- Install systemd service

### Configure Your Camera

```bash
# SSH into Pi
ssh pi@192.168.1.100

# Edit config with your camera details
cd sec-cam
nano config.json
```

Edit these fields:
```json
{
  "cameras": [{
    "rtsp_url": "rtsp://192.168.1.90:554/stream1",  # Your camera IP
    "username": "your_username",
    "password": "your_password"
  }]
}
```

Save (Ctrl+X, Y, Enter)

### Start Recording

```bash
# Start the service
sudo systemctl start sec-cam

# Check status
sudo systemctl status sec-cam

# Should show: Active: active (running)
```

### View Live Logs

```bash
sudo journalctl -u sec-cam -f
```

You should see:
```
INFO sec-cam starting...
INFO Configuration loaded
INFO Starting FFmpeg recording
INFO FFmpeg process started successfully
```

### Check Recordings

```bash
ls -la ~/sec-cam/recordings/
```

After 1 hour (or whatever split_value you set), you'll see video files!

## Step 4: Verify It's Working

### Test 1: Check Process

```bash
# On Raspberry Pi
ps aux | grep sec-cam

# Should show the sec-cam process running
```

### Test 2: Check FFmpeg

```bash
ps aux | grep ffmpeg

# Should show ffmpeg recording
```

### Test 3: Check File Growth

```bash
# Watch file being written
watch -n 1 'ls -lh ~/sec-cam/recordings/*/*.mp4 | tail -5'

# File size should be growing
```

## Troubleshooting

### "FFmpeg not found"

```bash
# On Raspberry Pi
sudo apt-get install -y ffmpeg
ffmpeg -version  # Should show version
```

### "Connection refused"

```bash
# Test camera connection
ffprobe -rtsp_transport tcp \
  -i "rtsp://username:password@192.168.1.90:554/stream1"

# Should show video stream info
```

### "Permission denied"

```bash
# On Raspberry Pi
chmod +x ~/sec-cam/sec-cam
sudo chown -R pi:pi ~/sec-cam/
```

### Service won't start

```bash
# Check detailed logs
sudo journalctl -u sec-cam -n 50

# Check config
cd ~/sec-cam
./sec-cam config.json  # Run manually to see errors
```

## What's Next?

### Monitor Disk Space

```bash
# Check disk usage
df -h ~/sec-cam/recordings/

# Set up automatic retention
# (This is in config.json - keep_hours setting)
```

### Add More Cameras

Edit `~/sec-cam/config.json` and add more camera objects to the `cameras` array, then:

```bash
sudo systemctl restart sec-cam
```

### View Recordings

```bash
# Copy to your computer
scp -r pi@192.168.1.100:~/sec-cam/recordings/Camera_Name/2024-12-16/*.mp4 ./

# Or play directly with VLC, mpv, etc.
```

### Enable Auto-Start on Boot

Already done! The systemd service is set to start on boot.

## Quick Reference

| Task | Command |
|------|---------|
| View logs | `sudo journalctl -u sec-cam -f` |
| Restart service | `sudo systemctl restart sec-cam` |
| Stop service | `sudo systemctl stop sec-cam` |
| Check status | `sudo systemctl status sec-cam` |
| Edit config | `nano ~/sec-cam/config.json` |
| Check recordings | `ls -la ~/sec-cam/recordings/` |
| Check disk space | `df -h ~/sec-cam/recordings/` |
| Redeploy | `./scripts/deploy-pi.sh pi@192.168.1.100` |

## Expected Performance (Raspberry Pi 4)

- **CPU Usage**: 5-10% per camera (with stream copy)
- **Memory**: ~50-100MB per camera
- **Disk I/O**: ~20-40 MB/s (depends on camera bitrate)
- **Storage**: ~2GB per hour per 1080p camera

## Success! 🎉

If you see video files in `~/sec-cam/recordings/`, you're all set!

The system will now:
- ✅ Record continuously
- ✅ Split files automatically (every 1 hour by default)
- ✅ Delete old recordings (after 7 days by default)
- ✅ Auto-restart on failures
- ✅ Start on boot

For more details, see:
- [README.md](README.md) - Full documentation
- [DOCKER.md](DOCKER.md) - Docker & cross-compilation
- [config.example.json](config.example.json) - All configuration options
