const API_BASE_URL: &str = match option_env!("API_BASE_URL") {
    Some(url) => url,
    None => "",
};

pub fn api_url(path: &str) -> String {
    let path = if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/{path}")
    };

    if API_BASE_URL.is_empty() {
        web_sys::window()
            .and_then(|window| window.location().origin().ok())
            .map(|origin| format!("{origin}{path}"))
            .unwrap_or(path)
    } else {
        format!("{}{}", API_BASE_URL.trim_end_matches('/'), path)
    }
}

pub fn load_auth_token() -> Option<String> {
    storage().and_then(|s| s.get_item("auth_token").ok().flatten())
}

pub fn save_auth_token(token: &str) {
    if let Some(storage) = storage() {
        let _ = storage.set_item("auth_token", token);
    }
}

pub fn clear_auth_token() {
    if let Some(storage) = storage() {
        let _ = storage.remove_item("auth_token");
    }
}

pub fn load_responded_vacancy_ids() -> Vec<i32> {
    storage()
        .and_then(|s| s.get_item("responded_vacancy_ids").ok().flatten())
        .and_then(|ids| serde_json::from_str::<Vec<i32>>(&ids).ok())
        .unwrap_or_default()
}

pub fn save_responded_vacancy_id(vacancy_id: i32) {
    let Some(storage) = storage() else {
        return;
    };

    let mut ids = load_responded_vacancy_ids();
    if ids.contains(&vacancy_id) {
        return;
    }

    ids.push(vacancy_id);
    if let Ok(value) = serde_json::to_string(&ids) {
        let _ = storage.set_item("responded_vacancy_ids", &value);
    }
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
}
