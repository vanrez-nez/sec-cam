use axum::{
    extract::{Request, State},
    http::HeaderMap,
    middleware::Next,
    response::Response,
};
use std::sync::Arc;

use super::jwt::JwtSecret;
use crate::error::ApiError;

/// Extension type to store authenticated user in request
#[derive(Clone, Debug)]
pub struct AuthUser {
    pub username: String,
    pub role: String,
}

impl AuthUser {
    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }

    pub fn is_viewer(&self) -> bool {
        self.role == "viewer"
    }
}

/// Extract and validate JWT from Authorization header
fn extract_token_from_header(headers: &HeaderMap) -> Result<String, ApiError> {
    let auth_header = headers
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| ApiError::Unauthorized("Missing Authorization header".into()))?;

    if !auth_header.starts_with("Bearer ") {
        return Err(ApiError::Unauthorized("Invalid Authorization header format".into()));
    }

    Ok(auth_header[7..].to_string())
}

/// Middleware to require authentication
pub async fn require_auth(
    State(jwt_secret): State<Arc<JwtSecret>>,
    mut req: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let token = extract_token_from_header(req.headers())?;

    let claims = jwt_secret
        .validate_token(&token)
        .map_err(|e| ApiError::Unauthorized(format!("Invalid token: {}", e)))?;

    // Insert authenticated user into request extensions
    let auth_user = AuthUser {
        username: claims.sub.clone(),
        role: claims.role.clone(),
    };

    req.extensions_mut().insert(auth_user);

    Ok(next.run(req).await)
}

/// Middleware to require admin role
pub async fn require_admin(
    State(jwt_secret): State<Arc<JwtSecret>>,
    mut req: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let token = extract_token_from_header(req.headers())?;

    let claims = jwt_secret
        .validate_token(&token)
        .map_err(|e| ApiError::Unauthorized(format!("Invalid token: {}", e)))?;

    if !claims.is_admin() {
        return Err(ApiError::Forbidden("Admin access required".into()));
    }

    let auth_user = AuthUser {
        username: claims.sub.clone(),
        role: claims.role.clone(),
    };

    req.extensions_mut().insert(auth_user);

    Ok(next.run(req).await)
}

/// Extractor to get authenticated user from request
use axum::extract::FromRequestParts;
use axum::http::request::Parts;

#[axum::async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<AuthUser>()
            .cloned()
            .ok_or_else(|| ApiError::Unauthorized("Not authenticated".into()))
    }
}
