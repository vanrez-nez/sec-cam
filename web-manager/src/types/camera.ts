export interface CameraWithStatus {
  id: string;
  name: string;
  enabled: boolean;
  rtsp_url: string;
  username: string;
  password: string;
  recording: RecordingConfig;
  preview: PreviewConfig;
  retention: RetentionConfig;
  reconnect: ReconnectConfig;
  status?: CameraStatus | null;
  preview_url?: string;
}

export interface RecordingConfig {
  enabled: boolean;
  split_method: 'time' | 'size';
  split_value: string;
  codec: string;
  container: string;
}

export interface PreviewConfig {
  enabled: boolean;
  mode: string;
  interval: string;
  resolution: string;
  quality: number;
}

export interface RetentionConfig {
  enabled: boolean;
  keep_hours?: number;
  max_storage_mb?: number;
  min_free_space_mb?: number;
  max_disk_usage_percent?: number;
  check_interval: string;
}

export interface ReconnectConfig {
  max_attempts: number;
  initial_delay_secs: number;
  max_delay_secs: number;
  backoff_multiplier: number;
}

export interface CameraStatus {
  status: string;
  last_heartbeat?: number | null;
  updated_at: number;
}

export type RecordingState = 'online' | 'offline';

export function getStatusColor(state: string): string {
  switch (state) {
    case 'online':
      return 'var(--color-success)';
    case 'offline':
    default:
      return 'var(--color-secondary)';
  }
}

export function getStatusIcon(state: string): string {
  switch (state) {
    case 'online':
      return 'status-recording';
    case 'offline':
    default:
      return 'status-offline';
  }
}

export function formatTimestamp(timestamp: number | null | undefined): string {
  if (!timestamp) return 'Never';

  const now = Date.now() / 1000;
  const diff = now - timestamp;

  if (diff < 60) return 'Just now';
  if (diff < 3600) return `${Math.floor(diff / 60)} min ago`;
  if (diff < 86400) return `${Math.floor(diff / 3600)} hours ago`;
  return `${Math.floor(diff / 86400)} days ago`;
}
