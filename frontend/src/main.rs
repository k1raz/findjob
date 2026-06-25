use dioxus::prelude::*;

mod components;
mod models;
mod utils;

use components::login::Login;
use components::modal_window::SettingsModal;
use components::particles::Particles;
use components::vacancy_card::VacancyCard;
use models::vacancy::Vacancy;
use utils::api::{api_url, clear_auth_token, load_auth_token, save_auth_token};

fn main() {
    dioxus_logger::init(tracing::Level::INFO).expect("failed to init logger");
    launch(App);
}

const TAILWIND_CSS: Asset = asset!("assets/tailwind.css");
const PARTICLES_JS: &str = "https://cdn.jsdelivr.net/npm/particles.js@2.0.0/particles.min.js";

#[component]
fn App() -> Element {
    let mut auth_token = use_signal(load_auth_token);
    let mut show_settings = use_signal(|| false);
    let mut sort_order = use_signal(|| "newest");
    let mut work_format_filter = use_signal(|| "all");
    let mut vacancy_error = use_signal(|| None::<String>);

    let mut vacancies_resource = use_resource(move || async move {
        let token = auth_token()?;
        vacancy_error.set(None);

        let client = reqwest::Client::new();
        let res = match client
            .get(api_url("/api/vacancies"))
            .bearer_auth(token)
            .send()
            .await
        {
            Ok(res) => res,
            Err(e) => {
                vacancy_error.set(Some(format!("Ошибка загрузки вакансий: {e}")));
                return None;
            }
        };

        if res.status().is_success() {
            match res.json::<Vec<Vacancy>>().await {
                Ok(vacancies) => Some(vacancies),
                Err(e) => {
                    vacancy_error.set(Some(format!("Ошибка чтения ответа API: {e}")));
                    None
                }
            }
        } else if res.status() == reqwest::StatusCode::UNAUTHORIZED {
            clear_auth_token();
            auth_token.set(None);
            vacancy_error.set(Some("Сессия истекла. Войдите снова.".to_string()));
            None
        } else {
            vacancy_error.set(Some(format!("API вернул статус {}", res.status())));
            None
        }
    });

    let vacancies = match vacancies_resource.value()() {
        Some(Some(v)) => v.clone(),
        _ => vec![],
    };

    let mut sorted_vacancies = vacancies
        .into_iter()
        .filter(|vacancy| match work_format_filter() {
            "remote" => vacancy.location.to_lowercase().contains("remote"),
            "office" => !vacancy.location.to_lowercase().contains("remote"),
            _ => true,
        })
        .collect::<Vec<_>>();

    if sort_order() == "newest" {
        sorted_vacancies.sort_by(|a, b| b.id.cmp(&a.id));
    } else {
        sorted_vacancies.sort_by(|a, b| a.id.cmp(&b.id));
    }

    rsx! {
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        document::Script { src: PARTICLES_JS }

        div { class: "min-h-screen bg-black text-white font-sans relative",
            Particles {}

            // Основной контент
            div {
                class: if auth_token().is_none() { "container mx-auto px-4 py-8 relative z-10 blur-md pointer-events-none" } else { "container mx-auto px-4 py-8 relative z-10" },

                div { class: "flex items-start justify-between mb-12",
                    div { class: "flex-1 text-center",
                        h1 { class: "text-6xl mb-4 leading-tight font-extrabold",
                            span { class: "text-white", "Job apply " }
                            span { class: "text-[#FF6B00]", "CRM" }
                        }
                    }
                    div { class: "flex gap-2",
                        button {
                            class: "p-3 bg-[#0a0a0a] border border-[#2a2a2a] rounded-lg hover:border-red-500 transition-all hover:bg-[#1a1a1a]",
                            title: "Logout",
                            onclick: move |_| {
                                clear_auth_token();
                                auth_token.set(None);
                            },
                            svg {
                                width: "24", height: "24", class: "text-gray-400 hover:text-red-500",
                                fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                view_box: "0 0 24 24",
                                path { d: "M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4" }
                                polyline { points: "16 17 21 12 16 7" }
                                line { x1: "21", y1: "12", x2: "9", y2: "12" }
                            }
                        }
                        button {
                            class: "p-3 bg-[#0a0a0a] border border-[#2a2a2a] rounded-lg hover:border-[#FF6B00] transition-all hover:bg-[#1a1a1a]",
                            title: "Settings",
                            onclick: move |_| show_settings.set(true),
                            svg {
                                width: "24", height: "24", class: "text-gray-400 hover:text-[#FF6B00]",
                                fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                view_box: "0 0 24 24",
                                path { d: "M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" }
                                circle { cx: "12", cy: "12", r: "3" }
                            }
                        }
                    }
                }

                div { class: "max-w-7xl mx-auto",
                    if auth_token().is_some() {
                        div { class: "flex flex-col gap-3 mb-4 md:flex-row md:items-center md:justify-between",
                            p { class: "text-gray-400 text-sm", "Найдено вакансий: {sorted_vacancies.len()}" }
                            div { class: "flex flex-wrap gap-2",
                                div { class: "flex gap-1 rounded-xl border border-[#2a2a2a] bg-[#0a0a0a] p-1",
                                    button {
                                        class: if work_format_filter() == "all" { "flex h-10 w-12 items-center justify-center rounded-lg bg-[#FF6B00] text-white transition-colors" } else { "flex h-10 w-12 items-center justify-center rounded-lg bg-transparent text-gray-300 hover:text-white hover:bg-[#1a1a1a] transition-colors" },
                                        title: "Все",
                                        onclick: move |_| work_format_filter.set("all"),
                                        svg {
                                            width: "20", height: "20", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                            view_box: "0 0 24 24",
                                            rect { x: "3", y: "3", width: "7", height: "7", rx: "1" }
                                            rect { x: "14", y: "3", width: "7", height: "7", rx: "1" }
                                            rect { x: "14", y: "14", width: "7", height: "7", rx: "1" }
                                            rect { x: "3", y: "14", width: "7", height: "7", rx: "1" }
                                        }
                                    }
                                    button {
                                        class: if work_format_filter() == "remote" { "flex h-10 w-12 items-center justify-center rounded-lg bg-[#FF6B00] text-white transition-colors" } else { "flex h-10 w-12 items-center justify-center rounded-lg bg-transparent text-gray-300 hover:text-white hover:bg-[#1a1a1a] transition-colors" },
                                        title: "Удаленка",
                                        onclick: move |_| work_format_filter.set("remote"),
                                        svg {
                                            width: "20", height: "20", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                            view_box: "0 0 24 24",
                                            circle { cx: "12", cy: "12", r: "3" }
                                            circle { cx: "12", cy: "12", r: "8" }
                                            path { d: "M12 2v2" }
                                            path { d: "M12 20v2" }
                                            path { d: "M2 12h2" }
                                            path { d: "M20 12h2" }
                                        }
                                    }
                                    button {
                                        class: if work_format_filter() == "office" { "flex h-10 w-12 items-center justify-center rounded-lg bg-[#FF6B00] text-white transition-colors" } else { "flex h-10 w-12 items-center justify-center rounded-lg bg-transparent text-gray-300 hover:text-white hover:bg-[#1a1a1a] transition-colors" },
                                        title: "Офис",
                                        onclick: move |_| work_format_filter.set("office"),
                                        svg {
                                            width: "20", height: "20", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                            view_box: "0 0 24 24",
                                            rect { x: "4", y: "2", width: "16", height: "20", rx: "2" }
                                            path { d: "M9 22v-4h6v4" }
                                            path { d: "M8 6h.01" }
                                            path { d: "M16 6h.01" }
                                            path { d: "M8 10h.01" }
                                            path { d: "M16 10h.01" }
                                            path { d: "M8 14h.01" }
                                            path { d: "M16 14h.01" }
                                        }
                                    }
                                }
                                button {
                                    class: "flex items-center gap-2 px-4 py-2 bg-[#0a0a0a] border border-[#2a2a2a] rounded-lg hover:border-[#FF6B00] transition-all text-gray-300 hover:text-white",
                                    onclick: move |_| vacancies_resource.restart(),
                                    svg {
                                        width: "16", height: "16", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                        view_box: "0 0 24 24",
                                        path { d: "M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8" }
                                        path { d: "M21 3v5h-5" }
                                        path { d: "M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16" }
                                        path { d: "M3 21v-5h5" }
                                    }
                                    span { class: "text-sm", "Обновить" }
                                }
                                button {
                                    class: "flex items-center gap-2 px-4 py-2 bg-[#0a0a0a] border border-[#2a2a2a] rounded-lg hover:border-[#FF6B00] transition-all text-gray-300 hover:text-white",
                                    onclick: move |_| {
                                        if sort_order() == "newest" {
                                            sort_order.set("oldest");
                                        } else {
                                            sort_order.set("newest");
                                        }
                                    },
                                    svg {
                                        width: "16", height: "16", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                        view_box: "0 0 24 24",
                                        path { d: "m21 16-4 4-4-4" }
                                        path { d: "M17 20V4" }
                                        path { d: "m3 8 4-4 4 4" }
                                        path { d: "M7 4v16" }
                                    }
                                    span { class: "text-sm",
                                        if sort_order() == "newest" { "Сначала новые" } else { "Сначала старые" }
                                    }
                                }
                            }
                        }
                    }

                    if let Some(err) = vacancy_error() {
                        div { class: "mb-4 rounded-lg border border-red-500/30 bg-red-500/10 px-4 py-3 text-sm text-red-300",
                            "{err}"
                        }
                    }

                    if vacancies_resource.value()().is_none() && auth_token().is_some() {
                        div { class: "flex justify-center py-20",
                            div { class: "animate-spin rounded-full h-12 w-12 border-t-2 border-b-2 border-[#FF6B00]" }
                        }
                    } else {
                        div { class: "grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4",
                            for v in sorted_vacancies {
                                VacancyCard { vacancy: v }
                            }
                        }
                    }
                }
            }

            Login {
                is_open: auth_token().is_none(),
                on_login: move |token: String| {
                    save_auth_token(&token);
                    auth_token.set(Some(token));
                    vacancies_resource.restart();
                }
            }

            SettingsModal {
                is_open: show_settings(),
                on_close: move |_| show_settings.set(false)
            }
        }
    }
}
