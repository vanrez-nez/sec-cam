# Security Camera Manager - Web UI

A modern, theme-aware web interface for managing security cameras, built with Lit web components and TypeScript.

## Features

- **Secure Authentication** - JWT-based login with RBAC support
  - Password visibility toggle
  - Client-side rate limiting (5 attempts / 60s cooldown)
  - Friendly error messages
  - Auto-dismiss success toasts
- **Camera Grid** - Responsive grid layout displaying all cameras with previews
- **Camera Detail** - Full-page view with detailed camera information
- **Theme Switcher** - Light/Dark theme toggle with persistence
- **Sidebar Menu** - Sliding navigation menu
- **Fully Responsive** - Mobile, tablet, and desktop layouts
- **Theme-based CSS** - All colors use CSS variables for easy customization
- **Toast Notifications** - Non-intrusive notifications for success/warning/error
- **Session Management** - Automatic token validation and expiry handling

## Tech Stack

- **Lit** - Lightweight web components library
- **TypeScript** - Type-safe development
- **Vite** - Fast build tool and dev server
- **CSS Variables** - Theme-based styling system

## Project Structure

```
web-manager/
├── public/
│   └── assets/
│       └── icons/          # SVG icon assets
├── src/
│   ├── components/         # Web components
│   │   ├── base/          # Reusable base components
│   │   │   ├── base-alert.ts      # Alert component
│   │   │   ├── base-button.ts     # Button component
│   │   │   ├── base-card.ts       # Card component
│   │   │   ├── base-icon.ts       # Icon component
│   │   │   ├── base-input.ts      # Input component
│   │   │   ├── base-loader.ts     # Loader component
│   │   │   ├── base-toast.ts      # Toast notification
│   │   │   └── toast-container.ts # Toast manager
│   │   ├── app-root.ts    # Main app shell
│   │   ├── app-header.ts  # Header with theme toggle
│   │   ├── app-sidebar.ts # Sliding sidebar menu
│   │   ├── login-view.ts  # Login page with auth
│   │   ├── camera-grid.ts # Camera grid view
│   │   ├── camera-card.ts # Camera card component
│   │   └── camera-detail.ts # Camera detail view
│   ├── services/          # Service layer
│   │   └── auth-service.ts # Authentication service
│   ├── styles/            # Global styles
│   │   ├── reset.css
│   │   ├── variables.css  # CSS custom properties
│   │   ├── global.css
│   │   └── themes/        # Theme files
│   ├── types/             # TypeScript types
│   │   ├── auth.ts        # Auth type definitions
│   │   └── camera.ts      # Camera type definitions
│   ├── utils/             # Utilities and helpers
│   │   ├── api-client.ts  # API client with retry
│   │   ├── mock-data.ts   # Mock data for testing
│   │   └── toast-manager.ts # Toast notifications
│   └── main.ts            # Entry point
├── index.html
├── package.json
├── tsconfig.json
└── vite.config.ts
```

## Getting Started

### Installation

```bash
cd web-manager
npm install
```

### Development

Start the development server:

```bash
npm run dev
```

The application will be available at `http://localhost:3000`

### Build

Build for production:

```bash
npm run build
```

The built files will be in the `dist/` directory.

### Preview Production Build

Preview the production build locally:

```bash
npm run preview
```

## Usage

### Authentication

**First Time Setup:**
1. Create an admin user via CLI (see API documentation)
```bash
JWT_SECRET=<your-secret> cargo run --bin sec-cam-api create-user
```

**Login:**
1. Open the application in your browser
2. Enter your username and password
3. (Optional) Click the eye icon to show/hide password
4. Click "Sign In"
5. On success, you'll see a welcome toast and be redirected to the camera grid

**Security Features:**
- Passwords are hashed with Argon2id
- JWT tokens stored in sessionStorage (cleared on tab close)
- Automatic token validation before API requests
- Rate limiting: 5 failed attempts trigger 60-second cooldown
- Session expiry warning toasts
- All API requests include Authorization header

### Camera Management

- View all cameras in a responsive grid layout
- Click on any camera card to view detailed information
- Use the back button to return to the camera grid

### Theme Switching

- Click the sun/moon icon in the header to toggle between light and dark themes
- Your theme preference is saved to localStorage

### Navigation

- Click the hamburger menu icon to open the sidebar
- Click "Logout" to return to the login screen

## Mock Data

The application includes 5 mock cameras for UI testing (authentication uses real API):

- **Front Door** - Recording (2 min ago)
- **Backyard** - Idle (1 min ago)
- **Garage** - Offline/Disabled
- **Living Room** - Error (Connection timeout)
- **Side Entrance** - Recording (30 sec ago)

Camera data will be fetched from the API in future updates.

## API Integration

**Authentication:** ✅ Fully integrated
- Real JWT login via `/api/v1/auth/login`
- Token validation and automatic refresh
- Session management with expiry handling
- Secure token storage in sessionStorage

