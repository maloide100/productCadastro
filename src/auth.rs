use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, DecodingKey, EncodingKey, Header, TokenData, Validation};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

static JWT_SECRET: OnceLock<String> = OnceLock::new();
const JWT_EXPIRY_HOURS: i64 = 24;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,           // subject (user_id)
    pub exp: i64,              // expiration time
    pub iat: i64,              // issued at
    pub rol: String,           // role
}

pub fn init_jwt_secret(secret: String) {
    let _ = JWT_SECRET.set(secret);
}

pub fn get_jwt_secret() -> &'static str {
    JWT_SECRET.get().expect("JWT secret not initialized")
}

pub fn criar_token(user_id: &str, role: &str) -> Result<String, String> {
    let now = Utc::now();
    let expiry = now + Duration::hours(JWT_EXPIRY_HOURS);

    let claims = Claims {
        sub: user_id.to_string(),
        exp: expiry.timestamp(),
        iat: now.timestamp(),
        rol: role.to_string(),
    };

    let secret = get_jwt_secret();
    jsonwebtoken::encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_ref()),
    )
    .map_err(|e| format!("Failed to create token: {}", e))
}

pub fn validar_token(token: &str) -> Result<TokenData<Claims>, String> {
    let secret = get_jwt_secret();
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::default(),
    )
    .map_err(|e| format!("Invalid token: {}", e))
}

pub async fn auth_middleware(
    mut req: Request,
    next: Next,
) -> Result<Response, (StatusCode, String)> {
    let auth_header = req
        .headers()
        .get("authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| (StatusCode::UNAUTHORIZED, "Missing authorization header".to_string()))?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| (StatusCode::UNAUTHORIZED, "Invalid token format".to_string()))?;

    let claims = validar_token(token)
        .map_err(|e| (StatusCode::UNAUTHORIZED, e))?;

    req.extensions_mut().insert(claims.claims);

    Ok(next.run(req).await)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_and_validate_token() {
        init_jwt_secret("test-secret".to_string());
        let token = criar_token("user123", "admin").expect("Failed to create token");
        let claims = validar_token(&token).expect("Failed to validate token");

        assert_eq!(claims.claims.sub, "user123");
        assert_eq!(claims.claims.rol, "admin");
    }

    #[test]
    fn test_invalid_token() {
        init_jwt_secret("test-secret".to_string());
        let result = validar_token("invalid-token");
        assert!(result.is_err());
    }

    #[test]
    fn test_expired_token() {
        init_jwt_secret("test-secret".to_string());
        let now = Utc::now();
        let past = now - Duration::hours(25);

        let claims = Claims {
            sub: "user123".to_string(),
            exp: past.timestamp(),
            iat: now.timestamp(),
            rol: "user".to_string(),
        };

        let secret = "test-secret";
        let token = jsonwebtoken::encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_ref()),
        ).expect("Failed to encode");

        let result = validar_token(&token);
        assert!(result.is_err());
    }
}