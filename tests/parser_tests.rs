use job_invite_tool::domain::vacancy::VacancyProvider;
use job_invite_tool::infrastructure::http::http_builder::HttpBuilder;
use job_invite_tool::infrastructure::parsers::ashby::AshbyParser;
use job_invite_tool::infrastructure::parsers::ready_to_touch::ReadyToTouchParser;
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_ready_to_touch_parser_integration() {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let mock_server = MockServer::start().await;

    let mock_data = json!({
        "companies": [
            {
                "id": 1,
                "name": "Acme Corp",
                "type": "Product",
                "industries": [
                    { "id": 1, "name": "FinTech" }
                ],
                "linkedin_profile": { "alias": "acme-corp" }
            }
        ]
    });

    Mock::given(method("GET"))
        .and(path("/api/companies"))
        .respond_with(ResponseTemplate::new(200).set_body_json(mock_data))
        .mount(&mock_server)
        .await;

    let builder = HttpBuilder { proxies: vec![] };
    let parser = ReadyToTouchParser::new(builder);
    let url = format!("{}/api/companies", mock_server.uri());

    let vacancies = parser.parse(&url, 30).await.expect("Failed to parse RTT");

    assert_eq!(vacancies.len(), 1);
    assert_eq!(vacancies[0].company, "Acme Corp");
    assert_eq!(vacancies[0].title, "Rust Developer at Acme Corp");
}

#[tokio::test]
async fn test_ashby_parser_integration() {
    let _ = env_logger::try_init();
    let _ = rustls::crypto::ring::default_provider().install_default();
    let mock_server = MockServer::start().await;

    let mock_data = json!({
        "data": {
            "jobBoard": {
                "jobPostings": [
                    {
                        "id": "job-1",
                        "title": "Rust Software Engineer",
                        "locationName": "Remote",
                        "employmentType": "Full-time"
                    }
                ]
            }
        }
    });

    Mock::given(method("POST"))
        .and(path("/api/non-user-graphql"))
        .respond_with(ResponseTemplate::new(200).set_body_json(mock_data))
        .mount(&mock_server)
        .await;

    let builder = HttpBuilder { proxies: vec![] };
    let parser = AshbyParser::new(builder, "rust".to_string(), "api-key".to_string())
        .with_base_url(mock_server.uri());

    let vacancies = parser
        .parse("acme", 30)
        .await
        .expect("Failed to parse Ashby");

    assert_eq!(vacancies.len(), 1);
    assert_eq!(vacancies[0].company, "acme");
    assert_eq!(vacancies[0].title, "Rust Software Engineer");
}
