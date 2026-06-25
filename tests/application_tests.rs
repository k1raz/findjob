use async_trait::async_trait;
use job_invite_tool::application::vacancy_service::VacancyService;
use job_invite_tool::domain::vacancy::{SourceUrl, Vacancy, VacancyProvider, VacancyRepository};
use job_invite_tool::errors::{DatabaseError, ParserError};
use std::sync::Arc;
use std::sync::Mutex;

struct MockParser {
    vacancies: Vec<Vacancy>,
}

#[async_trait]
impl VacancyProvider for MockParser {
    async fn parse(&self, _url: &str, _days: i32) -> Result<Vec<Vacancy>, ParserError> {
        Ok(self.vacancies.clone())
    }
}

struct MockRepo {
    saved: Arc<Mutex<Vec<Vacancy>>>,
}

#[async_trait]
impl VacancyRepository for MockRepo {
    async fn save(&self, vacancy: &Vacancy) -> Result<(), DatabaseError> {
        self.saved.lock().unwrap().push(vacancy.clone());
        Ok(())
    }
    async fn get_all(&self) -> Result<Vec<Vacancy>, DatabaseError> {
        Ok(self.saved.lock().unwrap().clone())
    }
    async fn get_by_id(&self, _id: i32) -> Result<Option<Vacancy>, DatabaseError> {
        Ok(None)
    }
    async fn exists(&self, company: &str, title: &str) -> Result<bool, DatabaseError> {
        let saved = self.saved.lock().unwrap();
        Ok(saved
            .iter()
            .any(|v| v.company == company && v.title == title))
    }
}

#[tokio::test]
async fn test_vacancy_service_process_new() {
    let vacancy = Vacancy {
        id: 0,
        title: "Rust Dev".to_string(),
        company: "RustCorp".to_string(),
        position: "Full-time".to_string(),
        salary: "100k".to_string(),
        location: "Remote".to_string(),
        posted_date: "today".to_string(),
        apply_url: None,
        apply_email: None,
        apply_linkedin: None,
        source: SourceUrl::Ashby,
    };

    let parser = Arc::new(MockParser {
        vacancies: vec![vacancy.clone()],
    });

    let pg_repo = Arc::new(MockRepo {
        saved: Arc::new(Mutex::new(vec![])),
    });
    let redis_repo = Arc::new(MockRepo {
        saved: Arc::new(Mutex::new(vec![])),
    });

    let service = VacancyService::new(
        vec![parser as Arc<dyn VacancyProvider + Send + Sync>],
        pg_repo.clone(),
        redis_repo.clone(),
    );

    let result = service.process_new_vacancies(1).await.unwrap();

    assert_eq!(result.len(), 1);
    assert_eq!(pg_repo.saved.lock().unwrap().len(), 1);
    assert_eq!(redis_repo.saved.lock().unwrap().len(), 1);

    let result_again = service.process_new_vacancies(1).await.unwrap();
    assert_eq!(result_again.len(), 0);
}
