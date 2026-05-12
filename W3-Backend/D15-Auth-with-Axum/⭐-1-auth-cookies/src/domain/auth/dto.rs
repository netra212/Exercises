use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Deserialize, Validate)]
pub struct AuthFormDto {
    #[validate(email(message = "Invalid email"))]
    pub email: String,
    #[validate(length(min = 8, message = "Password must have at least 8 characters"))]
    pub password: String,
}

#[derive(Serialize, Deserialize)]
pub struct AuthData {
    pub is_authenticated: bool,
}

#[derive(Serialize, Deserialize)]
pub struct AuthResponse {
    pub is_authenticated: bool,
    pub success: bool,
    pub errors: Option<AuthFieldErrors>,
}

#[derive(Serialize, Deserialize)]
pub struct AuthFieldErrors {
    pub email: Option<String>,
    pub password: Option<String>,
}
