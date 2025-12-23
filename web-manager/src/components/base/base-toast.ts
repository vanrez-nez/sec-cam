import { LitElement, html, css } from 'lit';
import { customElement, property, state } from 'lit/decorators.js';
import './base-icon';

@customElement('base-toast')
export class BaseToast extends LitElement {
  @property() variant: 'info' | 'success' | 'warning' | 'error' = 'info';
  @property() duration = 5000; // Auto-dismiss after 5 seconds by default
  @property({ type: Boolean }) autoDismiss = true;
  @state() private visible = false;

  private dismissTimeout?: number;

  static styles = css`
    :host {
      display: block;
      position: relative;
    }

    :host([hidden]) {
      display: none;
    }

    @keyframes slideIn {
      from {
        transform: translateX(calc(100% + 20px));
        opacity: 0;
      }
      to {
        transform: translateX(0);
        opacity: 1;
      }
    }

    @keyframes slideOut {
      from {
        transform: translateX(0);
        opacity: 1;
      }
      to {
        transform: translateX(calc(100% + 20px));
        opacity: 0;
      }
    }

    .toast {
      display: flex;
      align-items: flex-start;
      gap: var(--spacing-md);
      padding: var(--spacing-md) var(--spacing-lg);
      border-radius: var(--radius-md);
      background: var(--color-surface);
      box-shadow: var(--shadow-lg);
      border-left: 4px solid;
      min-width: 300px;
      max-width: 400px;
      cursor: pointer;
      transition: transform var(--transition-fast);
    }

    .toast:hover {
      transform: scale(1.02);
    }

    .toast.visible {
      animation: slideIn 0.3s cubic-bezier(0.4, 0, 0.2, 1);
    }

    .toast.dismissing {
      animation: slideOut 0.3s cubic-bezier(0.4, 0, 0.2, 1);
    }

    .toast.info {
      border-left-color: #0d6efd;
    }

    .toast.success {
      border-left-color: #198754;
    }

    .toast.warning {
      border-left-color: #ffc107;
    }

    .toast.error {
      border-left-color: var(--color-error);
    }

    .icon {
      flex-shrink: 0;
      margin-top: 2px;
    }

    .toast.info .icon {
      color: #0d6efd;
    }

    .toast.success .icon {
      color: #198754;
    }

    .toast.warning .icon {
      color: #ffc107;
    }

    .toast.error .icon {
      color: var(--color-error);
    }

    .content {
      flex: 1;
      min-width: 0;
      color: var(--color-text-primary);
      font-size: var(--font-size-md);
      line-height: 1.5;
    }

    .close-button {
      flex-shrink: 0;
      background: none;
      border: none;
      padding: 0;
      cursor: pointer;
      color: var(--color-text-secondary);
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
      outline: 2px solid var(--color-primary);
      outline-offset: 2px;
      border-radius: 2px;
    }
  `;

  connectedCallback() {
    super.connectedCallback();
    // Show toast after a brief delay for animation
    requestAnimationFrame(() => {
      this.visible = true;
    });

    // Auto-dismiss if enabled
    if (this.autoDismiss && this.duration > 0) {
      this.dismissTimeout = window.setTimeout(() => {
        this.dismiss();
      }, this.duration);
    }
  }

  disconnectedCallback() {
    super.disconnectedCallback();
    if (this.dismissTimeout) {
      clearTimeout(this.dismissTimeout);
    }
  }

  private getIconName(): string {
    const iconMap = {
      info: 'info',
      success: 'check-circle',
      warning: 'alert-triangle',
      error: 'alert-circle',
    };
    return iconMap[this.variant];
  }

  private dismiss() {
    this.visible = false;

    // Dispatch dismiss event
    this.dispatchEvent(
      new CustomEvent('dismiss', {
        bubbles: true,
        composed: true,
      })
    );

    // Wait for animation to complete before removing from DOM
    setTimeout(() => {
      this.remove();
    }, 300);
  }

  private handleClick() {
    // Click anywhere on toast to dismiss
    this.dismiss();
  }

  private handleCloseClick(e: Event) {
    e.stopPropagation();
    this.dismiss();
  }

  render() {
    return html`
      <div
        class="toast ${this.variant} ${this.visible ? 'visible' : 'dismissing'}"
        role="alert"
        aria-live="polite"
        aria-atomic="true"
        @click="${this.handleClick}"
      >
        <div class="icon">
          <base-icon name="${this.getIconName()}" size="md"></base-icon>
        </div>
        <div class="content">
          <slot></slot>
        </div>
        <button
          class="close-button"
          @click="${this.handleCloseClick}"
          aria-label="Dismiss notification"
        >
          <base-icon name="x" size="sm"></base-icon>
        </button>
      </div>
    `;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'base-toast': BaseToast;
  }
}
