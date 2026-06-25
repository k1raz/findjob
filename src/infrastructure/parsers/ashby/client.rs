use crate::domain::vacancy::{SourceUrl, Vacancy};
use crate::errors::ParserError;
use crate::infrastructure::http::http_builder::HttpBuilder;
use crate::infrastructure::parsers::models::AshbyResponse;
use bytes::Bytes;
use http_body_util::{BodyExt, Full};

pub struct AshbyClient {
    engine: HttpBuilder,
    base_url: String,
    job_name: String,
}

impl AshbyClient {
    pub fn new(engine: HttpBuilder, job_name: String) -> Self {
        Self {
            engine,
            base_url: "https://jobs.ashbyhq.com".to_string(),
            job_name,
        }
    }

    pub fn with_base_url(mut self, base_url: String) -> Self {
        self.base_url = base_url;
        self
    }

    pub async fn fetch_for_slug(&self, slug: &str) -> Result<(Vec<Vacancy>, usize), ParserError> {
        let client = self.engine.build();
        let graphql_url = format!(
            "{}/api/non-user-graphql?op=ApiJobBoardWithTeams",
            self.base_url
        );
        log::debug!("Fetching Ashby for slug: {} via {}", slug, graphql_url);

        let query = r#"
        query ApiJobBoardWithTeams($organizationHostedJobsPageName: String!) {
          jobBoard: jobBoardWithTeams(organizationHostedJobsPageName: $organizationHostedJobsPageName) {
            jobPostings {
              id
              title
              locationName
              workplaceType
              employmentType
            }
          }
        }
        "#;

        let payload = serde_json::json!({
            "operationName": "ApiJobBoardWithTeams",
            "variables": {"organizationHostedJobsPageName": slug},
            "query": query
        });

        let body_bytes =
            serde_json::to_vec(&payload).map_err(|e| ParserError::ParseError(e.to_string()))?;

        let req = hyper::Request::builder()
            .method("POST")
            .uri(graphql_url)
            .header("Content-Type", "application/json")
            .header("User-Agent", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/122.0.0.0 Safari/537.36")
            .header("Origin", "https://jobs.ashbyhq.com")
            .header("Referer", format!("https://jobs.ashbyhq.com/{}", slug))
            .body(Full::new(Bytes::from(body_bytes)))
            .map_err(|e| ParserError::ParseError(e.to_string()))?;

        let response = client
            .request(req)
            .await
            .map_err(|e| ParserError::ParseError(e.to_string()))?;

        if !response.status().is_success() {
            log::warn!("Ashby API returned {} for slug {}", response.status(), slug);
            return Ok((vec![], 0));
        }

        let body = response
            .collect()
            .await
            .map_err(|e| ParserError::ParseError(e.to_string()))?
            .to_bytes();

        let ashby_resp: AshbyResponse = serde_json::from_slice(&body).map_err(|e| {
            ParserError::ParseError(format!("Failed to parse Ashby JSON for {}: {}", slug, e))
        })?;

        let mut vacancies = Vec::new();
        let mut total_count = 0;

        if let Some(data) = ashby_resp.data {
            if let Some(job_board) = data.job_board {
                total_count = job_board.job_postings.len();
                if total_count > 0 {
                    log::debug!("Ashby found {} total postings for {}", total_count, slug);
                }
                for posting in job_board.job_postings {
                    let title = posting.title.to_lowercase();
                    if title.contains(&self.job_name)
                        || title.contains("rust")
                        || title.contains("backend")
                        || title.contains("software")
                    {
                        let location_name = posting
                            .location_name
                            .unwrap_or_else(|| "Remote".to_string());
                        let employment_type = posting
                            .employment_type
                            .unwrap_or_else(|| "Full-time".to_string());

                        vacancies.push(Vacancy {
                            id: 0,
                            title: posting.title,
                            company: slug.to_string(),
                            position: employment_type,
                            salary: "N/A".to_string(),
                            location: location_name,
                            posted_date: "N/A".to_string(),
                            apply_url: Some(format!(
                                "https://jobs.ashbyhq.com/{}/{}",
                                slug, posting.id
                            )),
                            apply_email: None,
                            apply_linkedin: None,
                            source: SourceUrl::Ashby,
                        });
                    }
                }
            }
        }

        Ok((vacancies, total_count))
    }
}
