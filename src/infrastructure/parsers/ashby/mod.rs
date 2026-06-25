pub mod client;
pub mod harvester;

use crate::domain::vacancy::{Vacancy, VacancyProvider};
use crate::errors::ParserError;
use crate::infrastructure::brave::BraveSearch;
use crate::infrastructure::http::http_builder::HttpBuilder;
use crate::infrastructure::parsers::ashby::client::AshbyClient;
use crate::infrastructure::parsers::ashby::harvester::AshbyHarvester;
use async_trait::async_trait;
use std::sync::Arc;

pub struct AshbyParser {
    client: AshbyClient,
    harvester: AshbyHarvester,
}

impl AshbyParser {
    pub fn new(builder: HttpBuilder, job_name: String, brave_api_key: String) -> Self {
        let brave = Arc::new(BraveSearch::new(brave_api_key, builder.clone()));
        Self {
            client: AshbyClient::new(builder.clone(), job_name),
            harvester: AshbyHarvester::new(builder, brave),
        }
    }

    pub fn with_base_url(mut self, base_url: String) -> Self {
        self.client = self.client.with_base_url(base_url);
        self
    }
}

#[async_trait]
impl VacancyProvider for AshbyParser {
    async fn parse(&self, url: &str, _days: i32) -> Result<Vec<Vacancy>, ParserError> {
        if url == "ashby://harvester" || url.is_empty() {
            // Если URL пустой или специальный, запускаем перебор всех известных компаний
            self.harvester.harvest().await
        } else {
            // Если передан конкретный URL или slug
            let slug = if url.starts_with("http") {
                url.trim_end_matches('/').split('/').last().unwrap_or(url)
            } else {
                url
            };
            let (vacancies, _) = self.client.fetch_for_slug(slug).await?;
            Ok(vacancies)
        }
    }
}
