import { LitElement, html, css } from 'lit';
import { customElement, property } from 'lit/decorators.js';
import type { CameraWithStatus } from '../types/camera';
import { getStatusIcon, getRecordingStatusIcon, formatTimestamp } from '../types/camera';
import './base/base-icon';
import './base/base-button';

@customElement('camera-detail')
export class CameraDetail extends LitElement {
  @property({ type: Object }) camera!: CameraWithStatus;

  static styles = css`
    :host {
      display: block;
      width: 100%;
      height: 100%;
    }

    .container {
      padding: var(--spacing-lg);
      max-width: var(--max-content-width);
      margin: 0 auto;
    }

    .header {
      display: flex;
      align-items: center;
      justify-content: space-between;
      margin-bottom: var(--spacing-xl);
      gap: var(--spacing-md);
    }

    .header-left {
      display: flex;
      align-items: center;
      gap: var(--spacing-md);
      flex: 1;
    }

    .back-button {
      display: inline-flex;
      align-items: center;
      justify-content: center;
      width: 40px;
      height: 40px;
      padding: 0;
      background: var(--color-surface);
      border: 1px solid var(--color-border);
      border-radius: var(--radius-md);
      cursor: pointer;
      color: var(--color-text-primary);
      transition: all var(--transition-fast);
    }

    .back-button:hover {
      background: var(--color-background);
    }

    .back-button:active {
      transform: scale(0.95);
    }

    h1 {
      font-size: var(--font-size-2xl);
      font-weight: var(--font-weight-bold);
      color: var(--color-text-primary);
    }

    .preview-section {
      margin-bottom: var(--spacing-xl);
    }

    .preview {
      width: 100%;
      max-width: 800px;
      aspect-ratio: 16/9;
      border-radius: var(--radius-lg);
      background: var(--color-background);
      display: flex;
      align-items: center;
      justify-content: center;
      overflow: hidden;
      border: 1px solid var(--color-border);
    }

    .preview img {
      width: 100%;
      height: 100%;
      object-fit: contain;
    }

    .placeholder {
      display: flex;
      flex-direction: column;
      align-items: center;
      gap: var(--spacing-md);
      color: var(--color-text-secondary);
    }

    .info-section {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
      gap: var(--spacing-lg);
      margin-bottom: var(--spacing-xl);
    }

    .info-card {
      padding: var(--spacing-lg);
      background: var(--color-surface);
      border: 1px solid var(--color-border);
      border-radius: var(--radius-lg);
    }

    .info-card h2 {
      font-size: var(--font-size-lg);
      font-weight: var(--font-weight-bold);
      color: var(--color-text-primary);
      margin-bottom: var(--spacing-md);
    }

    .info-row {
      display: flex;
      justify-content: space-between;
      padding: var(--spacing-sm) 0;
      border-bottom: 1px solid var(--color-border);
    }

    .info-row:last-child {
      border-bottom: none;
    }

    .info-label {
      font-size: var(--font-size-sm);
      color: var(--color-text-secondary);
    }

    .info-value {
      font-size: var(--font-size-sm);
      font-weight: var(--font-weight-medium);
      color: var(--color-text-primary);
    }

    .status-badge {
      display: inline-flex;
      align-items: center;
      gap: var(--spacing-xs);
      padding: var(--spacing-xs) var(--spacing-sm);
      border-radius: var(--radius-sm);
      font-size: var(--font-size-sm);
      font-weight: var(--font-weight-medium);
    }

    .status-badge.online {
      background: rgba(40, 167, 69, 0.1);
      color: var(--color-success);
    }

    .status-badge.offline {
      background: rgba(108, 117, 125, 0.1);
      color: var(--color-secondary);
    }

    .status-badge.unknown {
      background: rgba(255, 193, 7, 0.1);
      color: var(--color-warning);
    }

    .status-badge.recording {
      background: rgba(40, 167, 69, 0.1);
      color: var(--color-success);
    }

    .status-badge.idle {
      background: rgba(255, 193, 7, 0.1);
      color: var(--color-warning);
    }

    .status-badge.error {
      background: rgba(220, 53, 69, 0.1);
      color: var(--color-error);
    }

    .actions {
      display: flex;
      gap: var(--spacing-md);
      flex-wrap: wrap;
    }

    @media (max-width: 768px) {
      .container {
        padding: var(--spacing-md);
      }

      h1 {
        font-size: var(--font-size-xl);
      }

      .info-section {
        grid-template-columns: 1fr;
      }
    }
  `;

