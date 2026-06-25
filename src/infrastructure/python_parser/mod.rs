use crate::domain::vacancy::{Vacancy, VacancyProvider};
use crate::errors::ParserError;
use crate::infrastructure::http::http_builder::HttpBuilder;
use async_trait::async_trait;
use pyo3::prelude::{PyAnyMethods, PyModule};
use pyo3::{PyErr, PyResult, Python};
use std::ffi::CString;
use std::path::{Path, PathBuf};
use std::{env, fs};

pub struct PythonParser {
    script_path: String,
    module_name: String,
    function_name: String,
    builder: Option<HttpBuilder>,
}

impl PythonParser {
    pub fn new(script_path: &str, module_name: &str, function_name: &str) -> Self {
        setup_python_env();
        Self {
            script_path: script_path.to_string(),
            module_name: module_name.to_string(),
            function_name: function_name.to_string(),
            builder: None,
        }
    }

    pub fn new_with_builder(
        builder: HttpBuilder,
        script_path: &str,
        module_name: &str,
        function_name: &str,
    ) -> Self {
        setup_python_env();
        Self {
            script_path: script_path.to_string(),
            module_name: module_name.to_string(),
            function_name: function_name.to_string(),
            builder: Some(builder),
        }
    }
}

#[async_trait]
impl VacancyProvider for PythonParser {
    async fn parse(&self, url: &str, days: i32) -> Result<Vec<Vacancy>, ParserError> {
        let script_content = fs::read_to_string(&self.script_path)
            .map_err(|e| ParserError::ParseError(e.to_string()))?;

        let c_content =
            CString::new(script_content).map_err(|e| ParserError::ParseError(e.to_string()))?;
        let c_filename = CString::new(format!("{}.py", self.module_name))
            .map_err(|e| ParserError::ParseError(e.to_string()))?;
        let c_module_name = CString::new(self.module_name.as_str())
            .map_err(|e| ParserError::ParseError(e.to_string()))?;

        let url = url.to_string();
        let function_name = self.function_name.clone();

        let proxy_url = self
            .builder
            .as_ref()
            .and_then(|b| b.proxies.first())
            .map(|p| {
                if p.split(':').count() > 3 && !p.contains('@') {
                    if let Some((scheme, rest)) = p.split_once("://") {
                        let parts: Vec<&str> = rest.split(':').collect();
                        if parts.len() == 4 {
                            let host = parts[0];
                            let port = parts[1];
                            let user = parts[2];
                            let pass = parts[3];
                            return format!("{}://{}:{}@{}:{}", scheme, user, pass, host, port);
                        }
                    }
                }
                p.clone()
            });

        tokio::task::spawn_blocking(move || {
            Python::with_gil(|py| -> PyResult<Vec<Vacancy>> {
                let module = PyModule::from_code(
                    py,
                    c_content.as_c_str(),
                    c_filename.as_c_str(),
                    c_module_name.as_c_str(),
                )?;
                let func = module.getattr(function_name.as_str())?;

                let args = (url, days, proxy_url);
                let result_value = func.call1(args);

                match result_value {
                    Ok(res) => {
                        let result: String = res.extract()?;
                        let vacancies: Vec<Vacancy> =
                            serde_json::from_str(&result).map_err(|e| {
                                PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(format!(
                                    "Serde error: {}. Raw result: {}",
                                    e, result
                                ))
                            })?;
                        Ok(vacancies)
                    }
                    Err(e) => {
                        log::error!("Python function call failed: {:?}", e);
                        Err(e)
                    }
                }
            })
            .map_err(|e| ParserError::ParseError(format!("Python error: {:?}", e)))
        })
        .await
        .map_err(|e| ParserError::ParseError(format!("Blocking task failed: {}", e)))?
    }
}

pub fn setup_python_env() {
    let mut paths = Vec::new();

    if let Some(path) = option_env!("DETECTED_PYTHONPATH") {
        paths.push(PathBuf::from(path));
    }

    if let Some(venv) = option_env!("BUILD_VIRTUAL_ENV") {
        if let Some(path) = find_site_packages(Path::new(venv).join("lib")) {
            paths.push(path);
        }
    }

    if let Ok(venv) = env::var("VIRTUAL_ENV") {
        if let Some(path) = find_site_packages(Path::new(&venv).join("lib")) {
            paths.push(path);
        }
    }

    let current_dir = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if let Some(path) = find_site_packages(current_dir.join(".venv/lib")) {
        paths.push(path);
    }
    if let Some(path) = find_site_packages(current_dir.join("venv/lib")) {
        paths.push(path);
    }

    if !paths.is_empty() {
        paths.sort();
        paths.dedup();

        let current_pythonpath = env::var("PYTHONPATH").unwrap_or_default();
        let mut new_paths = paths
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect::<Vec<_>>();

        if !current_pythonpath.is_empty() {
            new_paths.push(current_pythonpath);
        }

        let combined = new_paths.join(":");
        unsafe {
            env::set_var("PYTHONPATH", combined);
        }
    }
}

pub fn find_site_packages(lib_dir: PathBuf) -> Option<PathBuf> {
    if !lib_dir.exists() {
        return None;
    }

    if let Ok(entries) = lib_dir.read_dir() {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir()
                && path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("python")
            {
                let site_packages = path.join("site-packages");
                if site_packages.exists() {
                    return Some(site_packages);
                }
            }
        }
    }
    None
}
