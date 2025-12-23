import { LitElement, html, css } from 'lit';
import { customElement } from 'lit/decorators.js';

@customElement('toast-container')
export class ToastContainer extends LitElement {
  static styles = css`
    :host {
      position: fixed;
      top: var(--spacing-lg);
      right: var(--spacing-lg);
      z-index: 9999;
      display: flex;
      flex-direction: column;
      gap: var(--spacing-md);
      pointer-events: none;
    }

    ::slotted(*) {
      pointer-events: auto;
    }

    @media (max-width: 640px) {
      :host {
        top: var(--spacing-md);
        right: var(--spacing-md);
        left: var(--spacing-md);
      }
    }
  `;

  render() {
    return html`<slot></slot>`;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'toast-container': ToastContainer;
  }
}
