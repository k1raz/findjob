use job_invite_tool::infrastructure::http::http_builder::HttpBuilder;

#[test]
fn test_http_builder_parse_proxy() {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let builder = HttpBuilder {
        proxies: vec!["http://154.193.146.58:41126:V3IYTP1Y:NVUDUYVU".to_string()],
    };

    let client = builder.build();
    assert!(client.connector.is_some());
}

#[tokio::test]
async fn test_profile_repository_encryption() {}
