use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation, Algorithm};
use serde::{Deserialize, Serialize};

/// JWT Claims structure
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,           // Subject (username)
    pub role: String,          // User role (admin/viewer)
    pub exp: i64,              // Expiration timestamp
    pub iat: i64,              // Issued at timestamp
    pub nbf: i64,              // Not before timestamp
}

impl Claims {
    pub fn new(username: String, role: String, expiration_hours: i64) -> Self {
        let now = Utc::now();
        let exp = now + Duration::hours(expiration_hours);

        Self {
            sub: username,
            role,
            iat: now.timestamp(),
            nbf: now.timestamp(),
            exp: exp.timestamp(),
        }
    }

    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }

    pub fn is_viewer(&self) -> bool {
        self.role == "viewer"
    }
}

/// JWT Secret management
pub struct JwtSecret {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
}

impl JwtSecret {
    pub fn from_secret(secret: &[u8]) -> Self {
        Self {
            encoding_key: EncodingKey::from_secret(secret),
            decoding_key: DecodingKey::from_secret(secret),
        }
    }

    pub fn generate_token(&self, claims: &Claims) -> Result<String, jsonwebtoken::errors::Error> {
        encode(&Header::default(), claims, &self.encoding_key)
    }

    pub fn validate_token(&self, token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = true;
        validation.validate_nbf = true;

        let token_data = decode::<Claims>(token, &self.decoding_key, &validation)?;
        Ok(token_data.claims)
    }
}

/// Generate a random JWT secret (for initial setup)
pub fn generate_secret() -> Vec<u8> {
    use rand::RngCore;
    let mut secret = vec![0u8; 64]; // 512-bit secret
    rand::thread_rng().fill_bytes(&mut secret);
    secret
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_jwt_generation_and_validation() {
        let secret = b"test-secret-at-least-32-bytes-long-for-security";
        let jwt_secret = JwtSecret::from_secret(secret);

        let claims = Claims::new("testuser".into(), "admin".into(), 24);
        let token = jwt_secret.generate_token(&claims).unwrap();

        let validated_claims = jwt_secret.validate_token(&token).unwrap();
        assert_eq!(validated_claims.sub, "testuser");
        assert_eq!(validated_claims.role, "admin");
        assert!(validated_claims.is_admin());
    }

    #[test]
    fn test_expired_token_rejection() {
        let secret = b"test-secret-at-least-32-bytes-long-for-security";
        let jwt_secret = JwtSecret::from_secret(secret);

        let mut claims = Claims::new("testuser".into(), "viewer".into(), 24);
        claims.exp = (Utc::now() - chrono::Duration::hours(1)).timestamp();

        let token = jwt_secret.generate_token(&claims).unwrap();
        let result = jwt_secret.validate_token(&token);

        assert!(result.is_err());
    }

    #[test]
    fn test_role_helpers() {
        let admin_claims = Claims::new("admin_user".into(), "admin".into(), 24);
        assert!(admin_claims.is_admin());
        assert!(!admin_claims.is_viewer());

        let viewer_claims = Claims::new("viewer_user".into(), "viewer".into(), 24);
        assert!(!viewer_claims.is_admin());
        assert!(viewer_claims.is_viewer());
    }
}
