use crate::errors::DatabaseError;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[async_trait]
pub trait ProfileRepository: Send + Sync {
    async fn create(&self, p: UserProfile) -> Result<UserProfile, DatabaseError>;
    async fn get_first(&self) -> Result<Option<UserProfile>, DatabaseError>;
    async fn update(&self, p: UserProfile) -> Result<(), DatabaseError>;
}

#[derive(Debug, Serialize, Deserialize, Clone, utoipa::ToSchema)]
pub struct UserProfile {
    pub id: i32,
    pub my_name: String,
    pub my_linkedin: String,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_user: String,
    pub smtp_pass: String,
    pub smtp_from: String,
}

pub struct CreateProfileRequest {
    pub my_name: String,
    pub my_linkedin: String,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_user: String,
    pub smtp_pass: String,
    pub smtp_from: String,
}
