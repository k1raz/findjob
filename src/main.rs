use actix_web::{App, HttpServer, web};
use job_invite_tool::application::notify_service::NotifyService;
use job_invite_tool::application::vacancy_service::VacancyService;
use job_invite_tool::config::AppConfig;
use job_invite_tool::domain::auth::AuthCredentials;
use job_invite_tool::domain::profile::ProfileRepository;
use job_invite_tool::domain::vacancy::VacancyProvider;
use job_invite_tool::infrastructure::auth::jwt_service::JwtService;
use job_invite_tool::infrastructure::http::http_builder::HttpBuilder;
use job_invite_tool::infrastructure::parsers::ashby::AshbyParser;
use job_invite_tool::infrastructure::parsers::ready_to_touch::ReadyToTouchParser;
use job_invite_tool::infrastructure::parsers::rust_jobs::RustJobsParser;
use job_invite_tool::infrastructure::postgres::PostgresDB;
use job_invite_tool::infrastructure::repositories::pg_profile_repository::PostgresProfileRepository;
use job_invite_tool::infrastructure::repositories::pg_vacancy_repository::PostgresVacancyRepository;
use job_invite_tool::infrastructure::repositories::redis_vacancy_repository::RedisVacancyRepository;
use job_invite_tool::presentation;
use std::sync::Arc;
use tokio::time::{self, Duration};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    rustls::crypto::ring::default_provider()
        .install_default()
        .expect("Failed to install rustls crypto provider");

    env_logger::init();
    let config = AppConfig::load();

    let jwt_service = Arc::new(JwtService::new(&config.jwt_secret));
    let auth_credentials =
        AuthCredentials::new(config.admin_username.clone(), config.admin_password.clone());
    let pg_db = Arc::new(PostgresDB::new(&config.database_url).await?);
    let pg_repo = Arc::new(PostgresVacancyRepository::new(pg_db.clone()));
    pg_repo.setup_database().await?;

    let profile_repo = Arc::new(PostgresProfileRepository::new(
        pg_db.clone(),
        config.encryption_key.clone(),
    ));
    profile_repo.setup_database().await?;

    let redis_client = Arc::new(redis::Client::open(config.redis_url.clone())?);
    let redis_repo = Arc::new(RedisVacancyRepository::new(redis_client.clone()));
    redis_repo.setup_database().await?;

    let http_builder = HttpBuilder { proxies: vec![] };

    let ashby_parser = Arc::new(AshbyParser::new(
        http_builder.clone(),
        config.job_name.clone(),
        config.brave_api_key.clone(),
    ));

    let rtt_parser = Arc::new(ReadyToTouchParser::new(http_builder.clone()));
    let rust_jobs_parser = Arc::new(RustJobsParser::new(http_builder.clone()));

    let parsers: Vec<Arc<dyn VacancyProvider + Send + Sync>> = vec![
        rtt_parser as Arc<dyn VacancyProvider + Send + Sync>,
        rust_jobs_parser as Arc<dyn VacancyProvider + Send + Sync>,
        ashby_parser as Arc<dyn VacancyProvider + Send + Sync>,
    ];

    let vacancy_service = Arc::new(VacancyService::new(
        parsers,
        pg_repo.clone(),
        redis_repo.clone(),
    ));

    let notify_service = Arc::new(NotifyService::new(profile_repo.clone()));

    let vs = vacancy_service.clone();
    let ns = notify_service.clone();

    tokio::spawn(async move {
        let mut interval = time::interval(Duration::from_secs(12 * 60 * 60));
        loop {
            interval.tick().await;
            log::info!("Starting scheduled vacancy fetch...");

            match vs.process_new_vacancies(1).await {
                Ok(new_vacancies) => {
                    log::info!("Fetched {} new vacancies", new_vacancies.len());
                    for vacancy in new_vacancies {
                        if let Err(e) = ns.notify_employer(&vacancy).await {
                            log::error!(
                                "Failed to notify employer for vacancy {}: {}",
                                vacancy.title,
                                e
                            );
                        }
                    }
                }
                Err(e) => {
                    log::error!("Error during vacancy processing: {}", e);
                }
            }
        }
    });

    log::info!("Application started. Worker scheduled for every 12 hours.");

    let vs_data = web::Data::new(vacancy_service);
    let pr_data: web::Data<Arc<dyn ProfileRepository>> = web::Data::new(profile_repo.clone());
    let jwt_data = web::Data::new(jwt_service.clone());
    let auth_data = web::Data::new(auth_credentials);
    let port = config.port;

    HttpServer::new(move || {
        let jwt_svc = jwt_service.clone();
        App::new()
            .app_data(vs_data.clone())
            .app_data(pr_data.clone())
            .app_data(jwt_data.clone())
            .app_data(auth_data.clone())
            .configure(|cfg| presentation::api::routes::config(cfg, jwt_svc))
    })
    .bind(("0.0.0.0", port))?
    .run()
    .await?;

    Ok(())
}
