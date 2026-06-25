use crate::domain::vacancy::{SourceUrl, Vacancy, VacancyRepository};
use crate::errors::DatabaseError;
use crate::infrastructure::postgres::PostgresDB;
use async_trait::async_trait;
use std::sync::Arc;

pub struct PostgresVacancyRepository {
    db: Arc<PostgresDB>,
}

impl PostgresVacancyRepository {
    pub fn new(db: Arc<PostgresDB>) -> Self {
        Self { db }
    }

    pub async fn setup_database(&self) -> Result<(), DatabaseError> {
        let query = "
            CREATE TABLE IF NOT EXISTS vacancies (
                id SERIAL PRIMARY KEY,
                title TEXT NOT NULL,
                company TEXT NOT NULL,
                position TEXT NOT NULL,
                salary TEXT NOT NULL,
                location TEXT NOT NULL,
                posted_date TEXT NOT NULL,
                apply_url TEXT,
                apply_email TEXT,
                apply_linkedin TEXT,
                source TEXT NOT NULL,
                UNIQUE (title, company)
            )
        ";
        self.db.execute(query, &[]).await?;
        Ok(())
    }
}

#[async_trait]
impl VacancyRepository for PostgresVacancyRepository {
    async fn save(&self, vacancy: &Vacancy) -> Result<(), DatabaseError> {
        let source_str = match vacancy.source {
            SourceUrl::LinkedIn => "LinkedIn",
            SourceUrl::ReadyToTouch => "ReadyToTouch",
            SourceUrl::Ashby => "Ashby",
            SourceUrl::RustJobs => "RustJobs",
        };

        let query = "
            INSERT INTO vacancies (
                title, company, position, salary, location, 
                posted_date, apply_url, apply_email, apply_linkedin, source
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            ON CONFLICT (title, company) DO UPDATE SET
                position = EXCLUDED.position,
                salary = EXCLUDED.salary,
                location = EXCLUDED.location,
                posted_date = EXCLUDED.posted_date,
                apply_url = EXCLUDED.apply_url,
                apply_email = EXCLUDED.apply_email,
                apply_linkedin = EXCLUDED.apply_linkedin,
                source = EXCLUDED.source
        ";

        self.db
            .execute(
                query,
                &[
                    &vacancy.title,
                    &vacancy.company,
                    &vacancy.position,
                    &vacancy.salary,
                    &vacancy.location,
                    &vacancy.posted_date,
                    &vacancy.apply_url,
                    &vacancy.apply_email,
                    &vacancy.apply_linkedin,
                    &source_str,
                ],
            )
            .await?;

        Ok(())
    }

    async fn exists(&self, company: &str, title: &str) -> Result<bool, DatabaseError> {
        let query = "SELECT EXISTS(SELECT 1 FROM vacancies WHERE company = $1 AND title = $2)";
        let rows = self.db.query(query, &[&company, &title]).await?;
        if let Some(row) = rows.first() {
            Ok(row.get(0))
        } else {
            Ok(false)
        }
    }

    async fn get_all(&self) -> Result<Vec<Vacancy>, DatabaseError> {
        let rows = self.db.query("SELECT * FROM vacancies", &[]).await?;

        let mut vacancies = Vec::new();
        for row in rows {
            let source_str: String = row.get("source");
            let source = match source_str.as_str() {
                "LinkedIn" => SourceUrl::LinkedIn,
                "ReadyToTouch" => SourceUrl::ReadyToTouch,
                "Ashby" => SourceUrl::Ashby,
                "RustJobs" => SourceUrl::RustJobs,
                _ => SourceUrl::LinkedIn,
            };

            vacancies.push(Vacancy {
                id: row.get::<_, i32>("id"),
                title: row.get::<_, String>("title"),
                company: row.get::<_, String>("company"),
                position: row.get::<_, String>("position"),
                salary: row.get::<_, String>("salary"),
                location: row.get::<_, String>("location"),
                posted_date: row.get::<_, String>("posted_date"),
                apply_url: row.get::<_, Option<String>>("apply_url"),
                apply_email: row.get::<_, Option<String>>("apply_email"),
                apply_linkedin: row.get::<_, Option<String>>("apply_linkedin"),
                source,
            });
        }

        Ok(vacancies)
    }

    async fn get_by_id(&self, id: i32) -> Result<Option<Vacancy>, DatabaseError> {
        let rows = self
            .db
            .query("SELECT * FROM vacancies WHERE id = $1", &[&id])
            .await?;

        if let Some(row) = rows.first() {
            let source_str: String = row.get("source");
            let source = match source_str.as_str() {
                "LinkedIn" => SourceUrl::LinkedIn,
                "ReadyToTouch" => SourceUrl::ReadyToTouch,
                "Ashby" => SourceUrl::Ashby,
                "RustJobs" => SourceUrl::RustJobs,
                _ => SourceUrl::LinkedIn,
            };

            Ok(Some(Vacancy {
                id: row.get::<_, i32>("id"),
                title: row.get::<_, String>("title"),
                company: row.get::<_, String>("company"),
                position: row.get::<_, String>("position"),
                salary: row.get::<_, String>("salary"),
                location: row.get::<_, String>("location"),
                posted_date: row.get::<_, String>("posted_date"),
                apply_url: row.get::<_, Option<String>>("apply_url"),
                apply_email: row.get::<_, Option<String>>("apply_email"),
                apply_linkedin: row.get::<_, Option<String>>("apply_linkedin"),
                source,
            }))
        } else {
            Ok(None)
        }
    }
}
