pub mod client;

use crate::domain::vacancy::{Vacancy, VacancyProvider};
use crate::errors::ParserError;
use crate::infrastructure::http::http_builder::HttpBuilder;
use crate::infrastructure::parsers::ready_to_touch::client::ReadyToTouchClient;
use async_trait::async_trait;

pub struct ReadyToTouchParser {
    client: ReadyToTouchClient,
}

impl ReadyToTouchParser {
    pub fn new(builder: HttpBuilder) -> Self {
        Self {
            client: ReadyToTouchClient::new(builder),
        }
    }
}

#[async_trait]
impl VacancyProvider for ReadyToTouchParser {
    async fn parse(&self, url: &str, _days: i32) -> Result<Vec<Vacancy>, ParserError> {
        let target_url = if url.is_empty() {
            "https://readytotouch.com/api/v1/companies"
        } else {
            url
        };
        self.client.fetch_vacancies(target_url).await
    }
}
