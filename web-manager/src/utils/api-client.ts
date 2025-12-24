export class ApiClient {
  private baseUrl = '/api/v1';
  private defaultTimeout = 10000; // 10 seconds
  private maxRetries = 3;
  private baseRetryDelay = 1000; // 1 second

  private getAuthHeaders(): HeadersInit {
    const token = sessionStorage.getItem('auth_token');
    if (!token) {
      throw new Error('Not authenticated');
    }

    return {
      'Content-Type': 'application/json',
      'Authorization': `Bearer ${token}`,
    };
  }

  private async fetchWithTimeout(
    url: string,
    options: RequestInit,
    timeoutMs: number = this.defaultTimeout
  ): Promise<Response> {
    const controller = new AbortController();
    const timeoutId = setTimeout(() => controller.abort(), timeoutMs);

    try {
      const response = await fetch(url, {
        ...options,
        signal: controller.signal,
      });
      clearTimeout(timeoutId);
      return response;
    } catch (error) {
      clearTimeout(timeoutId);

      // Check if it's a timeout error
      if (error instanceof Error && error.name === 'AbortError') {
        throw new Error('Request timed out. Please check your connection.');
      }

      // Check if it's a network error
      if (error instanceof TypeError) {
        throw new Error('Unable to connect. Please check your internet connection.');
      }

      throw error;
    }
  }

  private isRetryableError(error: Error): boolean {
    return (
      error.message.includes('network') ||
      error.message.includes('timeout') ||
      error.message.includes('Unable to connect')
    );
  }

  private async retryRequest<T>(
    requestFn: () => Promise<T>,
    maxRetries: number = this.maxRetries
  ): Promise<T> {
    let lastError: Error | undefined;

    for (let attempt = 0; attempt <= maxRetries; attempt++) {
      try {
        return await requestFn();
      } catch (error) {
        lastError = error as Error;

        // Only retry on network/timeout errors, not on HTTP errors
        if (attempt < maxRetries && this.isRetryableError(lastError)) {
          // Exponential backoff
          const delay = this.baseRetryDelay * Math.pow(2, attempt);
          await new Promise((resolve) => setTimeout(resolve, delay));
        } else {
          throw error;
        }
      }
    }

    throw lastError!;
  }

  private handleUnauthorized() {
    // Clear auth state
    sessionStorage.removeItem('auth_token');
    sessionStorage.removeItem('user_info');

    // Dispatch event for app to handle
    window.dispatchEvent(
      new CustomEvent('auth:session-expired', {
        bubbles: true,
        composed: true,
      })
    );

    throw new Error('Your session has expired. Please log in again.');
  }

  private async handleResponse<T>(response: Response): Promise<T> {
    if (response.status === 401) {
      this.handleUnauthorized();
      // handleUnauthorized throws, so this is unreachable
      throw new Error('Unauthorized');
    }

    if (response.status === 403) {
      throw new Error('Access forbidden: insufficient permissions');
    }

    if (!response.ok) {
      let errorMessage = 'Request failed';
      try {
        const error = await response.json();
        errorMessage = error.error || errorMessage;
      } catch {
        // If response is not JSON, use status text
        errorMessage = response.statusText || errorMessage;
      }
      throw new Error(errorMessage);
    }

    // Handle empty responses
    if (response.status === 204 || response.headers.get('content-length') === '0') {
      return null as T;
    }

    return response.json();
  }

  async get<T>(endpoint: string, timeoutMs?: number): Promise<T> {
    return this.retryRequest(async () => {
      const response = await this.fetchWithTimeout(
        `${this.baseUrl}${endpoint}`,
        {
          headers: this.getAuthHeaders(),
        },
        timeoutMs
      );

      return this.handleResponse<T>(response);
    });
  }

  async post<T>(endpoint: string, data: any, timeoutMs?: number): Promise<T> {
    return this.retryRequest(async () => {
      const response = await this.fetchWithTimeout(
        `${this.baseUrl}${endpoint}`,
        {
          method: 'POST',
          headers: this.getAuthHeaders(),
          body: JSON.stringify(data),
        },
        timeoutMs
      );

      return this.handleResponse<T>(response);
    });
  }

  async put<T>(endpoint: string, data: any, timeoutMs?: number): Promise<T> {
    return this.retryRequest(async () => {
      const response = await this.fetchWithTimeout(
        `${this.baseUrl}${endpoint}`,
        {
          method: 'PUT',
          headers: this.getAuthHeaders(),
          body: JSON.stringify(data),
        },
        timeoutMs
      );

      return this.handleResponse<T>(response);
    });
  }

  async delete<T>(endpoint: string, timeoutMs?: number): Promise<T> {
    return this.retryRequest(async () => {
      const response = await this.fetchWithTimeout(
        `${this.baseUrl}${endpoint}`,
        {
          method: 'DELETE',
          headers: this.getAuthHeaders(),
        },
        timeoutMs
      );

      return this.handleResponse<T>(response);
    });
  }

  async getBlob(endpoint: string, timeoutMs?: number): Promise<Blob> {
    return this.retryRequest(async () => {
      const token = sessionStorage.getItem('auth_token');
      if (!token) {
        throw new Error('Not authenticated');
      }

      const response = await this.fetchWithTimeout(
        `${this.baseUrl}${endpoint}`,
        {
          headers: {
            'Authorization': `Bearer ${token}`,
          },
        },
        timeoutMs
      );

      if (response.status === 401) {
        this.handleUnauthorized();
        throw new Error('Unauthorized');
      }

      if (!response.ok) {
        throw new Error('Failed to fetch image');
      }

      return response.blob();
    });
  }
}

export const apiClient = new ApiClient();