  private handleBack() {
    this.dispatchEvent(
      new CustomEvent('back', {
        bubbles: true,
        composed: true,
      })
    );
  }

  render() {
    const status = this.camera.status;
    const connectionIcon = status
      ? getStatusIcon(status.connection_status)
      : 'status-offline';
    const recordingIcon = status
      ? getRecordingStatusIcon(status.recording_status)
      : 'help-circle';
    const connectionClass = status?.connection_status || 'unknown';
    const recordingClass = status?.recording_status || 'idle';
    const lastPing = status?.last_ping
      ? formatTimestamp(status.last_ping)
      : 'Never';
    const lastHeartbeat = status?.last_heartbeat
      ? formatTimestamp(status.last_heartbeat)
      : 'Never';

    return html`
      <div class="container">
        <div class="header">
          <div class="header-left">
            <button
              class="back-button"
              @click="${this.handleBack}"
              aria-label="Back"
            >
              <base-icon name="arrow-left" size="md"></base-icon>
            </button>
            <h1>${this.camera.name}</h1>
          </div>
        </div>

        <div class="preview-section">
          <div class="preview">
            <div class="placeholder">
              <base-icon name="camera" size="lg"></base-icon>
              <span>Live preview not available</span>
            </div>
          </div>
        </div>

        <div class="info-section">
          <div class="info-card">
            <h2>Status</h2>
            <div class="info-row">
              <span class="info-label">Connection</span>
              <span class="status-badge ${connectionClass}">
                <base-icon name="${connectionIcon}" size="sm"></base-icon>
                <span>${status?.connection_status || 'Unknown'}</span>
              </span>
            </div>
            <div class="info-row">
              <span class="info-label">Recording</span>
              <span class="status-badge ${recordingClass}">
                <base-icon name="${recordingIcon}" size="sm"></base-icon>
                <span>${status?.recording_status || 'Idle'}</span>
              </span>
            </div>
            <div class="info-row">
              <span class="info-label">Last Ping</span>
              <span class="info-value">${lastPing}</span>
            </div>
            <div class="info-row">
              <span class="info-label">Last Heartbeat</span>
              <span class="info-value">${lastHeartbeat}</span>
            </div>
            <div class="info-row">
              <span class="info-label">Enabled</span>
              <span class="info-value">${this.camera.enabled ? 'Yes' : 'No'}</span>
            </div>
          </div>

          <div class="info-card">
            <h2>Camera Information</h2>
            <div class="info-row">
              <span class="info-label">Camera ID</span>
              <span class="info-value">${this.camera.id}</span>
            </div>
            <div class="info-row">
              <span class="info-label">Resolution</span>
              <span class="info-value">${this.camera.preview.resolution}</span>
            </div>
            <div class="info-row">
              <span class="info-label">Recording</span>
              <span class="info-value">${this.camera.recording.enabled ? 'Enabled' : 'Disabled'}</span>
            </div>
            <div class="info-row">
              <span class="info-label">Preview Interval</span>
              <span class="info-value">${this.camera.preview.interval}</span>
            </div>
          </div>

          <div class="info-card">
            <h2>Recording Settings</h2>
            <div class="info-row">
              <span class="info-label">Split Method</span>
              <span class="info-value">${this.camera.recording.split_method}</span>
            </div>
            <div class="info-row">
              <span class="info-label">Split Value</span>
              <span class="info-value">${this.camera.recording.split_value}</span>
            </div>
            <div class="info-row">
              <span class="info-label">Codec</span>
              <span class="info-value">${this.camera.recording.codec}</span>
            </div>
            <div class="info-row">
              <span class="info-label">Container</span>
              <span class="info-value">${this.camera.recording.container}</span>
            </div>
          </div>
        </div>

        <div class="actions">
          <base-button variant="primary" disabled>View Recordings</base-button>
          <base-button variant="secondary" disabled>Settings</base-button>
        </div>
      </div>
    `;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'camera-detail': CameraDetail;
  }
}
