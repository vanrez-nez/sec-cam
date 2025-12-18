export type Theme = 'light' | 'dark' | 'system';

export interface ThemeChangedEvent extends CustomEvent {
  detail: Theme;
}
