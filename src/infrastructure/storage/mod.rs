use redis::Commands;
use std::error::Error;

pub struct RedisConnectionManager {
    client: redis::Client,
}

impl RedisConnectionManager {
    pub fn new<T: redis::IntoConnectionInfo>(params: T) -> RedisConnectionManager {
        let client = redis::Client::open(params).expect("Failed to create redis client");
        RedisConnectionManager { client }
    }

    pub fn set_ex(
        &self,
        key: &str,
        value: &str,
        seconds: usize,
    ) -> Result<(), Box<dyn Error + Send + Sync>> {
        let mut conn = self.client.get_connection()?;
        let _: () = conn.set_ex(key, value, seconds as u64)?;
        Ok(())
    }

    pub fn get(&self, key: &str) -> Option<String> {
        let mut conn = self.client.get_connection().ok()?;
        let res: redis::RedisResult<Vec<u8>> = conn.get(key);

        match res {
            Ok(v) => Some(String::from_utf8_lossy(&v).into_owned()),
            Err(_) => None,
        }
    }

    pub fn del(&self, key: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
        let mut conn = self.client.get_connection()?;
        let _: () = conn.del(key)?;
        Ok(())
    }

    pub fn flushdb(&self) -> Result<(), Box<dyn Error + Send + Sync>> {
        let mut conn = self.client.get_connection()?;
        let _: () = redis::cmd("FLUSHDB").query(&mut conn)?;
        Ok(())
    }
}
