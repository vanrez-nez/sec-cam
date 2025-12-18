import { LitElement, html, css } from 'lit';
import { customElement, property } from 'lit/decorators.js';

@customElement('base-loader')
export class BaseLoader extends LitElement {
  @property() size: 'sm' | 'md' | 'lg' = 'md';
  @property() color?: string;

  static styles = css`
    :host {
      display: inline-flex;
      align-items: center;
      justify-content: center;
    }

    .loader {
      border-radius: var(--radius-full);
      border-style: solid;
      border-color: currentColor;
      border-top-color: transparent;
      animation: spin 0.8s linear infinite;
    }

    /* Sizes */
    .loader.sm {
      width: 16px;
      height: 16px;
      border-width: 2px;
    }

    .loader.md {
      width: 32px;
      height: 32px;
      border-width: 3px;
    }

    .loader.lg {
      width: 48px;
      height: 48px;
      border-width: 4px;
    }

    @keyframes spin {
      to {
        transform: rotate(360deg);
      }
    }
  `;

  render() {
    const style = this.color ? `color: ${this.color}` : '';
    return html`
      <div class="loader ${this.size}" style="${style}"></div>
    `;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'base-loader': BaseLoader;
  }
}
