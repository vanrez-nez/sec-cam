import { LitElement, html, css } from 'lit';
import { customElement, property } from 'lit/decorators.js';
import './base/base-icon';
import './base/base-button';

@customElement('app-sidebar')
export class AppSidebar extends LitElement {
  @property({ type: Boolean }) open = false;

  static styles = css`
    :host {
      display: block;
    }

    .overlay {
      position: fixed;
      top: 0;
      left: 0;
      right: 0;
      bottom: 0;
      background: rgba(0, 0, 0, 0.5);
      opacity: 0;
      visibility: hidden;
      transition: opacity var(--transition-base), visibility var(--transition-base);
      z-index: 39;
    }

    .overlay.open {
      opacity: 1;
      visibility: visible;
    }

    .sidebar {
      position: fixed;
      top: 0;
      left: 0;
      bottom: 0;
      width: var(--sidebar-width);
      background: var(--color-surface);
      border-right: 1px solid var(--color-border);
      transform: translateX(-100%);
      transition: transform var(--transition-base);
      z-index: var(--z-overlay);
      display: flex;
      flex-direction: column;
    }

    .sidebar.open {
      transform: translateX(0);
    }

    .sidebar-header {
      display: flex;
      align-items: center;
      justify-content: space-between;
      padding: var(--spacing-md);
      border-bottom: 1px solid var(--color-border);
      min-height: var(--header-height);
    }

    .sidebar-title {
      font-size: var(--font-size-lg);
      font-weight: var(--font-weight-bold);
      color: var(--color-text-primary);
    }

    .close-button {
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

    .close-button:hover {
      background: var(--color-background);
    }

    .close-button:active {
      transform: scale(0.95);
    }

    .sidebar-content {
      flex: 1;
      padding: var(--spacing-md);
      overflow-y: auto;
    }

    .nav-item {
      display: flex;
      align-items: center;
      gap: var(--spacing-md);
      width: 100%;
      padding: var(--spacing-md);
      text-align: left;
      color: var(--color-text-primary);
      background: transparent;
      border: none;
      border-radius: var(--radius-md);
      cursor: pointer;
      font-size: var(--font-size-md);
      transition: all var(--transition-fast);
    }

    .nav-item:hover {
      background: var(--color-background);
    }

    .nav-item:active {
      transform: scale(0.98);
    }

    @media (max-width: 768px) {
      .sidebar {
        width: 280px;
      }
    }
  `;

  private handleClose() {
    this.dispatchEvent(
      new CustomEvent('close', {
        bubbles: true,
        composed: true,
      })
    );
  }

  private handleLogout() {
    this.dispatchEvent(
      new CustomEvent('logout', {
        bubbles: true,
        composed: true,
      })
    );
  }

  private handleOverlayClick() {
    this.handleClose();
  }

  render() {
    return html`
      <div class="overlay ${this.open ? 'open' : ''}" @click="${this.handleOverlayClick}"></div>
      <aside class="sidebar ${this.open ? 'open' : ''}">
        <div class="sidebar-header">
          <div class="sidebar-title">Menu</div>
          <button
            class="close-button"
            @click="${this.handleClose}"
            aria-label="Close menu"
          >
            <base-icon name="close" size="md"></base-icon>
          </button>
        </div>
        <div class="sidebar-content">
          <button class="nav-item" @click="${this.handleLogout}">
            <base-icon name="logout" size="md"></base-icon>
            <span>Logout</span>
          </button>
        </div>
      </aside>
    `;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'app-sidebar': AppSidebar;
  }
}
