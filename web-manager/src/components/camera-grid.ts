import { LitElement, html, css } from 'lit';
import { customElement, property } from 'lit/decorators.js';
import type { CameraWithStatus } from '../types/camera';
import './camera-card';
import './base/base-loader';

@customElement('camera-grid')
export class CameraGrid extends LitElement {
  @property({ type: Array }) cameras: CameraWithStatus[] = [];
  @property({ type: Boolean }) loading = false;

  static styles = css`
    :host {
      display: block;
    }

    .container {
      padding: var(--spacing-lg);
      max-width: var(--max-content-width);
      margin: 0 auto;
    }

    .header {
      margin-bottom: var(--spacing-xl);
    }

    h2 {
      font-size: var(--font-size-xl);
      font-weight: var(--font-weight-bold);
      color: var(--color-text-primary);
      margin-bottom: var(--spacing-xs);
    }

    .subtitle {
      font-size: var(--font-size-md);
      color: var(--color-text-secondary);
    }

    .grid {
      display: grid;
      grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
      gap: var(--spacing-lg);
      align-items: stretch;
    }

    .empty-state {
      text-align: center;
      padding: var(--spacing-2xl);
      color: var(--color-text-secondary);
    }

    .empty-state base-icon {
      margin: 0 auto var(--spacing-md);
      opacity: 0.5;
    }

    .loading-state {
      display: flex;
      justify-content: center;
      padding: var(--spacing-2xl);
    }

    @media (max-width: 768px) {
      .grid {
        grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
      }
    }

    @media (max-width: 480px) {
      .grid {
        grid-template-columns: 1fr;
      }

      .container {
        padding: var(--spacing-md);
      }
    }
  `;

  render() {
    if (this.loading) {
      return html`
        <div class="container">
          <div class="loading-state">
            <base-loader size="lg"></base-loader>
          </div>
        </div>
      `;
    }

    if (this.cameras.length === 0) {
      return html`
        <div class="container">
          <div class="empty-state">
            <base-icon name="camera" size="lg"></base-icon>
            <div>
              <h3>No cameras configured</h3>
              <p>Add a camera to get started</p>
            </div>
          </div>
        </div>
      `;
    }

    return html`
      <div class="container">
        <div class="header">
          <h2>Cameras</h2>
          <div class="subtitle">
            ${this.cameras.length} camera${this.cameras.length !== 1 ? 's' : ''}
            configured
          </div>
        </div>

        <div class="grid">
          ${this.cameras.map(
            (camera) =>
              html`<camera-card .camera="${camera}"></camera-card>`
          )}
        </div>
      </div>
    `;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'camera-grid': CameraGrid;
  }
}
