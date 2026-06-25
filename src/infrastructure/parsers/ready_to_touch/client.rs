use crate::domain::vacancy::{SourceUrl, Vacancy};
use crate::errors::ParserError;
use crate::infrastructure::http::http_builder::HttpBuilder;
use crate::infrastructure::parsers::models::Root;
use http_body_util::BodyExt;

pub struct ReadyToTouchClient {
    engine: HttpBuilder,
}

impl ReadyToTouchClient {
    pub fn new(engine: HttpBuilder) -> Self {
        Self { engine }
    }

    pub async fn fetch_vacancies(&self, url: &str) -> Result<Vec<Vacancy>, ParserError> {
        let client = self.engine.build();
        let uri: hyper::Uri = url
            .parse()
            .map_err(|e| ParserError::ParseError(format!("Invalid URL: {}", e)))?;

        let response = client
            .get(uri)
            .await
            .map_err(|e| ParserError::ParseError(format!("Connection error: {}", e)))?;

        if !response.status().is_success() {
            return Err(ParserError::ParseError(format!(
                "Server returned status error: {}",
                response.status()
            )));
        }

        let body_bytes = response
            .collect()
            .await
            .map_err(|e| ParserError::ParseError(format!("Read error: {}", e)))?
            .to_bytes();

        let root: Root = serde_json::from_slice(&body_bytes)
            .map_err(|e| ParserError::ParseError(format!("Failed to parse JSON: {}", e)))?;

        let vacancies: Vec<Vacancy> = root
            .companies
            .into_iter()
            .map(|company| {
                let location = company
                    .industries
                    .as_ref()
                    .map(|industries| {
                        industries
                            .iter()
                            .filter_map(|i| i.name.clone())
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default();

                let apply_url = Some(format!("https://readytotouch.com/v/{}", company.id));

                Vacancy {
                    id: 0,
                    title: format!("Rust Developer at {}", company.name),
                    company: company.name,
                    position: company.r#type,
                    salary: "N/A".to_string(),
                    location,
                    posted_date: "N/A".to_string(),
                    apply_url,
                    apply_email: None,
                    apply_linkedin: company.linkedin_profile.and_then(|lp| lp.alias),
                    source: SourceUrl::ReadyToTouch,
                }
            })
            .collect();

        Ok(vacancies)
    }
}
