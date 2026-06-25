use crate::errors::{DatabaseError, ParserError};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[async_trait]
pub trait VacancyRepository {
    async fn save(&self, vacancy: &Vacancy) -> Result<(), DatabaseError>;
    async fn get_all(&self) -> Result<Vec<Vacancy>, DatabaseError>;
    async fn get_by_id(&self, id: i32) -> Result<Option<Vacancy>, DatabaseError>;
    async fn exists(&self, company: &str, title: &str) -> Result<bool, DatabaseError>;
}

#[async_trait]
pub trait VacancyProvider {
    async fn parse(&self, url: &str, days: i32) -> Result<Vec<Vacancy>, ParserError>;
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, utoipa::ToSchema)]
pub struct Vacancy {
    pub id: i32,
    pub title: String,
    pub company: String,
    pub position: String,
    pub salary: String,
    pub location: String,
    pub posted_date: String,
    pub apply_url: Option<String>,
    pub apply_email: Option<String>,
    pub apply_linkedin: Option<String>,
    pub source: SourceUrl,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, utoipa::ToSchema)]
pub enum SourceUrl {
    LinkedIn,
    ReadyToTouch,
    Ashby,
    RustJobs,
}
