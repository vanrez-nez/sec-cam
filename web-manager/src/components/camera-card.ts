import { LitElement, html, css } from 'lit';
import { customElement, property, state } from 'lit/decorators.js';
import type { CameraWithStatus } from '../types/camera';
import { getStatusIcon } from '../types/camera';
import { apiClient } from '../utils/api-client';
import './base/base-icon';
import './base/base-card';

@customElement('camera-card')
export class CameraCard extends LitElement {
  @property({ type: Object }) camera!: CameraWithStatus;
  @state() private previewBlobUrl?: string;
  @state() private previewError = false;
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
      font-size: var(--font-size-lg);
      font-weight: var(--font-weight-bold);
      color: var(--color-text-primary);
    }

    .camera-status {
      display: flex;
      align-items: center;
      gap: var(--spacing-xs);
      font-size: var(--font-size-sm);
      color: var(--color-text-secondary);
    }

    .status-text {
      text-transform: capitalize;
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
    if (this.camera?.preview_url && this.camera.preview.enabled) {
      // Fetch preview immediately
      this.fetchPreview();

      // Set up auto-refresh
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
    const connectionIcon = status
      ? getStatusIcon(status.connection_status)
      : 'status-offline';
    const connectionStatus = status?.connection_status || 'unknown';
    const isOffline = connectionStatus === 'offline';

    return html`
      <base-card clickable @card-click="${this.handleClick}">
        <div class="card-content">
          <div class="preview ${isOffline ? 'offline' : ''}">
            ${this.previewBlobUrl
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
            <div class="camera-name">${this.camera.name}</div>

            ${!this.camera.enabled
              ? html`<span class="disabled-badge">Disabled</span>`
              : ''}

            ${status
              ? html`
                  <div class="camera-status">
                    <base-icon name="${connectionIcon}" size="sm"></base-icon>
                    <span class="status-text">${connectionStatus}</span>
                  </div>
                `
              : html`
                  <div class="camera-status">
                    <span>Status unavailable</span>
                  </div>
                `}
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
