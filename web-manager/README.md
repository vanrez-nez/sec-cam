# Security Camera Manager - Web UI

A modern, theme-aware web interface for managing security cameras, built with Lit web components and TypeScript.

## Features

- **Login View** - Secure authentication interface
- **Camera Grid** - Responsive grid layout displaying all cameras with previews
- **Camera Detail** - Full-page view with detailed camera information
- **Theme Switcher** - Light/Dark theme toggle with persistence
- **Sidebar Menu** - Sliding navigation menu
- **Fully Responsive** - Mobile, tablet, and desktop layouts
- **Theme-based CSS** - All colors use CSS variables for easy customization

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
│   │   ├── app-root.ts    # Main app shell
│   │   ├── app-header.ts  # Header with theme toggle
│   │   ├── app-sidebar.ts # Sliding sidebar menu
│   │   ├── login-view.ts  # Login page
│   │   ├── camera-grid.ts # Camera grid view
│   │   ├── camera-card.ts # Camera card component
│   │   └── camera-detail.ts # Camera detail view
│   ├── styles/            # Global styles
│   │   ├── reset.css
│   │   ├── variables.css  # CSS custom properties
│   │   ├── global.css
│   │   └── themes/        # Theme files
│   ├── types/             # TypeScript types
│   ├── utils/             # Utilities and helpers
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

### Login

1. Open the application in your browser
2. Enter any username and password (mock authentication for now)
3. Click "Sign In"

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

The application includes 5 mock cameras with different states for testing:

- **Front Door** - Recording (2 min ago)
- **Backyard** - Idle (1 min ago)
- **Garage** - Offline/Disabled
- **Living Room** - Error (Connection timeout)
- **Side Entrance** - Recording (30 sec ago)

## API Integration (Future)

Currently using mock data. To integrate with the real API:

1. Update the API base URL in `vite.config.ts` (already configured as proxy)
2. Replace mock data in `app-root.ts` with actual API calls to `/api/v1/cameras`
3. Add authentication logic in `login-view.ts`

## Customization

### Themes

Edit theme colors in:
- `src/styles/themes/light.css` - Light theme colors
- `src/styles/themes/dark.css` - Dark theme colors

All components automatically use the theme colors via CSS variables.

### Components

All components are modular and can be customized individually. Base components are in `src/components/base/` and can be reused throughout the app.

## Browser Support

- Modern browsers (Chrome, Firefox, Safari, Edge)
- ES2020+ support required
- CSS custom properties support required

## License

Part of the Security Camera Manager project.