**Cameras:** 🚧 Partially integrated
- Mock data used for UI testing
- API calls ready in `api-client.ts`
- Update `app-root.ts` to fetch from `/api/v1/cameras`

**Configuration:**
- API base URL configured in `vite.config.ts` proxy
- Default: `http://localhost:8080/api/v1`
- Update proxy for production deployment

## Customization

### Themes

Edit theme colors in:
- `src/styles/themes/light.css` - Light theme colors
- `src/styles/themes/dark.css` - Dark theme colors

All components automatically use the theme colors via CSS variables.

### Base Components

Reusable components in `src/components/base/`:

| Component | Purpose | Props |
|-----------|---------|-------|
| `base-alert` | Inline alerts | `variant`, `dismissible` |
| `base-button` | Buttons | `variant`, `size`, `loading`, `disabled` |
| `base-card` | Card containers | - |
| `base-icon` | SVG icons | `name`, `size` |
| `base-input` | Form inputs | `type`, `label`, `error`, `disabled` |
| `base-loader` | Loading spinners | `size` |
| `base-toast` | Toast notifications | `variant`, `duration`, `autoDismiss` |
| `toast-container` | Toast manager | - |

**Example Usage:**
```typescript
import './base/base-alert';

// In template
html`
  <base-alert variant="error" dismissible>
    Error message here
  </base-alert>
`
```

### Authentication Service

The `AuthService` provides centralized authentication:

```typescript
import { authService } from '../services/auth-service';

// Login
const user = await authService.login(username, password);

// Check authentication
if (authService.isAuthenticated()) {
  // User is logged in
}

// Get token for API calls
const token = authService.getToken();

// Logout
authService.logout();

// Check roles
if (authService.isAdmin()) {
  // Admin-only functionality
}
```

### API Client

The `ApiClient` handles all API requests with automatic retry and token injection:

```typescript
import { apiClient } from '../utils/api-client';

// GET request
const cameras = await apiClient.get<Camera[]>('/cameras');

// POST request
const export = await apiClient.post('/exports', {
  camera_id: 'cam-01',
  start_time: '2025-12-19T10:00:00Z',
  duration_secs: 3600
});

// With custom timeout
const data = await apiClient.get('/endpoint', 20000); // 20s timeout
```

**Features:**
- Automatic Authorization header injection
- Request timeout (default 10s)
- Retry logic with exponential backoff (max 3 retries)
- Network error detection
- Graceful 401 handling with session-expired events

## Browser Support

- Modern browsers (Chrome, Firefox, Safari, Edge)
- ES2020+ support required
- CSS custom properties support required

## Security Best Practices

### Frontend
- ✅ Passwords never logged or stored
- ✅ Tokens stored in sessionStorage (cleared on tab close)
- ✅ Client-side rate limiting prevents brute force
- ✅ Token expiration validated before use
- ✅ Network errors retry automatically
- ✅ Session expiry shows user-friendly notification
- ⚠️ Use HTTPS in production
- ⚠️ Implement CSP headers on server

### Backend Integration
- ✅ JWT tokens with HS256 signing
- ✅ Argon2id password hashing
- ✅ Per-user configurable token expiration
- ✅ RBAC with admin/viewer roles
- ✅ Tokens include expiration, issued-at, not-before claims

## Troubleshooting

### "Session expired" toast appears immediately
**Cause:** Token in sessionStorage is expired
**Solution:** Clear sessionStorage and log in again
```javascript
sessionStorage.clear()
```

### Login fails with "Unable to connect"
**Cause:** API server not running or wrong URL
**Solution:** Check API server is running at `http://localhost:8080`
```bash
curl http://localhost:8080/health
```

### Password toggle not working
**Cause:** Eye icons not loaded
**Solution:** Check `/assets/icons/eye.svg` and `/assets/icons/eye-slash.svg` exist

### Toast notifications not appearing
**Cause:** toast-container not in DOM
**Solution:** Ensure `app-root.ts` includes `<toast-container></toast-container>`

## Development

### Adding a New Base Component

1. Create component file in `src/components/base/`:
```typescript
import { LitElement, html, css } from 'lit';
import { customElement, property } from 'lit/decorators.js';

@customElement('base-example')
export class BaseExample extends LitElement {
  @property() variant: 'primary' | 'secondary' = 'primary';

  static styles = css`
    :host {
      display: block;
    }
  `;

  render() {
    return html`<slot></slot>`;
  }
}
```

2. Use in other components:
```typescript
import './base/base-example';

html`<base-example variant="primary">Content</base-example>`
```

### Adding API Endpoints

1. Define response types in `src/types/`:
```typescript
export interface MyResponse {
  id: string;
  name: string;
}
```

2. Use API client:
```typescript
const data = await apiClient.get<MyResponse>('/my-endpoint');
```

## License

Part of the Security Camera Manager project.
