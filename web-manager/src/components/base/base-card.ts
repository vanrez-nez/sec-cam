import { LitElement, html, css } from 'lit';
import { customElement, property } from 'lit/decorators.js';

@customElement('base-card')
export class BaseCard extends LitElement {
  @property() padding: 'sm' | 'md' | 'lg' = 'md';
  @property({ type: Boolean }) clickable = false;
  @property({ type: Boolean }) elevated = false;

  static styles = css`
    :host {
      display: flex;
      flex-direction: column;
      height: 100%;
    }

    .card {
      flex: 1;
      display: flex;
      flex-direction: column;
      background: var(--color-surface);
      border: 1px solid var(--color-border);
      border-radius: var(--radius-lg);
      transition: all var(--transition-fast);
    }

    .card.elevated {
      box-shadow: var(--shadow-md);
    }

    .card.clickable {
      cursor: pointer;
    }

    .card.clickable:hover {
      transform: translateY(-2px);
      box-shadow: var(--shadow-lg);
    }

    .card.clickable:active {
      transform: translateY(0);
      box-shadow: var(--shadow-md);
    }

    /* Padding variants */
    .card.sm {
      padding: var(--spacing-sm);
    }

    .card.md {
      padding: var(--spacing-md);
    }

    .card.lg {
      padding: var(--spacing-lg);
    }
  `;

  private handleClick() {
    if (this.clickable) {
      this.dispatchEvent(
        new CustomEvent('card-click', {
          bubbles: true,
          composed: true,
        })
      );
    }
  }

  render() {
    return html`
      <div
        class="card ${this.padding} ${this.clickable ? 'clickable' : ''} ${this
          .elevated
          ? 'elevated'
          : ''}"
        @click="${this.handleClick}"
      >
        <slot></slot>
      </div>
    `;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'base-card': BaseCard;
  }
}
