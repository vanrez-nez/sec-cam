import type { LoginRequest, LoginResponse, UserInfo, JwtPayload } from '../types/auth';

export class AuthService {
  private readonly TOKEN_KEY = 'auth_token';
  private readonly USER_INFO_KEY = 'user_info';

  /**
   * Authenticate user and store credentials
   */
  async login(username: string, password: string): Promise<UserInfo> {
    const payload: LoginRequest = { username, password };

    const response = await fetch('/api/v1/auth/login', {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
      },
      body: JSON.stringify(payload),
    });

    if (!response.ok) {
      const errorData = await response.json();
      throw new Error(errorData.error || 'Login failed');
    }

    const data: LoginResponse = await response.json();

    // Store token and user info
    sessionStorage.setItem(this.TOKEN_KEY, data.token);
    sessionStorage.setItem(this.USER_INFO_KEY, JSON.stringify(data.user));

    return data.user;
  }

  /**
   * Logout user and clear all stored credentials
   */
  logout(): void {
    sessionStorage.removeItem(this.TOKEN_KEY);
    sessionStorage.removeItem(this.USER_INFO_KEY);
  }

  /**
   * Check if user is currently authenticated
   */
  isAuthenticated(): boolean {
    const token = this.getToken();
    if (!token) {
      return false;
    }

    // Check if token is expired
    return !this.isTokenExpired(token);
  }

  /**
   * Get the current auth token
   */
  getToken(): string | null {
    return sessionStorage.getItem(this.TOKEN_KEY);
  }

  /**
   * Get the current user info
   */
  getUserInfo(): UserInfo | null {
    const userInfoStr = sessionStorage.getItem(this.USER_INFO_KEY);
    if (!userInfoStr) {
      return null;
    }

    try {
      return JSON.parse(userInfoStr) as UserInfo;
    } catch {
      return null;
    }
  }

  /**
   * Validate token and return whether it's still valid
   */
  validateToken(): boolean {
    const token = this.getToken();
    if (!token) {
      return false;
    }

    return !this.isTokenExpired(token);
  }

  /**
   * Check if a JWT token is expired
   */
  private isTokenExpired(token: string): boolean {
    try {
      const payload = this.decodeJwt(token);

      // Check expiration (exp is in seconds, Date.now() is in milliseconds)
      return payload.exp * 1000 < Date.now();
    } catch {
      // If we can't decode the token, consider it expired
      return true;
    }
  }

  /**
   * Decode a JWT token to get its payload
   */
  private decodeJwt(token: string): JwtPayload {
    try {
      // JWT format: header.payload.signature
      const parts = token.split('.');
      if (parts.length !== 3) {
        throw new Error('Invalid JWT format');
      }

      // Decode the payload (second part)
      const payload = parts[1];
      const decoded = atob(payload);
      return JSON.parse(decoded) as JwtPayload;
    } catch (error) {
      throw new Error('Failed to decode JWT token');
    }
  }

  /**
   * Get time until token expires (in milliseconds)
   */
  getTokenExpiresIn(): number | null {
    const token = this.getToken();
    if (!token) {
      return null;
    }

    try {
      const payload = this.decodeJwt(token);
      const expiresAt = payload.exp * 1000;
      const now = Date.now();
      return Math.max(0, expiresAt - now);
    } catch {
      return null;
    }
  }

  /**
   * Check if current user has admin role
   */
  isAdmin(): boolean {
    const userInfo = this.getUserInfo();
    return userInfo?.role === 'admin';
  }

  /**
   * Check if current user has viewer role
   */
  isViewer(): boolean {
    const userInfo = this.getUserInfo();
    return userInfo?.role === 'viewer';
  }
}

// Export singleton instance
export const authService = new AuthService();
