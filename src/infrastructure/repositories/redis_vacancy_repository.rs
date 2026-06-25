use crate::domain::vacancy::{Vacancy, VacancyRepository};
use crate::errors::DatabaseError;
use async_trait::async_trait;
use redis::AsyncCommands;
use std::sync::Arc;

pub struct RedisVacancyRepository {
    client: Arc<redis::Client>,
}

impl RedisVacancyRepository {
    pub fn new(client: Arc<redis::Client>) -> Self {
        Self { client }
    }

    pub async fn setup_database(&self) -> Result<(), DatabaseError> {
        let mut conn = self
            .client
            .get_multiplexed_async_connection()
            .await
            .map_err(|e| DatabaseError::ConnectionFailed(e.to_string()))?;

        let _: String = redis::cmd("PING")
            .query_async(&mut conn)
            .await
            .map_err(|e| DatabaseError::ConnectionFailed(e.to_string()))?;

        Ok(())
    }
}

#[async_trait]
impl VacancyRepository for RedisVacancyRepository {
    async fn exists(&self, company: &str, title: &str) -> Result<bool, DatabaseError> {
        let mut conn = self
            .client
            .get_multiplexed_async_connection()
            .await
            .map_err(|e| DatabaseError::ConnectionFailed(e.to_string()))?;

        let field = format!("{}:{}", company, title);
        let exists: bool = conn
            .hexists("vacancies", &field)
            .await
            .map_err(|e| DatabaseError::QueryFailed(e.to_string()))?;

        Ok(exists)
    }

    async fn save(&self, vacancy: &Vacancy) -> Result<(), DatabaseError> {
        let mut conn = self
            .client
            .get_multiplexed_async_connection()
            .await
            .map_err(|e| DatabaseError::ConnectionFailed(e.to_string()))?;

        let value = serde_json::to_string(vacancy)
            .map_err(|e| DatabaseError::QueryFailed(format!("Serialization failed: {}", e)))?;

        let id_key = format!("vacancy:{}", vacancy.id);
        let _: () = conn
            .set(&id_key, &value)
            .await
            .map_err(|e| DatabaseError::QueryFailed(e.to_string()))?;

        let field = format!("{}:{}", vacancy.company, vacancy.title);
        let _: () = conn
            .hset("vacancies", field, value)
            .await
            .map_err(|e| DatabaseError::QueryFailed(e.to_string()))?;

        Ok(())
    }

    async fn get_all(&self) -> Result<Vec<Vacancy>, DatabaseError> {
        let mut conn = self
            .client
            .get_multiplexed_async_connection()
            .await
            .map_err(|e| DatabaseError::ConnectionFailed(e.to_string()))?;

        let values: Vec<String> = conn
            .hvals("vacancies")
            .await
            .map_err(|e| DatabaseError::QueryFailed(e.to_string()))?;

        let mut vacancies = Vec::new();
        for val in values {
            let vacancy: Vacancy = serde_json::from_str(&val).map_err(|e| {
                DatabaseError::QueryFailed(format!("Deserialization failed: {}", e))
            })?;
            vacancies.push(vacancy);
        }

        Ok(vacancies)
    }

    async fn get_by_id(&self, id: i32) -> Result<Option<Vacancy>, DatabaseError> {
        let mut conn = self
            .client
            .get_multiplexed_async_connection()
            .await
            .map_err(|e| DatabaseError::ConnectionFailed(e.to_string()))?;

        let id_key = format!("vacancy:{}", id);
        let val: Option<String> = conn
            .get(&id_key)
            .await
            .map_err(|e| DatabaseError::QueryFailed(e.to_string()))?;

        match val {
            Some(json) => {
                let vacancy: Vacancy = serde_json::from_str(&json).map_err(|e| {
                    DatabaseError::QueryFailed(format!("Deserialization failed: {}", e))
                })?;
                Ok(Some(vacancy))
            }
            None => Ok(None),
        }
    }
}
