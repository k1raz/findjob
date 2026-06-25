use crate::domain::vacancy::{Vacancy, VacancyProvider};
use crate::errors::ParserError;
use crate::infrastructure::http::http_builder::HttpBuilder;
use crate::infrastructure::python_parser::PythonParser;
use async_trait::async_trait;

pub struct RustJobsParser {
    engine: PythonParser,
}

impl RustJobsParser {
    pub fn new(builder: HttpBuilder) -> Self {
        Self {
            engine: PythonParser::new_with_builder(
                builder,
                "src/infrastructure/scripts/rust_jobs_parser.py",
                "rust_jobs_parser",
                "parse_jobs_json",
            ),
        }
    }
}

#[async_trait]
impl VacancyProvider for RustJobsParser {
    async fn parse(&self, url: &str, days: i32) -> Result<Vec<Vacancy>, ParserError> {
        self.engine.parse(url, days).await
    }
}
