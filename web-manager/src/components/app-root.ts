import { LitElement, html, css } from 'lit';
import { customElement, state } from 'lit/decorators.js';
import type { CameraWithStatus } from '../types/camera';
import { authService } from '../services/auth-service';
import { cameraService } from '../services/camera-service';
import { showToast } from '../utils/toast-manager';
import './app-header';
import './app-sidebar';
import './login-view';
import './camera-grid';
import './camera-detail';
import './base/toast-container';
import './base/base-loader';

type ViewType = 'login' | 'cameras' | 'detail';

@customElement('app-root')
export class AppRoot extends LitElement {
  @state() private isAuthenticated = false;
  @state() private currentView: ViewType = 'login';
  @state() private selectedCamera?: CameraWithStatus;
  @state() private sidebarOpen = false;
  @state() private cameras: CameraWithStatus[] = [];
  @state() private loading = false;
  private statusPollInterval?: number;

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

    // Check if user is already authenticated
    if (authService.isAuthenticated()) {
      this.isAuthenticated = true;
      this.currentView = 'cameras';
      // Load cameras from API
      this.loadCameras();
      // Start polling for status updates every 10 seconds
      this.startStatusPolling();
    }

    // Listen for session expiry from API client
    window.addEventListener('auth:session-expired', this.handleSessionExpired);
  }

  disconnectedCallback() {
    super.disconnectedCallback();
    window.removeEventListener('auth:session-expired', this.handleSessionExpired);
    this.stopStatusPolling();
  }

  private startStatusPolling() {
    // Poll every 10 seconds
    this.statusPollInterval = window.setInterval(() => {
      this.loadCameras();
    }, 10000);
  }

  private stopStatusPolling() {
    if (this.statusPollInterval !== undefined) {
      window.clearInterval(this.statusPollInterval);
      this.statusPollInterval = undefined;
    }
  }

  private handleSessionExpired = () => {
    showToast({
      variant: 'warning',
      message: 'Your session has expired. Please log in again.',
      duration: 5000,
    });
    this.handleLogout();
  };

  private async loadCameras() {
    this.loading = true;

    try {
      this.cameras = await cameraService.getCameras();
    } catch (err) {
      const errorMessage =
        err instanceof Error ? err.message : 'Failed to load cameras';
      showToast({
        variant: 'error',
        message: errorMessage,
        duration: 5000,
      });
    } finally {
      this.loading = false;
    }
  }

  private handleLogin(e: CustomEvent) {
    const { token, user } = e.detail;

    // User successfully logged in with JWT
    if (token && user) {
      this.isAuthenticated = true;
      this.currentView = 'cameras';
      // Load cameras after successful login
      this.loadCameras();
      // Start polling for status updates
      this.startStatusPolling();
    }
  }

  private handleLogout() {
    this.isAuthenticated = false;
    this.currentView = 'login';
    this.sidebarOpen = false;
    this.selectedCamera = undefined;
    // Stop status polling
    this.stopStatusPolling();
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

    if (this.loading && this.cameras.length === 0) {
      return html`
        <div
          style="display: flex; justify-content: center; align-items: center; min-height: 50vh;"
        >
          <base-loader size="lg"></base-loader>
        </div>
      `;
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
