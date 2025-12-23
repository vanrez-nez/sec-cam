import '../components/base/base-toast';
import '../components/base/toast-container';

export interface ToastOptions {
  variant?: 'info' | 'success' | 'warning' | 'error';
  message: string;
  duration?: number;
  autoDismiss?: boolean;
}

class ToastManager {
  private container: HTMLElement | null = null;

  private getOrCreateContainer(): HTMLElement {
    if (!this.container) {
      // Check if container already exists
      this.container = document.querySelector('toast-container');

      // Create container if it doesn't exist
      if (!this.container) {
        this.container = document.createElement('toast-container');
        document.body.appendChild(this.container);
      }
    }

    return this.container;
  }

  show(options: ToastOptions): HTMLElement {
    const {
      variant = 'info',
      message,
      duration = 5000,
      autoDismiss = true,
    } = options;

    const container = this.getOrCreateContainer();

    // Create toast element
    const toast = document.createElement('base-toast');
    toast.setAttribute('variant', variant);
    toast.textContent = message;

    if (duration) {
      toast.setAttribute('duration', duration.toString());
    }

    if (!autoDismiss) {
      toast.setAttribute('autoDismiss', 'false');
    }

    // Add dismiss listener to clean up
    toast.addEventListener('dismiss', () => {
      toast.remove();
    });

    // Append to container
    container.appendChild(toast);

    return toast;
  }

  dismiss(toast: HTMLElement) {
    toast.dispatchEvent(new CustomEvent('dismiss'));
  }

  dismissAll() {
    const container = this.getOrCreateContainer();
    const toasts = container.querySelectorAll('base-toast');
    toasts.forEach((toast) => {
      this.dismiss(toast as HTMLElement);
    });
  }
}

// Export singleton instance
export const toastManager = new ToastManager();

// Export convenience function
export function showToast(options: ToastOptions): HTMLElement {
  return toastManager.show(options);
}
