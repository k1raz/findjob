use actix_web::{HttpResponse, ResponseError};
use derive_more::{Display, Error};

#[derive(Debug, Display, Error)]
pub enum AppError {
    #[display("API error: {_0}")]
    Api(ApiError),

    #[display("SMTP error: {_0}")]
    Smtp(SmtpError),

    #[display("Parser error: {_0}")]
    Parser(ParserError),

    #[display("Database error: {_0}")]
    Database(DatabaseError),

    #[display("Config error: {_0}")]
    Config(ConfigError),
}

#[derive(Debug, Display)]
pub enum ApiError {
    #[display("bad request: {_0}")]
    BadRequest(String),

    #[display("not found: {_0}")]
    NotFound(String),

    #[display("unauthorized")]
    Unauthorized,

    #[display("internal server error")]
    Internal,
}

impl std::error::Error for ApiError {}

#[derive(Debug, Display)]
pub enum SmtpError {
    #[display("failed to send email: {_0}")]
    SendFailed(String),

    #[display("failed to build message: {_0}")]
    BuildFailed(String),

    #[display("authentication failed")]
    AuthFailed,
}

impl std::error::Error for SmtpError {}

#[derive(Debug, Display)]
pub enum ParserError {
    #[display("failed to parse: {_0}")]
    ParseError(String),

    #[display("invalid format: {_0}")]
    InvalidFormat(String),

    #[display("missing field: {_0}")]
    MissingField(String),
}

impl std::error::Error for ParserError {}

#[derive(Debug, Display)]
pub enum DatabaseError {
    #[display("connection failed: {_0}")]
    ConnectionFailed(String),

    #[display("query failed: {_0}")]
    QueryFailed(String),

    #[display("not found")]
    NotFound,

    #[display("already exists")]
    AlreadyExists,
}

impl std::error::Error for DatabaseError {}

#[derive(Debug, Display)]
pub enum ConfigError {
    #[display("missing environment variable: {_0}")]
    MissingEnv(String),

    #[display("invalid value for {_0}: {_1}")]
    InvalidValue(String, String),

    #[display("failed to load config: {_0}")]
    LoadFailed(String),
}

impl std::error::Error for ConfigError {}

impl ResponseError for ApiError {
    fn error_response(&self) -> HttpResponse {
        match self {
            ApiError::BadRequest(msg) => HttpResponse::BadRequest().json(msg),
            ApiError::NotFound(msg) => HttpResponse::NotFound().json(msg),
            ApiError::Unauthorized => HttpResponse::Unauthorized().finish(),
            ApiError::Internal => HttpResponse::InternalServerError().finish(),
        }
    }
}

impl ResponseError for AppError {
    fn error_response(&self) -> HttpResponse {
        match self {
            AppError::Api(e) => e.error_response(),
            _ => HttpResponse::InternalServerError().json(self.to_string()),
        }
    }
}

impl From<ApiError> for AppError {
    fn from(err: ApiError) -> Self {
        AppError::Api(err)
    }
}

impl From<SmtpError> for AppError {
    fn from(err: SmtpError) -> Self {
        AppError::Smtp(err)
    }
}

impl From<ParserError> for AppError {
    fn from(err: ParserError) -> Self {
        AppError::Parser(err)
    }
}

impl From<DatabaseError> for AppError {
    fn from(err: DatabaseError) -> Self {
        AppError::Database(err)
    }
}

impl From<ConfigError> for AppError {
    fn from(err: ConfigError) -> Self {
        AppError::Config(err)
    }
}
