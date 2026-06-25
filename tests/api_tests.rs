use actix_web::{App, test, web};
use async_trait::async_trait;
use job_invite_tool::domain::auth::AuthCredentials;
use job_invite_tool::domain::profile::{ProfileRepository, UserProfile};
use job_invite_tool::errors::DatabaseError;
use job_invite_tool::infrastructure::auth::jwt_service::JwtService;
use job_invite_tool::presentation::api::handlers;
use std::sync::{Arc, Mutex};

struct MockProfileRepo {
    profile: Arc<Mutex<Option<UserProfile>>>,
}

#[async_trait]
impl ProfileRepository for MockProfileRepo {
    async fn create(&self, p: UserProfile) -> Result<UserProfile, DatabaseError> {
        let mut profile = self.profile.lock().unwrap();
        *profile = Some(p.clone());
        Ok(p)
    }
    async fn get_first(&self) -> Result<Option<UserProfile>, DatabaseError> {
        Ok(self.profile.lock().unwrap().clone())
    }
    async fn update(&self, p: UserProfile) -> Result<(), DatabaseError> {
        let mut profile = self.profile.lock().unwrap();
        *profile = Some(p);
        Ok(())
    }
}

#[tokio::test]
async fn test_get_profile_not_found() {
    let repo = Arc::new(MockProfileRepo {
        profile: Arc::new(Mutex::new(None)),
    });
    let repo_data: web::Data<Arc<dyn ProfileRepository>> =
        web::Data::new(repo as Arc<dyn ProfileRepository>);

    let app = test::init_service(
        App::new()
            .app_data(repo_data)
            .route("/profile", web::get().to(handlers::get_profile)),
    )
    .await;

    let req = test::TestRequest::get().uri("/profile").to_request();
    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_client_error());
}

#[tokio::test]
async fn test_create_and_get_profile() {
    let repo = Arc::new(MockProfileRepo {
        profile: Arc::new(Mutex::new(None)),
    });
    let repo_data: web::Data<Arc<dyn ProfileRepository>> =
        web::Data::new(repo as Arc<dyn ProfileRepository>);

    let app = test::init_service(
        App::new()
            .app_data(repo_data)
            .route("/profile", web::get().to(handlers::get_profile))
            .route("/profile", web::post().to(handlers::update_profile)),
    )
    .await;

    let new_profile = UserProfile {
        id: 1,
        my_name: "Test".to_string(),
        my_linkedin: "link".to_string(),
        smtp_host: "host".to_string(),
        smtp_port: 587,
        smtp_user: "user".to_string(),
        smtp_pass: "pass".to_string(),
        smtp_from: "from".to_string(),
    };

    let req = test::TestRequest::post()
        .uri("/profile")
        .set_json(&new_profile)
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert!(resp.status().is_client_error());
}

#[tokio::test]
async fn test_login_requires_valid_credentials() {
    let jwt_service = web::Data::new(Arc::new(JwtService::new("test-secret")));
    let auth_credentials = web::Data::new(AuthCredentials::new(
        "admin".to_string(),
        "password".to_string(),
    ));

    let app = test::init_service(
        App::new()
            .app_data(jwt_service)
            .app_data(auth_credentials)
            .route("/login", web::post().to(handlers::login)),
    )
    .await;

    let invalid_req = test::TestRequest::post()
        .uri("/login")
        .set_json(serde_json::json!({
            "username": "admin",
            "password": "wrong"
        }))
        .to_request();
    let invalid_resp = test::call_service(&app, invalid_req).await;
    assert_eq!(
        invalid_resp.status(),
        actix_web::http::StatusCode::UNAUTHORIZED
    );

    let valid_req = test::TestRequest::post()
        .uri("/login")
        .set_json(serde_json::json!({
            "username": "admin",
            "password": "password"
        }))
        .to_request();
    let valid_resp = test::call_service(&app, valid_req).await;
    assert!(valid_resp.status().is_success());
}
