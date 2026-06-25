use crate::errors::DatabaseError;
use tokio_postgres::{Client, NoTls};

pub struct PostgresDB {
    client: Client,
}

impl PostgresDB {
    pub async fn new(connection_string: &str) -> Result<Self, DatabaseError> {
        let (client, connection) = tokio_postgres::connect(connection_string, NoTls)
            .await
            .map_err(|e| DatabaseError::ConnectionFailed(e.to_string()))?;

        tokio::spawn(async move {
            if let Err(e) = connection.await {
                log::error!("postgres connection error: {}", e);
            }
        });

        Ok(Self { client })
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    pub async fn execute(
        &self,
        query: &str,
        params: &[&(dyn tokio_postgres::types::ToSql + Sync)],
    ) -> Result<u64, DatabaseError> {
        self.client
            .execute(query, params)
            .await
            .map_err(|e| DatabaseError::QueryFailed(e.to_string()))
    }

    pub async fn query(
        &self,
        query: &str,
        params: &[&(dyn tokio_postgres::types::ToSql + Sync)],
    ) -> Result<Vec<tokio_postgres::Row>, DatabaseError> {
        self.client
            .query(query, params)
            .await
            .map_err(|e| DatabaseError::QueryFailed(e.to_string()))
    }
}
