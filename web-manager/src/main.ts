import { ThemeManager } from './utils/theme-manager';
import './components/app-root';

// Import global styles
import './styles/reset.css';
import './styles/variables.css';
import './styles/themes/light.css';
import './styles/themes/dark.css';
import './styles/global.css';

// Initialize theme
ThemeManager.init();

// App is ready - the app-root element is already in index.html
console.log('Security Camera Manager - UI Loaded');
