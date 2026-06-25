use std::env;

pub struct AppConfig {
    pub database_url: String,
    pub redis_url: String,
    pub brave_api_key: String,
    pub job_name: String,
    pub port: u16,
    pub encryption_key: String,
    pub jwt_secret: String,
    pub admin_username: String,
    pub admin_password: String,
}

impl AppConfig {
    pub fn load() -> Self {
        dotenv::dotenv().ok();

        Self {
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
            redis_url: env::var("REDIS_URL").expect("REDIS_URL must be set"),
            brave_api_key: env::var("BRAVE_API_KEY").unwrap_or_default(),
            job_name: env::var("JOB_NAME").unwrap_or_else(|_| "rust".to_string()),
            port: env::var("PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .unwrap_or(8080),
            encryption_key: env::var("ENCRYPTION_KEY")
                .unwrap_or_else(|_| "default_secret_key_32_chars_long!!".to_string()),
            jwt_secret: env::var("JWT_SECRET")
                .unwrap_or_else(|_| "default_jwt_secret_key_change_me!!".to_string()),
            admin_username: env::var("ADMIN_USERNAME").unwrap_or_else(|_| "admin".to_string()),
            admin_password: env::var("ADMIN_PASSWORD").unwrap_or_else(|_| "admin".to_string()),
        }
    }
}
