import { LitElement, html, css } from 'lit';
import { customElement, property } from 'lit/decorators.js';
import './base-icon';

@customElement('base-alert')
export class BaseAlert extends LitElement {
  @property() variant: 'info' | 'success' | 'warning' | 'error' = 'info';
  @property({ type: Boolean }) dismissible = false;

  static styles = css`
    :host {
      display: block;
      animation: fadeIn 0.2s ease-in;
    }

    :host([hidden]) {
      display: none;
    }

    @keyframes fadeIn {
      from {
        opacity: 0;
        transform: translateY(-4px);
      }
      to {
        opacity: 1;
        transform: translateY(0);
      }
    }

    @keyframes fadeOut {
      from {
        opacity: 1;
        transform: translateY(0);
      }
      to {
        opacity: 0;
        transform: translateY(-4px);
      }
    }

    .alert {
      display: flex;
      align-items: flex-start;
      gap: var(--spacing-md);
      padding: var(--spacing-md);
      border-radius: var(--radius-md);
      border: 1px solid;
      font-size: var(--font-size-md);
      line-height: 1.5;
    }

    .alert.info {
      background: rgba(13, 110, 253, 0.1);
      border-color: rgba(13, 110, 253, 0.3);
      color: #084298;
    }

    .alert.success {
      background: rgba(25, 135, 84, 0.1);
      border-color: rgba(25, 135, 84, 0.3);
      color: #0a3622;
    }

    .alert.warning {
      background: rgba(255, 193, 7, 0.1);
      border-color: rgba(255, 193, 7, 0.3);
      color: #664d03;
    }

    .alert.error {
      background: rgba(220, 53, 69, 0.1);
      border-color: var(--color-error);
      color: var(--color-error);
    }

    .icon {
      flex-shrink: 0;
      margin-top: 2px;
    }

    .alert.info .icon {
      color: #0d6efd;
    }

    .alert.success .icon {
      color: #198754;
    }

    .alert.warning .icon {
      color: #ffc107;
    }

    .alert.error .icon {
      color: var(--color-error);
    }

    .content {
      flex: 1;
      min-width: 0;
    }

    .close-button {
      flex-shrink: 0;
      background: none;
      border: none;
      padding: 0;
      cursor: pointer;
      color: currentColor;
      opacity: 0.6;
      transition: opacity var(--transition-fast);
      display: flex;
      align-items: center;
      justify-content: center;
    }

    .close-button:hover {
      opacity: 1;
    }

    .close-button:focus-visible {
      outline: 2px solid currentColor;
      outline-offset: 2px;
      border-radius: 2px;
    }
  `;

  private getIconName(): string {
    const iconMap = {
      info: 'info',
      success: 'check-circle',
      warning: 'alert-triangle',
      error: 'alert-circle',
    };
    return iconMap[this.variant];
  }

  private handleDismiss() {
    this.dispatchEvent(
      new CustomEvent('dismiss', {
        bubbles: true,
        composed: true,
      })
    );

    // Add fade out animation before hiding
    this.style.animation = 'fadeOut 0.2s ease-out';
    setTimeout(() => {
      this.hidden = true;
    }, 200);
  }

  render() {
    return html`
      <div class="alert ${this.variant}" role="alert">
        <div class="icon">
          <base-icon name="${this.getIconName()}" size="md"></base-icon>
        </div>
        <div class="content">
          <slot></slot>
        </div>
        ${this.dismissible
          ? html`
              <button
                class="close-button"
                @click="${this.handleDismiss}"
                aria-label="Dismiss alert"
              >
                <base-icon name="x" size="md"></base-icon>
              </button>
            `
          : ''}
      </div>
    `;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'base-alert': BaseAlert;
  }
}
