use crate::domain::auth::LoginRequest;
use crate::domain::profile::UserProfile;
use crate::domain::vacancy::{SourceUrl, Vacancy};
use crate::infrastructure::auth::jwt_service::JwtService;
use crate::presentation::api::{handlers, middleware::JwtMiddleware};
use actix_files as fs;
use actix_web::web;
use std::sync::Arc;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::login,
        handlers::get_profile,
        handlers::update_profile,
        handlers::get_vacancies,
    ),
    components(
        schemas(UserProfile, Vacancy, SourceUrl, LoginRequest)
    ),
    modifiers(&SecurityAddon),
    tags(
        (name = "auth", description = "Authentication endpoints"),
        (name = "profile", description = "User profile management"),
        (name = "vacancies", description = "Job vacancies endpoints")
    )
)]
struct ApiDoc;

struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.as_mut().unwrap();
        components.add_security_scheme(
            "jwt",
            utoipa::openapi::security::SecurityScheme::Http(
                utoipa::openapi::security::HttpBuilder::new()
                    .scheme(utoipa::openapi::security::HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .build(),
            ),
        )
    }
}

pub fn config(cfg: &mut web::ServiceConfig, jwt_service: Arc<JwtService>) {
    cfg.service(
        web::scope("/api")
            .route("/login", web::post().to(handlers::login))
            .service(
                web::scope("")
                    .wrap(JwtMiddleware { jwt_service })
                    .route("/profile", web::get().to(handlers::get_profile))
                    .route("/profile", web::post().to(handlers::update_profile))
                    .route("/vacancies", web::get().to(handlers::get_vacancies)),
            ),
    )
    .service(
        SwaggerUi::new("/swagger-ui/{tail:.*}").url("/api-docs/openapi.json", ApiDoc::openapi()),
    )
    .service(fs::Files::new("/", "./frontend/dist").index_file("index.html"));
}
