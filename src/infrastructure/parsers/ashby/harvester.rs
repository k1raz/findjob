use crate::domain::vacancy::Vacancy;
use crate::errors::ParserError;
use crate::infrastructure::brave::BraveSearch;
use crate::infrastructure::http::http_builder::HttpBuilder;
use crate::infrastructure::parsers::ashby::client::AshbyClient;
use std::sync::Arc;

use serde::Deserialize;
use std::fs;

#[derive(Deserialize)]
struct CompanyList {
    companies: Companies,
}

#[derive(Deserialize)]
struct Companies {
    list: Vec<String>,
}

pub struct AshbyHarvester {
    client: AshbyClient,
    brave: Arc<BraveSearch>,
}

impl AshbyHarvester {
    pub fn new(builder: HttpBuilder, brave: Arc<BraveSearch>) -> Self {
        Self {
            client: AshbyClient::new(builder, "rust".to_string()),
            brave,
        }
    }

    pub fn known_companies() -> Vec<String> {
        match fs::read_to_string("known_companies.toml") {
            Ok(content) => {
                let list: CompanyList = toml::from_str(&content).unwrap_or_else(|_| CompanyList {
                    companies: Companies { list: vec![] },
                });
                list.companies.list
            }
            Err(_) => vec![],
        }
    }

    pub async fn harvest(&self) -> Result<Vec<Vacancy>, ParserError> {
        let mut all_vacancies = Vec::new();
        for original_slug in Self::known_companies() {
            let mut current_slug = original_slug.to_string();

            log::info!("Checking Ashby company: {}", current_slug);

            let (mut rust_jobs, total_any) = match self.client.fetch_for_slug(&current_slug).await {
                Ok(res) => res,
                Err(e) => {
                    log::warn!("  ⚠️ {}: Error fetching: {}", current_slug, e);
                    (vec![], 0)
                }
            };

            if total_any == 0 {
                if let Some(suggested) = self.brave.search_ashby_slug(&original_slug).await {
                    if suggested != current_slug {
                        log::info!(
                            "  🔍 Brave suggested new slug: {} -> {}",
                            current_slug,
                            suggested
                        );
                        if let Ok((v, count)) = self.client.fetch_for_slug(&suggested).await {
                            if count > 0 {
                                rust_jobs = v;
                                current_slug = suggested;
                            }
                        }
                    }
                }
            }

            if !rust_jobs.is_empty() {
                log::info!("  ✅ {}: Found {} Rust jobs", current_slug, rust_jobs.len());
                all_vacancies.extend(rust_jobs);
            }
        }
        Ok(all_vacancies)
    }
}
