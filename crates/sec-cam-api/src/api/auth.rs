use axum::{
    extract::State,
    routing::post,
    Json, Router,
};
use sqlx::SqlitePool;
use std::sync::Arc;

use crate::auth::{
    verify_password, Claims, JwtSecret, LoginRequest, LoginResponse, UserInfo,
};
use crate::db::models::User;
use crate::error::{ApiError, ApiResult};

/// Shared state for auth router
#[derive(Clone)]
pub struct AuthState {
    pub pool: SqlitePool,
    pub jwt_secret: Arc<JwtSecret>,
}

/// Create auth router
pub fn router() -> Router<AuthState> {
    Router::new().route("/login", post(login_handler))
}

/// Login endpoint - validates credentials and returns JWT
async fn login_handler(
    State(state): State<AuthState>,
    Json(request): Json<LoginRequest>,
) -> ApiResult<Json<LoginResponse>> {
    // Find user by username
    let user = User::find_by_username(&state.pool, &request.username)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
        .ok_or_else(|| ApiError::Unauthorized("Invalid username or password".into()))?;

    // Verify password
    let is_valid = verify_password(&request.password, &user.password_hash)
        .map_err(|e| ApiError::Internal(format!("Password verification failed: {}", e)))?;

    if !is_valid {
        return Err(ApiError::Unauthorized("Invalid username or password".into()));
    }

    // Update last login timestamp
    User::update_last_login(&state.pool, &user.username)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    // Generate JWT token
    let claims = Claims::new(
        user.username.clone(),
        user.role.clone(),
        user.token_expiration_hours,
    );

    let token = state
        .jwt_secret
        .generate_token(&claims)
        .map_err(|e| ApiError::Internal(format!("Token generation failed: {}", e)))?;

    let expires_in = user.token_expiration_hours * 3600; // Convert hours to seconds

    let user_info = UserInfo {
        username: user.username,
        role: user.role,
        created_at: user.created_at,
        last_login: user.last_login,
    };

    Ok(Json(LoginResponse::new(token, expires_in, user_info)))
}
