import { LitElement, html, css } from 'lit';
import { customElement, state } from 'lit/decorators.js';
import { ThemeManager } from '../utils/theme-manager';
import type { Theme } from '../types/theme';
import './base/base-icon';

@customElement('theme-selector')
export class ThemeSelector extends LitElement {
  @state() private currentTheme: Theme = 'light';

  static styles = css`
    :host {
      display: inline-block;
    }

    button {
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

    button:hover {
      background: var(--color-surface);
    }

    button:active {
      transform: scale(0.95);
    }

    button:focus-visible {
      outline: 2px solid var(--color-primary);
      outline-offset: 2px;
    }
  `;

  connectedCallback() {
    super.connectedCallback();
    this.currentTheme = ThemeManager.getTheme();
    window.addEventListener('theme-changed', this.handleThemeChange);
  }

  disconnectedCallback() {
    super.disconnectedCallback();
    window.removeEventListener('theme-changed', this.handleThemeChange);
  }

  private handleThemeChange = (e: Event) => {
    const customEvent = e as CustomEvent;
    this.currentTheme = customEvent.detail;
  };

  private toggleTheme() {
    ThemeManager.toggle();
  }

  render() {
    let icon = 'sun';
    let title = 'Theme: Light';

    if (this.currentTheme === 'dark') {
      icon = 'moon';
      title = 'Theme: Dark';
    } else if (this.currentTheme === 'system') {
      icon = 'monitor';
      title = 'Theme: System';
    }

    return html`
      <button @click="${this.toggleTheme}" title="${title}">
        <base-icon name="${icon}" size="md"></base-icon>
      </button>
    `;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'theme-selector': ThemeSelector;
  }
}
