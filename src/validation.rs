use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Validate, Deserialize)]
pub struct LoginRequest {
    #[validate(email)]
    pub email: String,

    #[validate(length(min = 8, max = 128))]
    pub password: String,
}

// Validate UUID to prevent path traversal
pub fn validar_uuid(id: &str) -> Result<(), validator::ValidationError> {
    if uuid::Uuid::parse_str(id).is_err() {
        return Err(validator::ValidationError::new("invalid_id"));
    }
    Ok(())
}