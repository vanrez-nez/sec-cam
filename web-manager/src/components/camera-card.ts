import { LitElement, html, css } from 'lit';
import { customElement, property } from 'lit/decorators.js';
import type { CameraWithStatus } from '../types/camera';
import { getStatusIcon, formatTimestamp } from '../types/camera';
import './base/base-icon';
import './base/base-card';

@customElement('camera-card')
export class CameraCard extends LitElement {
  @property({ type: Object }) camera!: CameraWithStatus;
  @property() previewUrl?: string;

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
    }

    .preview img {
      width: 100%;
      height: 100%;
      object-fit: cover;
    }

    .placeholder {
      display: flex;
      flex-direction: column;
      align-items: center;
      gap: var(--spacing-sm);
      color: var(--color-text-secondary);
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
    const statusIcon = status
      ? getStatusIcon(status.recording_state)
      : 'status-offline';
    const lastHeartbeat = status?.last_heartbeat
      ? formatTimestamp(status.last_heartbeat)
      : 'Never';

    return html`
      <base-card clickable @card-click="${this.handleClick}">
        <div class="card-content">
          <div class="preview">
            ${this.previewUrl
              ? html`<img src="${this.previewUrl}" alt="${this.camera.name}" />`
              : html`
                  <div class="placeholder">
                    <base-icon name="camera" size="lg"></base-icon>
                    <span>No preview available</span>
                  </div>
                `}
          </div>

          <div class="camera-info">
            <div class="camera-name">${this.camera.name}</div>

            ${!this.camera.enabled
              ? html`<span class="disabled-badge">Disabled</span>`
              : ''}

            ${status
              ? html`
                  <div class="camera-status">
                    <base-icon name="${statusIcon}" size="sm"></base-icon>
                    <span class="status-text">${status.recording_state}</span>
                  </div>
                  <div class="camera-status">
                    <span>Last seen: ${lastHeartbeat}</span>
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
