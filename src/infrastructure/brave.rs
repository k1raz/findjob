use crate::infrastructure::http::http_builder::HttpBuilder;
use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use serde_json::Value;

pub struct BraveSearch {
    api_key: String,
    engine: HttpBuilder,
}

impl BraveSearch {
    pub fn new(api_key: String, engine: HttpBuilder) -> Self {
        Self { api_key, engine }
    }

    pub async fn search_ashby_slug(&self, company_name: &str) -> Option<String> {
        if self.api_key.is_empty() {
            return None;
        }

        let client = self.engine.build();
        let query = format!("site:jobs.ashbyhq.com {}", company_name);
        let url = format!(
            "https://api.search.brave.com/res/v1/web/search?q={}&count=3",
            urlencoding::encode(&query)
        );

        let req = hyper::Request::builder()
            .method("GET")
            .uri(url)
            .header("X-Subscription-Token", &self.api_key)
            .header("Accept", "application/json")
            .body(Full::new(Bytes::new()))
            .ok()?;

        let response = client.request(req).await.ok()?;
        let body_bytes = response.collect().await.ok()?.to_bytes();

        let json: Value = serde_json::from_slice(&body_bytes).ok()?;
        let results = json.get("web")?.get("results")?.as_array()?;

        for res in results {
            if let Some(url_str) = res.get("url").and_then(|u| u.as_str()) {
                if url_str.contains("jobs.ashbyhq.com") {
                    if let Ok(parsed_url) = url::Url::parse(url_str) {
                        if let Some(mut path_segments) = parsed_url.path_segments() {
                            if let Some(slug) = path_segments.next() {
                                if !slug.is_empty() {
                                    return Some(slug.to_string());
                                }
                            }
                        }
                    }
                }
            }
        }

        None
    }
}
