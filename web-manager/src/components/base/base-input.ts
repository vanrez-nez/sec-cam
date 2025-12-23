import { LitElement, html, css } from 'lit';
import { customElement, property } from 'lit/decorators.js';

@customElement('base-input')
export class BaseInput extends LitElement {
  @property() label = '';
  @property() type: 'text' | 'password' | 'email' = 'text';
  @property() placeholder = '';
  @property() value = '';
  @property() error = '';
  @property({ type: Boolean }) disabled = false;
  @property({ type: Boolean }) required = false;

  static styles = css`
    :host {
      display: block;
    }

    .input-group {
      display: flex;
      flex-direction: column;
      gap: var(--spacing-xs);
    }

    label {
      font-size: var(--font-size-sm);
      font-weight: var(--font-weight-medium);
      color: var(--color-text-primary);
    }

    label .required {
      color: var(--color-error);
      margin-left: var(--spacing-xs);
    }

    input {
      width: 100%;
      padding: var(--spacing-sm) var(--spacing-md);
      font-family: var(--font-family);
      font-size: var(--font-size-md);
      color: var(--color-text-primary);
      background: var(--color-surface);
      border: 1px solid var(--color-border);
      border-radius: var(--radius-md);
      transition: all var(--transition-fast);
      outline: none;
      box-sizing: border-box;
    }

    input:focus {
      border-color: var(--color-primary);
      box-shadow: 0 0 0 3px rgba(0, 123, 255, 0.1);
    }

    input:disabled {
      opacity: 0.5;
      cursor: not-allowed;
    }

    input.error {
      border-color: var(--color-error);
    }

    input.error:focus {
      box-shadow: 0 0 0 3px rgba(220, 53, 69, 0.1);
    }

    .error-message {
      font-size: var(--font-size-sm);
      color: var(--color-error);
    }
  `;

  private handleInput(e: Event) {
    const input = e.target as HTMLInputElement;
    this.value = input.value;
    this.dispatchEvent(
      new CustomEvent('input-change', {
        detail: { value: input.value },
        bubbles: true,
        composed: true,
      })
    );
  }

  render() {
    return html`
      <div class="input-group">
        ${this.label
          ? html`
              <label>
                ${this.label}
                ${this.required ? html`<span class="required">*</span>` : ''}
              </label>
            `
          : ''}
        <input
          type="${this.type}"
          placeholder="${this.placeholder}"
          .value="${this.value}"
          ?disabled="${this.disabled}"
          ?required="${this.required}"
          class="${this.error ? 'error' : ''}"
          @input="${this.handleInput}"
        />
        ${this.error
          ? html`<span class="error-message">${this.error}</span>`
          : ''}
      </div>
    `;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'base-input': BaseInput;
  }
}
