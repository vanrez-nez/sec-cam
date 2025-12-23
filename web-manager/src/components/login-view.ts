import { LitElement, html, css } from 'lit';
import { customElement, state } from 'lit/decorators.js';
import './base/base-input';
import './base/base-button';
import './base/base-alert';
import './base/base-icon';
import { authService } from '../services/auth-service';
import { showToast } from '../utils/toast-manager';

@customElement('login-view')
export class LoginView extends LitElement {
  @state() private username = '';
  @state() private password = '';
  @state() private loading = false;
  @state() private error = '';
  @state() private showPassword = false;
  @state() private failedAttempts = 0;
  @state() private cooldownSeconds = 0;

  private cooldownInterval?: number;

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

    .button-wrapper {
      display: flex;
      justify-content: flex-end;
    }

    .password-field {
      position: relative;
    }

    .password-toggle {
      position: absolute;
      right: var(--spacing-md);
      bottom: 0;
      margin-bottom: var(--spacing-sm);
      background: none;
      border: none;
      padding: var(--spacing-xs);
      cursor: pointer;
      color: var(--color-text-secondary);
      display: flex;
      align-items: center;
      justify-content: center;
      transition: color var(--transition-fast);
    }

    .password-toggle:hover {
      color: var(--color-text-primary);
    }

    .password-toggle:focus-visible {
      outline: 2px solid var(--color-primary);
      outline-offset: 2px;
      border-radius: var(--radius-sm);
    }

    .cooldown-message {
      padding: var(--spacing-md);
      background: rgba(255, 193, 7, 0.1);
      border: 1px solid rgba(255, 193, 7, 0.3);
      border-radius: var(--radius-md);
      color: #664d03;
      font-size: var(--font-size-sm);
      text-align: center;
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

  private handleKeyDown(e: KeyboardEvent) {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      const form = this.shadowRoot?.querySelector('form');
      if (form) {
        this.handleSubmit(e as any);
      }
    }
  }

  disconnectedCallback() {
    super.disconnectedCallback();
    if (this.cooldownInterval) {
      clearInterval(this.cooldownInterval);
    }
  }

  private getFriendlyErrorMessage(error: Error): string {
    const errorMessages: Record<string, string> = {
      'Invalid username or password':
        'The username or password you entered is incorrect. Please try again.',
      'User account is disabled':
        'This account has been disabled. Please contact support.',
      'Too many login attempts':
        'Too many failed login attempts. Please wait a few minutes and try again.',
      'Unable to connect. Please check your internet connection.':
        'Unable to connect to the server. Please check your internet connection.',
      'Request timed out. Please check your connection.':
        'The request took too long. Please check your connection and try again.',
    };

    const message = error.message;
    return errorMessages[message] || 'Something went wrong. Please try again.';
  }

  private startCooldown(seconds: number) {
    this.cooldownSeconds = seconds;

    this.cooldownInterval = window.setInterval(() => {
      this.cooldownSeconds--;

      if (this.cooldownSeconds <= 0) {
        if (this.cooldownInterval) {
          clearInterval(this.cooldownInterval);
        }
        this.failedAttempts = 0;
      }
    }, 1000);
  }

  private async handleSubmit(e: Event) {
    e.preventDefault();

    // Check if in cooldown
    if (this.cooldownSeconds > 0) {
      return;
    }

    // Validate form
    if (!this.username || !this.password) {
      this.error = 'Please enter both username and password';
      return;
    }

    if (this.password.length < 8) {
      this.error = 'Password must be at least 8 characters';
      return;
    }

    this.loading = true;
    this.error = '';

    try {
      const userInfo = await authService.login(this.username, this.password);

      // Reset failed attempts on success
      this.failedAttempts = 0;

      // Show success toast
      showToast({
        variant: 'success',
        message: `Welcome back, ${userInfo.username}!`,
        duration: 3000,
      });

      // Dispatch success event
      this.dispatchEvent(
        new CustomEvent('login-success', {
          detail: {
            token: authService.getToken(),
            user: userInfo,
          },
          bubbles: true,
          composed: true,
        })
      );
    } catch (err) {
      this.failedAttempts++;
      this.error = this.getFriendlyErrorMessage(
        err instanceof Error ? err : new Error('Login failed')
      );

      // Start cooldown after 5 failed attempts
      if (this.failedAttempts >= 5) {
        this.startCooldown(60);
        this.error = 'Too many failed attempts. Please wait 60 seconds before trying again.';
      }
    } finally {
      this.loading = false;
    }
  }

  private togglePasswordVisibility() {
    this.showPassword = !this.showPassword;
  }

  render() {
    return html`
      <div class="container">
        <div class="login-card">
          <div class="title">
            <h1 id="login-title">Security Camera Manager</h1>
            <div class="subtitle">Sign in to continue</div>
          </div>

          <form
            @submit="${this.handleSubmit}"
            aria-labelledby="login-title"
            novalidate
          >
            ${this.error
              ? html`
                  <base-alert
                    variant="error"
                    dismissible
                    role="alert"
                    aria-live="polite"
                    @dismiss="${() => (this.error = '')}"
                  >
                    ${this.error}
                  </base-alert>
                `
              : ''}
            ${this.cooldownSeconds > 0
              ? html`
                  <div
                    class="cooldown-message"
                    role="status"
                    aria-live="polite"
                  >
                    Too many attempts. Please wait ${this.cooldownSeconds}s
                    before trying again.
                  </div>
                `
              : ''}

            <base-input
              label="Username"
              type="text"
              placeholder="Enter your username"
              .value="${this.username}"
              required
              autocomplete="username"
              ?disabled="${this.loading || this.cooldownSeconds > 0}"
              @input-change="${this.handleUsernameChange}"
              @keydown="${this.handleKeyDown}"
            ></base-input>

            <div class="password-field">
              <base-input
                label="Password"
                type="${this.showPassword ? 'text' : 'password'}"
                placeholder="Enter your password"
                .value="${this.password}"
                required
                autocomplete="current-password"
                ?disabled="${this.loading || this.cooldownSeconds > 0}"
                @input-change="${this.handlePasswordChange}"
                @keydown="${this.handleKeyDown}"
              ></base-input>
              <button
                type="button"
                class="password-toggle"
                @click="${this.togglePasswordVisibility}"
                aria-label="${this.showPassword ? 'Hide password' : 'Show password'}"
                aria-pressed="${this.showPassword}"
                ?disabled="${this.loading || this.cooldownSeconds > 0}"
              >
                <base-icon
                  name="${this.showPassword ? 'eye-slash' : 'eye'}"
                  size="sm"
                  aria-hidden="true"
                ></base-icon>
              </button>
            </div>

            <div class="button-wrapper">
              <base-button
                variant="primary"
                size="lg"
                type="submit"
                ?loading="${this.loading}"
                ?disabled="${this.cooldownSeconds > 0}"
                aria-label="Sign in to your account"
              >
                ${this.loading ? 'Signing in...' : 'Sign In'}
              </base-button>
            </div>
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
