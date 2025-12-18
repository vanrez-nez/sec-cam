import { LitElement, html, css } from 'lit';
import { customElement, state } from 'lit/decorators.js';
import type { CameraWithStatus } from '../types/camera';
import { MOCK_CAMERAS } from '../utils/mock-data';
import './app-header';
import './app-sidebar';
import './login-view';
import './camera-grid';
import './camera-detail';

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

    // Check if user is already authenticated in this session
    const isAuth = sessionStorage.getItem('isAuthenticated');
    if (isAuth === 'true') {
      this.isAuthenticated = true;
      this.currentView = 'cameras';
    }
  }

  private handleLogin(e: CustomEvent) {
    const { username } = e.detail;

    // Simple mock authentication - just check if username is not empty
    if (username) {
      this.isAuthenticated = true;
      this.currentView = 'cameras';
      // Save authentication state to session storage
      sessionStorage.setItem('isAuthenticated', 'true');
    }
  }

  private handleLogout() {
    this.isAuthenticated = false;
    this.currentView = 'login';
    this.sidebarOpen = false;
    this.selectedCamera = undefined;
    // Clear authentication state from session storage
    sessionStorage.removeItem('isAuthenticated');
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
      return html`<login-view @login-submit="${this.handleLogin}"></login-view>`;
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
