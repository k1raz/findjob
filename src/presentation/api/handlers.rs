use crate::application::vacancy_service::VacancyService;
use crate::domain::auth::{AuthCredentials, LoginRequest, UserContext};
use crate::domain::profile::{ProfileRepository, UserProfile};
use crate::domain::vacancy::Vacancy;
use crate::errors::AppError;
use crate::infrastructure::auth::jwt_service::JwtService;
use actix_web::HttpMessage;
use actix_web::{HttpResponse, web};
use std::sync::Arc;

#[utoipa::path(
    post,
    path = "/api/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = String),
        (status = 400, description = "Bad request")
    ),
    tag = "auth"
)]
pub async fn login(
    jwt_service: web::Data<Arc<JwtService>>,
    auth_credentials: web::Data<AuthCredentials>,
    login_data: web::Json<LoginRequest>,
) -> Result<HttpResponse, AppError> {
    if !auth_credentials.verify(&login_data.username, login_data.password.as_deref()) {
        return Err(AppError::Api(crate::errors::ApiError::Unauthorized));
    }

    let token = jwt_service
        .generate_token(&login_data.username)
        .map_err(|e| AppError::Api(crate::errors::ApiError::BadRequest(e.to_string())))?;

    Ok(HttpResponse::Ok().json(serde_json::json!({ "token": token })))
}

#[utoipa::path(
    get,
    path = "/api/profile",
    responses(
        (status = 200, description = "User profile found", body = UserProfile),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Profile not found")
    ),
    tag = "profile",
    security(
        ("jwt" = [])
    )
)]
pub async fn get_profile(
    profile_repo: web::Data<Arc<dyn ProfileRepository>>,
    req: actix_web::HttpRequest,
) -> Result<HttpResponse, AppError> {
    if let Some(user) = req.extensions().get::<UserContext>() {
        log::info!("Fetching profile for user: {}", user.user_id);
    } else {
        return Err(AppError::Api(crate::errors::ApiError::Unauthorized));
    }

    let profile = profile_repo.get_first().await?;
    match profile {
        Some(p) => Ok(HttpResponse::Ok().json(p)),
        None => Ok(HttpResponse::NotFound().json("Profile not found")),
    }
}

#[utoipa::path(
    post,
    path = "/api/profile",
    request_body = UserProfile,
    responses(
        (status = 200, description = "Profile updated"),
        (status = 201, description = "Profile created"),
        (status = 401, description = "Unauthorized")
    ),
    tag = "profile",
    security(
        ("jwt" = [])
    )
)]
pub async fn update_profile(
    profile_repo: web::Data<Arc<dyn ProfileRepository>>,
    profile: web::Json<UserProfile>,
    req: actix_web::HttpRequest,
) -> Result<HttpResponse, AppError> {
    if req.extensions().get::<UserContext>().is_none() {
        return Err(AppError::Api(crate::errors::ApiError::Unauthorized));
    }

    let existing = profile_repo.get_first().await?;
    match existing {
        Some(mut p) => {
            p.my_name = profile.my_name.clone();
            p.my_linkedin = profile.my_linkedin.clone();
            p.smtp_host = profile.smtp_host.clone();
            p.smtp_port = profile.smtp_port;
            p.smtp_user = profile.smtp_user.clone();
            p.smtp_pass = profile.smtp_pass.clone();
            p.smtp_from = profile.smtp_from.clone();
            profile_repo.update(p).await?;
            Ok(HttpResponse::Ok().json("Profile updated"))
        }
        None => {
            profile_repo.create(profile.into_inner()).await?;
            Ok(HttpResponse::Created().json("Profile created"))
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/vacancies",
    responses(
        (status = 200, description = "List of vacancies", body = [Vacancy]),
        (status = 401, description = "Unauthorized")
    ),
    tag = "vacancies",
    security(
        ("jwt" = [])
    )
)]
pub async fn get_vacancies(
    vacancy_service: web::Data<Arc<VacancyService>>,
    req: actix_web::HttpRequest,
) -> Result<HttpResponse, AppError> {
    if req.extensions().get::<UserContext>().is_none() {
        return Err(AppError::Api(crate::errors::ApiError::Unauthorized));
    }

    let vacancies = vacancy_service.get_all_vacancies().await?;
    Ok(HttpResponse::Ok().json(vacancies))
}
