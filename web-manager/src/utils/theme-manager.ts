import type { Theme } from '../types/theme';
import { StorageHelper } from './storage';

export class ThemeManager {
  private static readonly STORAGE_KEY = 'sec-cam-theme';
  private static readonly THEME_CHANGED_EVENT = 'theme-changed';
  private static mediaQuery: MediaQueryList | null = null;

  static init(): void {
    const savedTheme = StorageHelper.get<Theme>(this.STORAGE_KEY, 'system');
    this.setTheme(savedTheme);

    // Listen for system theme changes
    if (window.matchMedia) {
      this.mediaQuery = window.matchMedia('(prefers-color-scheme: dark)');
      this.mediaQuery.addEventListener('change', () => {
        const currentTheme = StorageHelper.get<Theme>(this.STORAGE_KEY, 'system');
        if (currentTheme === 'system') {
          this.applySystemTheme();
        }
      });
    }
  }

  private static getSystemTheme(): 'light' | 'dark' {
    if (window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches) {
      return 'dark';
    }
    return 'light';
  }

  private static applySystemTheme(): void {
    const systemTheme = this.getSystemTheme();
    document.documentElement.setAttribute('data-theme', systemTheme);
  }

  static setTheme(theme: Theme): void {
    StorageHelper.set(this.STORAGE_KEY, theme);

    if (theme === 'system') {
      this.applySystemTheme();
    } else {
      document.documentElement.setAttribute('data-theme', theme);
    }

    window.dispatchEvent(
      new CustomEvent(this.THEME_CHANGED_EVENT, { detail: theme })
    );
  }

  static getTheme(): Theme {
    return StorageHelper.get<Theme>(this.STORAGE_KEY, 'system');
  }

  static getActiveTheme(): 'light' | 'dark' {
    const theme = document.documentElement.getAttribute('data-theme');
    return (theme === 'dark' ? 'dark' : 'light') as 'light' | 'dark';
  }

  static toggle(): void {
    const current = this.getTheme();
    if (current === 'system') {
      this.setTheme('light');
    } else if (current === 'light') {
      this.setTheme('dark');
    } else {
      this.setTheme('system');
    }
  }
}
