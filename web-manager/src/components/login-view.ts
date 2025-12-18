import { LitElement, html, css } from 'lit';
import { customElement, state } from 'lit/decorators.js';
import './base/base-input';
import './base/base-button';

@customElement('login-view')
export class LoginView extends LitElement {
  @state() private username = '';
  @state() private password = '';
  @state() private loading = false;
  @state() private error = '';

  static styles = css`
    :host {
      display: block;
      width: 100%;
      height: 100%;
    }

    .container {
      display: flex;
      align-items: center;
      justify-content: center;
      min-height: 100vh;
      padding: var(--spacing-md);
      background: var(--color-background);
    }

    .login-card {
      width: 100%;
      max-width: 400px;
      padding: var(--spacing-2xl);
      background: var(--color-surface);
      border: 1px solid var(--color-border);
      border-radius: var(--radius-lg);
      box-shadow: var(--shadow-lg);
    }

    .title {
      text-align: center;
      margin-bottom: var(--spacing-xl);
    }

    h1 {
      font-size: var(--font-size-2xl);
      font-weight: var(--font-weight-bold);
      color: var(--color-text-primary);
      margin-bottom: var(--spacing-xs);
    }

    .subtitle {
      font-size: var(--font-size-md);
      color: var(--color-text-secondary);
    }

    form {
      display: flex;
      flex-direction: column;
      gap: var(--spacing-lg);
    }

    .error-message {
      padding: var(--spacing-md);
      background: rgba(220, 53, 69, 0.1);
      border: 1px solid var(--color-error);
      border-radius: var(--radius-md);
      color: var(--color-error);
      font-size: var(--font-size-sm);
    }

    @media (max-width: 480px) {
      .login-card {
        padding: var(--spacing-lg);
      }

      h1 {
        font-size: var(--font-size-xl);
      }
    }
  `;

  private handleUsernameChange(e: CustomEvent) {
    this.username = e.detail.value;
    this.error = '';
  }

  private handlePasswordChange(e: CustomEvent) {
    this.password = e.detail.value;
    this.error = '';
  }

  private async handleSubmit(e: Event) {
    e.preventDefault();

    if (!this.username || !this.password) {
      this.error = 'Please enter both username and password';
      return;
    }

    this.loading = true;
    this.error = '';

    // Simulate login (replace with actual API call later)
    setTimeout(() => {
      this.loading = false;
      this.dispatchEvent(
        new CustomEvent('login-submit', {
          detail: {
            username: this.username,
            password: this.password,
          },
          bubbles: true,
          composed: true,
        })
      );
    }, 500);
  }

  render() {
    return html`
      <div class="container">
        <div class="login-card">
          <div class="title">
            <h1>Security Camera Manager</h1>
            <div class="subtitle">Sign in to continue</div>
          </div>

          <form @submit="${this.handleSubmit}">
            ${this.error
              ? html`<div class="error-message">${this.error}</div>`
              : ''}

            <base-input
              label="Username"
              type="text"
              placeholder="Enter your username"
              .value="${this.username}"
              required
              @input-change="${this.handleUsernameChange}"
            ></base-input>

            <base-input
              label="Password"
              type="password"
              placeholder="Enter your password"
              .value="${this.password}"
              required
              @input-change="${this.handlePasswordChange}"
            ></base-input>

            <base-button
              variant="primary"
              size="lg"
              type="submit"
              ?loading="${this.loading}"
              style="width: 100%"
            >
              ${this.loading ? 'Signing in...' : 'Sign In'}
            </base-button>
          </form>
        </div>
      </div>
    `;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'login-view': LoginView;
  }
}
