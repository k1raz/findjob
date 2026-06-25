use crate::domain::vacancy::{Vacancy, VacancyProvider, VacancyRepository};
use crate::errors::AppError;
use std::sync::Arc;

pub struct VacancyService {
    parsers: Vec<Arc<dyn VacancyProvider + Send + Sync>>,
    postgres_repo: Arc<dyn VacancyRepository + Send + Sync>,
    redis_repo: Arc<dyn VacancyRepository + Send + Sync>,
}

impl VacancyService {
    pub fn new(
        parsers: Vec<Arc<dyn VacancyProvider + Send + Sync>>,
        postgres_repo: Arc<dyn VacancyRepository + Send + Sync>,
        redis_repo: Arc<dyn VacancyRepository + Send + Sync>,
    ) -> Self {
        Self {
            parsers,
            postgres_repo,
            redis_repo,
        }
    }

    pub async fn process_new_vacancies(&self, days: i32) -> Result<Vec<Vacancy>, AppError> {
        let mut all_new_vacancies = Vec::new();

        for parser in &self.parsers {
            match parser.parse("", days).await {
                Ok(vacancies) => {
                    log::info!("Parser found {} vacancies", vacancies.len());
                    for vacancy in vacancies {
                        if !self
                            .redis_repo
                            .exists(&vacancy.company, &vacancy.title)
                            .await?
                        {
                            log::info!(
                                "New vacancy found: {} at {}",
                                vacancy.title,
                                vacancy.company
                            );

                            self.postgres_repo.save(&vacancy).await?;
                            self.redis_repo.save(&vacancy).await?;

                            all_new_vacancies.push(vacancy);
                        }
                    }
                }
                Err(e) => {
                    log::error!("Parser error: {}", e);
                }
            }
        }

        Ok(all_new_vacancies)
    }

    pub async fn get_all_vacancies(&self) -> Result<Vec<Vacancy>, AppError> {
        self.postgres_repo
            .get_all()
            .await
            .map_err(AppError::Database)
    }

    pub async fn fetch_from_url(&self, url: &str, days: i32) -> Result<Vec<Vacancy>, AppError> {
        let mut vacancies = Vec::new();
        for parser in &self.parsers {
            if let Ok(found) = parser.parse(url, days).await {
                vacancies.extend(found);
            }
        }
        Ok(vacancies)
    }
}
