export interface LoginRequest {
  username: string;
  password: string;
}

export interface LoginResponse {
  token: string;
  token_type: string;
  expires_in: number;
  user: UserInfo;
}

export interface UserInfo {
  username: string;
  role: 'admin' | 'viewer';
  created_at: string;
  last_login: string | null;
}

export interface ApiError {
  error: string;
  details?: string;
}

export interface JwtPayload {
  sub: string; // username
  role: 'admin' | 'viewer';
  exp: number; // expiration timestamp
  iat: number; // issued at timestamp
  nbf: number; // not before timestamp
}
