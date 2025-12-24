import { LitElement, html, css } from 'lit';
import { customElement, property, state } from 'lit/decorators.js';
import type { CameraWithStatus } from '../types/camera';
import { apiClient } from '../utils/api-client';
import './base/base-icon';
import './base/base-card';
import './webrtc-player';

@customElement('camera-card')
export class CameraCard extends LitElement {
  @property({ type: Object }) camera!: CameraWithStatus;
  @state() private previewBlobUrl?: string;
  @state() private previewError = false;
  @state() private webrtcInfo?: { whep_url: string };
  private refreshInterval?: number;
  private currentBlobUrl?: string;

  static styles = css`
    :host {
      display: flex;
      flex-direction: column;
      height: 100%;
    }

    .card-content {
      display: flex;
      flex-direction: column;
      gap: var(--spacing-md);
      flex: 1;
    }

    .preview {
      width: 100%;
      aspect-ratio: 4/3;
      border-radius: var(--radius-md);
      background: var(--color-background);
      display: flex;
      align-items: center;
      justify-content: center;
      overflow: hidden;
      position: relative;
    }

    .preview img {
      width: 100%;
      height: 100%;
      object-fit: cover;
      transition: opacity var(--transition-normal);
    }

    .preview.offline img {
      opacity: 0.25;
    }

    .preview.offline .placeholder {
      opacity: 0.25;
    }

    .offline-overlay {
      position: absolute;
      top: 50%;
      left: 50%;
      transform: translate(-50%, -50%);
      background: rgba(0, 0, 0, 0.5);
      color: white;
      padding: var(--spacing-sm) var(--spacing-md);
      border-radius: var(--radius-md);
      font-size: var(--font-size-sm);
      font-weight: var(--font-weight-medium);
      line-height: 1;
      display: flex;
      align-items: center;
      justify-content: center;
      z-index: 1;
    }

    .placeholder {
      display: flex;
      flex-direction: column;
      align-items: center;
      gap: var(--spacing-sm);
      color: var(--color-text-secondary);
      transition: opacity var(--transition-normal);
    }

    .camera-info {
      display: flex;
      flex-direction: column;
      gap: var(--spacing-xs);
    }

    .camera-name {
      display: flex;
      align-items: center;
      gap: var(--spacing-sm);
      font-size: var(--font-size-md);
      font-weight: var(--font-weight-bold);
      color: var(--color-text-primary);
    }

    .status-dot {
      width: 10px;
      height: 10px;
      border-radius: 50%;
      flex-shrink: 0;
    }

    .status-dot.online {
      background-color: var(--color-success);
    }

    .status-dot.offline {
      background-color: var(--color-secondary);
    }

    .status-dot.unknown {
      background-color: var(--color-warning);
    }

    .disabled-badge {
      display: inline-block;
      padding: var(--spacing-xs) var(--spacing-sm);
      background: var(--color-secondary);
      color: white;
      border-radius: var(--radius-sm);
      font-size: var(--font-size-xs);
      font-weight: var(--font-weight-medium);
    }
  `;

  connectedCallback() {
    super.connectedCallback();
    this.startPreviewFetching();
  }

  disconnectedCallback() {
    super.disconnectedCallback();
    this.stopPreviewFetching();
    this.cleanupBlobUrl();
  }

  updated(changedProperties: Map<string, any>) {
    super.updated(changedProperties);
    if (changedProperties.has('camera')) {
      this.stopPreviewFetching();
      this.startPreviewFetching();
    }
  }

  private startPreviewFetching() {
    if (!this.camera?.preview_url || !this.camera.preview.enabled) {
      return;
    }

    if (this.camera.preview.mode === 'live') {
      // Fetch WebRTC info for live streaming
      this.fetchWebRtcInfo();
    } else {
      // Fetch static preview immediately
      this.fetchPreview();

      // Set up auto-refresh for static previews
      const intervalMs = this.parseInterval(this.camera.preview.interval);
      this.refreshInterval = window.setInterval(() => {
        this.fetchPreview();
      }, intervalMs);
    }
  }

  private stopPreviewFetching() {
    if (this.refreshInterval !== undefined) {
      window.clearInterval(this.refreshInterval);
      this.refreshInterval = undefined;
    }
  }

  private async fetchPreview() {
    if (!this.camera?.preview_url) {
      return;
    }

    try {
      this.previewError = false;
      const blob = await apiClient.getBlob(this.camera.preview_url);

      // Clean up old blob URL before creating new one
      this.cleanupBlobUrl();

      // Create new blob URL
      this.currentBlobUrl = URL.createObjectURL(blob);
      this.previewBlobUrl = this.currentBlobUrl;
    } catch (error) {
      console.error('Failed to fetch preview:', error);
      this.previewError = true;
      this.previewBlobUrl = undefined;
    }
  }

  private cleanupBlobUrl() {
    if (this.currentBlobUrl) {
      URL.revokeObjectURL(this.currentBlobUrl);
      this.currentBlobUrl = undefined;
    }
  }

  private async fetchWebRtcInfo() {
    if (!this.camera?.preview_url) {
      return;
    }

    try {
      const info = await apiClient.get<{ whep_url: string }>(this.camera.preview_url);
      this.webrtcInfo = info;
    } catch (error) {
      console.error('Failed to fetch WebRTC info:', error);
      this.previewError = true;
    }
  }

  private parseInterval(interval: string): number {
    const value = parseInt(interval, 10);
    const unit = interval.slice(-1);

    switch (unit) {
      case 's': return value * 1000;
      case 'm': return value * 60 * 1000;
      case 'h': return value * 60 * 60 * 1000;
      default: return 60 * 1000; // Default to 1 minute
    }
  }

  private handleImageError(e: Event) {
    const img = e.target as HTMLImageElement;
    img.style.display = 'none';
  }

  private handleClick() {
    this.dispatchEvent(
      new CustomEvent('camera-select', {
        detail: this.camera,
        bubbles: true,
        composed: true,
      })
    );
  }

  render() {
    const status = this.camera.status;
    const connectionStatus = status?.connection_status || 'unknown';
    const isOffline = connectionStatus === 'offline';
    const isLiveMode = this.camera.preview.mode === 'live';

    return html`
      <base-card clickable @card-click="${this.handleClick}">
        <div class="card-content">
          <div class="preview ${isOffline ? 'offline' : ''}">
            ${isLiveMode && this.webrtcInfo
              ? html`
                  <webrtc-player
                    .whepUrl="${this.webrtcInfo.whep_url}"
                    .cameraId="${this.camera.id}"
                  ></webrtc-player>
                `
              : this.previewBlobUrl
              ? html`<img
                  src="${this.previewBlobUrl}"
                  alt="${this.camera.name}"
                  @error="${this.handleImageError}"
                />`
              : html`
                  <div class="placeholder">
                    <base-icon name="camera" size="lg"></base-icon>
                    <span>${this.previewError ? 'Failed to load preview' : 'No preview available'}</span>
                  </div>
                `}
            ${isOffline
              ? html`
                  <div class="offline-overlay">
                    <span>Offline</span>
                  </div>
                `
              : ''}
          </div>

          <div class="camera-info">
            <div class="camera-name">
              <span class="status-dot ${connectionStatus}"></span>
              <span>${this.camera.name}</span>
            </div>

            ${!this.camera.enabled
              ? html`<span class="disabled-badge">Disabled</span>`
              : ''}
          </div>
        </div>
      </base-card>
    `;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'camera-card': CameraCard;
  }
}
