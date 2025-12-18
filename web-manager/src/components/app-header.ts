import { LitElement, html, css } from 'lit';
import { customElement, property } from 'lit/decorators.js';
import './base/base-icon';
import './theme-selector';

@customElement('app-header')
export class AppHeader extends LitElement {
  @property() title = 'Security Camera Manager';

  static styles = css`
    :host {
      display: block;
    }

    header {
      height: var(--header-height);
      background: var(--color-surface);
      border-bottom: 1px solid var(--color-border);
      display: flex;
      align-items: center;
      padding: 0 var(--spacing-md);
      gap: var(--spacing-md);
    }

    .menu-button {
      display: inline-flex;
      align-items: center;
      justify-content: center;
      width: 40px;
      height: 40px;
      padding: 0;
      background: transparent;
      border: none;
      border-radius: var(--radius-md);
      cursor: pointer;
      color: var(--color-text-primary);
      transition: all var(--transition-fast);
    }

    .menu-button:hover {
      background: var(--color-background);
    }

    .menu-button:active {
      transform: scale(0.95);
    }

    .menu-button:focus-visible {
      outline: 2px solid var(--color-primary);
      outline-offset: 2px;
    }

    .title {
      flex: 1;
      font-size: var(--font-size-lg);
      font-weight: var(--font-weight-bold);
      color: var(--color-text-primary);
    }

    @media (max-width: 768px) {
      .title {
        font-size: var(--font-size-md);
      }
    }
  `;

  private handleMenuClick() {
    this.dispatchEvent(
      new CustomEvent('menu-toggle', {
        bubbles: true,
        composed: true,
      })
    );
  }

  render() {
    return html`
      <header>
        <button
          class="menu-button"
          @click="${this.handleMenuClick}"
          aria-label="Menu"
        >
          <base-icon name="menu" size="md"></base-icon>
        </button>
        <div class="title">${this.title}</div>
        <theme-selector></theme-selector>
      </header>
    `;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'app-header': AppHeader;
  }
}
