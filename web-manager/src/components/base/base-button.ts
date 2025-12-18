import { LitElement, html, css } from 'lit';
import { customElement, property } from 'lit/decorators.js';

@customElement('base-button')
export class BaseButton extends LitElement {
  @property() variant: 'primary' | 'secondary' | 'ghost' | 'danger' = 'primary';
  @property() size: 'sm' | 'md' | 'lg' = 'md';
  @property() type: 'button' | 'submit' | 'reset' = 'button';
  @property({ type: Boolean }) disabled = false;
  @property({ type: Boolean }) loading = false;

  static styles = css`
    :host {
      display: inline-block;
    }

    button {
      display: inline-flex;
      align-items: center;
      justify-content: center;
      gap: var(--spacing-sm);
      border: none;
      border-radius: var(--radius-md);
      font-family: var(--font-family);
      font-weight: var(--font-weight-medium);
      cursor: pointer;
      transition: all var(--transition-fast);
      white-space: nowrap;
      user-select: none;
    }

    button:focus-visible {
      outline: 2px solid var(--color-primary);
      outline-offset: 2px;
    }

    /* Sizes */
    button.sm {
      padding: var(--spacing-xs) var(--spacing-md);
      font-size: var(--font-size-sm);
      min-height: 32px;
    }

    button.md {
      padding: var(--spacing-sm) var(--spacing-lg);
      font-size: var(--font-size-md);
      min-height: 40px;
    }

    button.lg {
      padding: var(--spacing-md) var(--spacing-xl);
      font-size: var(--font-size-lg);
      min-height: 48px;
    }

    /* Variants */
    button.primary {
      background: var(--color-primary);
      color: white;
    }

    button.primary:hover:not(:disabled) {
      filter: brightness(1.1);
    }

    button.primary:active:not(:disabled) {
      filter: brightness(0.9);
    }

    button.secondary {
      background: var(--color-surface);
      color: var(--color-text-primary);
      border: 1px solid var(--color-border);
    }

    button.secondary:hover:not(:disabled) {
      background: var(--color-border);
    }

    button.ghost {
      background: transparent;
      color: var(--color-text-primary);
    }

    button.ghost:hover:not(:disabled) {
      background: var(--color-surface);
    }

    button.danger {
      background: var(--color-error);
      color: white;
    }

    button.danger:hover:not(:disabled) {
      filter: brightness(1.1);
    }

    button.danger:active:not(:disabled) {
      filter: brightness(0.9);
    }

    /* States */
    button:disabled {
      opacity: 0.5;
      cursor: not-allowed;
    }

    .spinner {
      width: 16px;
      height: 16px;
      border: 2px solid currentColor;
      border-top-color: transparent;
      border-radius: var(--radius-full);
      animation: spin 0.8s linear infinite;
    }

    @keyframes spin {
      to {
        transform: rotate(360deg);
      }
    }
  `;

  private handleClick(e: Event) {
    // If this is a submit button, manually submit the parent form
    if (this.type === 'submit') {
      const form = this.closest('form');
      if (form) {
        // Prevent the default button click
        e.preventDefault();
        // Trigger form submission
        form.requestSubmit();
      }
    }
  }

  render() {
    return html`
      <button
        type="${this.type}"
        class="${this.variant} ${this.size}"
        ?disabled="${this.disabled || this.loading}"
        @click="${this.handleClick}"
      >
        ${this.loading ? html`<div class="spinner"></div>` : ''}
        <slot></slot>
      </button>
    `;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'base-button': BaseButton;
  }
}
