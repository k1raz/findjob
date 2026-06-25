use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum SourceUrl {
    LinkedIn,
    ReadyToTouch,
    Ashby,
    RustJobs,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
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
