use crate::domain::profile::{ProfileRepository, UserProfile};
use crate::errors::DatabaseError;
use crate::infrastructure::postgres::PostgresDB;
use async_trait::async_trait;
use magic_crypt::{MagicCryptTrait, new_magic_crypt};
use std::sync::Arc;

pub struct PostgresProfileRepository {
    db: Arc<PostgresDB>,
    encryption_key: String,
}

impl PostgresProfileRepository {
    pub fn new(db: Arc<PostgresDB>, encryption_key: String) -> Self {
        Self { db, encryption_key }
    }

    fn encrypt(&self, data: &str) -> String {
        let mc = new_magic_crypt!(&self.encryption_key, 256);
        mc.encrypt_str_to_base64(data)
    }

    fn decrypt(&self, data: &str) -> Result<String, DatabaseError> {
        let mc = new_magic_crypt!(&self.encryption_key, 256);
        mc.decrypt_base64_to_string(data)
            .map_err(|e| DatabaseError::QueryFailed(format!("Decryption failed: {}", e)))
    }

    pub async fn setup_database(&self) -> Result<(), DatabaseError> {
        let query = "
            CREATE TABLE IF NOT EXISTS profiles (
                id SERIAL PRIMARY KEY,
                my_name TEXT NOT NULL,
                my_linkedin TEXT NOT NULL,
                smtp_host TEXT NOT NULL,
                smtp_port INTEGER NOT NULL,
                smtp_user TEXT NOT NULL,
                smtp_pass TEXT NOT NULL,
                smtp_from TEXT NOT NULL
            )
        ";
        self.db.execute(query, &[]).await?;
        Ok(())
    }
}

#[async_trait]
impl ProfileRepository for PostgresProfileRepository {
    async fn create(&self, p: UserProfile) -> Result<UserProfile, DatabaseError> {
        let query = "
            INSERT INTO profiles (my_name, my_linkedin, smtp_host, smtp_port, smtp_user, smtp_pass, smtp_from)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id
        ";

        let enc_host = self.encrypt(&p.smtp_host);
        let enc_user = self.encrypt(&p.smtp_user);
        let enc_pass = self.encrypt(&p.smtp_pass);

        let port = p.smtp_port as i32;
        let rows = self
            .db
            .query(
                query,
                &[
                    &p.my_name,
                    &p.my_linkedin,
                    &enc_host,
                    &port,
                    &enc_user,
                    &enc_pass,
                    &p.smtp_from,
                ],
            )
            .await?;

        if let Some(row) = rows.first() {
            let id: i32 = row.get(0);
            return Ok(UserProfile { id, ..p });
        }

        Err(DatabaseError::QueryFailed(
            "Failed to create profile".to_string(),
        ))
    }

    async fn get_first(&self) -> Result<Option<UserProfile>, DatabaseError> {
        let query = "SELECT id, my_name, my_linkedin, smtp_host, smtp_port, smtp_user, smtp_pass, smtp_from FROM profiles LIMIT 1";
        let rows = self.db.query(query, &[]).await?;

        if let Some(row) = rows.first() {
            let port: i32 = row.get(4);

            let host: String = row.get(3);
            let user: String = row.get(5);
            let pass: String = row.get(6);

            Ok(Some(UserProfile {
                id: row.get(0),
                my_name: row.get(1),
                my_linkedin: row.get(2),
                smtp_host: self.decrypt(&host)?,
                smtp_port: port as u16,
                smtp_user: self.decrypt(&user)?,
                smtp_pass: self.decrypt(&pass)?,
                smtp_from: row.get(7),
            }))
        } else {
            Ok(None)
        }
    }

    async fn update(&self, p: UserProfile) -> Result<(), DatabaseError> {
        let query = "
            UPDATE profiles SET 
                my_name = $1, my_linkedin = $2, smtp_host = $3, 
                smtp_port = $4, smtp_user = $5, smtp_pass = $6, smtp_from = $7
            WHERE id = $8
        ";

        let enc_host = self.encrypt(&p.smtp_host);
        let enc_user = self.encrypt(&p.smtp_user);
        let enc_pass = self.encrypt(&p.smtp_pass);

        let port = p.smtp_port as i32;
        self.db
            .execute(
                query,
                &[
                    &p.my_name,
                    &p.my_linkedin,
                    &enc_host,
                    &port,
                    &enc_user,
                    &enc_pass,
                    &p.smtp_from,
                    &p.id,
                ],
            )
            .await?;
        Ok(())
    }
}
