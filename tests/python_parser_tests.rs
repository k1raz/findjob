use job_invite_tool::domain::vacancy::VacancyProvider;
use job_invite_tool::infrastructure::python_parser::PythonParser;
use std::fs;
use tempfile::tempdir;

#[tokio::test]
async fn test_python_parser_execution() {
    let dir = tempdir().unwrap();
    let script_path = dir.path().join("test_parser.py");

    let python_code = r#"
import json

def parse_jobs(url, days, proxy):
    jobs = [
        {
            "id": 0,
            "title": "Python Dev",
            "company": "PyCorp",
            "position": "Full-time",
            "salary": "N/A",
            "location": "Remote",
            "posted_date": "now",
            "apply_url": "http://example.com",
            "apply_email": None,
            "apply_linkedin": None,
            "source": "LinkedIn"
        }
    ]
    return json.dumps(jobs)
"#;
    fs::write(&script_path, python_code).unwrap();

    let parser = PythonParser::new(script_path.to_str().unwrap(), "test_parser", "parse_jobs");

    let vacancies = parser
        .parse("http://test.com", 30)
        .await
        .expect("Python parser failed");

    assert_eq!(vacancies.len(), 1);
    assert_eq!(vacancies[0].company, "PyCorp");
}
