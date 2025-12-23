import { LitElement, html, css } from 'lit';
import { customElement, state } from 'lit/decorators.js';
import type { CameraWithStatus } from '../types/camera';
import { MOCK_CAMERAS } from '../utils/mock-data';
import { authService } from '../services/auth-service';
import { showToast } from '../utils/toast-manager';
import './app-header';
import './app-sidebar';
import './login-view';
import './camera-grid';
import './camera-detail';
import './base/toast-container';

type ViewType = 'login' | 'cameras' | 'detail';

@customElement('app-root')
export class AppRoot extends LitElement {
  @state() private isAuthenticated = false;
  @state() private currentView: ViewType = 'login';
  @state() private selectedCamera?: CameraWithStatus;
  @state() private sidebarOpen = false;
  @state() private cameras: CameraWithStatus[] = [];

  static styles = css`
    :host {
      display: block;
      min-height: 100vh;
      background: var(--color-background);
    }

    .app {
      display: flex;
      flex-direction: column;
      min-height: 100vh;
    }

    main {
      flex: 1;
    }

    .content {
      min-height: calc(100vh - var(--header-height));
    }
  `;

  connectedCallback() {
    super.connectedCallback();
    // Load mock cameras for testing
    this.cameras = MOCK_CAMERAS;

    // Check if user is already authenticated
    if (authService.isAuthenticated()) {
      this.isAuthenticated = true;
      this.currentView = 'cameras';
    }

    // Listen for session expiry from API client
    window.addEventListener('auth:session-expired', this.handleSessionExpired);
  }

  disconnectedCallback() {
    super.disconnectedCallback();
    window.removeEventListener('auth:session-expired', this.handleSessionExpired);
  }

  private handleSessionExpired = () => {
    showToast({
      variant: 'warning',
      message: 'Your session has expired. Please log in again.',
      duration: 5000,
    });
    this.handleLogout();
  };

  private handleLogin(e: CustomEvent) {
    const { token, user } = e.detail;

    // User successfully logged in with JWT
    if (token && user) {
      this.isAuthenticated = true;
      this.currentView = 'cameras';
    }
  }

  private handleLogout() {
    this.isAuthenticated = false;
    this.currentView = 'login';
    this.sidebarOpen = false;
    this.selectedCamera = undefined;
    // Use auth service to clear authentication
    authService.logout();
  }

  private handleMenuToggle() {
    this.sidebarOpen = !this.sidebarOpen;
  }

  private handleSidebarClose() {
    this.sidebarOpen = false;
  }

  private handleCameraSelect(e: CustomEvent) {
    this.selectedCamera = e.detail;
    this.currentView = 'detail';
  }

  private handleBack() {
    this.currentView = 'cameras';
    this.selectedCamera = undefined;
  }

  private renderView() {
    if (!this.isAuthenticated) {
      return html`<login-view @login-success="${this.handleLogin}"></login-view>`;
    }

    switch (this.currentView) {
      case 'cameras':
        return html`
          <camera-grid
            .cameras="${this.cameras}"
            @camera-select="${this.handleCameraSelect}"
          ></camera-grid>
        `;

      case 'detail':
        return this.selectedCamera
          ? html`
              <camera-detail
                .camera="${this.selectedCamera}"
                @back="${this.handleBack}"
              ></camera-detail>
            `
          : html`<camera-grid .cameras="${this.cameras}"></camera-grid>`;

      default:
        return html`<camera-grid .cameras="${this.cameras}"></camera-grid>`;
    }
  }

  render() {
    return html`
      <div class="app">
        <toast-container></toast-container>

        ${this.isAuthenticated
          ? html`
              <app-header @menu-toggle="${this.handleMenuToggle}"></app-header>
              <app-sidebar
                ?open="${this.sidebarOpen}"
                @close="${this.handleSidebarClose}"
                @logout="${this.handleLogout}"
              ></app-sidebar>
            `
          : ''}

        <main>
          <div class="content">${this.renderView()}</div>
        </main>
      </div>
    `;
  }
}

declare global {
  interface HTMLElementTagNameMap {
    'app-root': AppRoot;
  }
}
