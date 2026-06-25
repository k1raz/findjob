use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserContext {
    pub user_id: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct LoginRequest {
    pub username: String,
    pub password: Option<String>,
}

#[derive(Clone)]
pub struct AuthCredentials {
    username: String,
    password: String,
}

impl AuthCredentials {
    pub fn new(username: String, password: String) -> Self {
        Self { username, password }
    }

    pub fn verify(&self, username: &str, password: Option<&str>) -> bool {
        self.username == username && password.is_some_and(|p| p == self.password)
    }
}
