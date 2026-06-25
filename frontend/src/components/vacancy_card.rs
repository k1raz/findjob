use crate::models::vacancy::{SourceUrl, Vacancy};
use crate::utils::api::{load_responded_vacancy_ids, save_responded_vacancy_id};
use dioxus::prelude::*;

#[component]
pub fn VacancyCard(vacancy: Vacancy) -> Element {
    let source_label = match &vacancy.source {
        SourceUrl::LinkedIn => "linkedin",
        SourceUrl::ReadyToTouch => "readytotouch",
        SourceUrl::Ashby => "ashby",
        SourceUrl::RustJobs => "rustjobs",
    };

    let apply_url = vacancy
        .apply_url
        .clone()
        .or_else(|| vacancy.apply_linkedin.clone())
        .unwrap_or_default();
    let vacancy_id = vacancy.id;
    let is_value_visible = |value: &str| {
        let trimmed = value.trim();
        !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("n/a")
    };
    let mut has_responded = use_signal(move || load_responded_vacancy_ids().contains(&vacancy_id));

    rsx! {
        div { class: "bg-[#0a0a0a] border border-[#2a2a2a] rounded-xl p-5 hover:border-[#FF6B00] transition-all flex flex-col h-full",
            div { class: "flex gap-2 mb-3 flex-wrap",
                if is_value_visible(&vacancy.location) && vacancy.location.to_lowercase().contains("remote") {
                    span { class: "px-2 py-1 text-xs font-medium rounded-full bg-[#FF6B00]/20 text-[#FF6B00] border border-[#FF6B00]/30",
                        "REMOTE"
                    }
                }
                span { class: "px-2 py-1 text-xs font-medium rounded-full bg-[#FF6B00]/10 text-[#FFB380] border border-[#FF6B00]/20",
                    "VERIFIED"
                }
            }

            h3 { class: "text-base font-medium text-white mb-3 line-clamp-2 min-h-[3rem]", "{vacancy.title}" }

            div { class: "space-y-2 text-xs text-gray-400 mb-4 flex-1",
                if is_value_visible(&vacancy.company) {
                    div { class: "flex items-center gap-1.5",
                        svg { width: "14", height: "14", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", view_box: "0 0 24 24",
                            rect { x: "4", y: "2", width: "16", height: "20", rx: "2", ry: "2" }
                            path { d: "M9 22v-4h6v4" }
                            path { d: "M8 6h.01" }
                            path { d: "M16 6h.01" }
                            path { d: "M12 6h.01" }
                            path { d: "M12 10h.01" }
                            path { d: "M12 14h.01" }
                            path { d: "M16 10h.01" }
                            path { d: "M16 14h.01" }
                            path { d: "M8 10h.01" }
                            path { d: "M8 14h.01" }
                        }
                        span { class: "truncate", "{vacancy.company}" }
                    }
                }
                if is_value_visible(&vacancy.salary) {
                    div { class: "flex items-center gap-1.5",
                        svg { width: "14", height: "14", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", view_box: "0 0 24 24",
                            line { x1: "12", y1: "1", x2: "12", y2: "23" }
                            path { d: "M17 5H9.5a3.5 3.5 0 0 0 0 7h5a3.5 3.5 0 0 1 0 7H6" }
                        }
                        span { class: "truncate", "{vacancy.salary}" }
                    }
                }
                if is_value_visible(&vacancy.location) {
                    div { class: "flex items-center gap-1.5",
                        svg { width: "14", height: "14", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", view_box: "0 0 24 24",
                            path { d: "M20 10c0 6-8 12-8 12s-8-6-8-12a8 8 0 0 1 16 0Z" }
                            circle { cx: "12", cy: "10", r: "3" }
                        }
                        span { class: "truncate", "{vacancy.location}" }
                    }
                }
                if is_value_visible(&vacancy.posted_date) {
                    div { class: "flex items-center gap-1.5",
                        svg { width: "14", height: "14", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", view_box: "0 0 24 24",
                            circle { cx: "12", cy: "12", r: "10" }
                            polyline { points: "12 6 12 12 16 14" }
                        }
                        span { "{vacancy.posted_date}" }
                    }
                }
            }

            div { class: "flex flex-col gap-2 mt-auto",
                if let Some(email) = vacancy.apply_email {
                    button {
                        class: "w-full block min-h-14 px-6 py-4 bg-[#FF6B00] text-white rounded-xl hover:bg-[#FF7A1A] transition-colors text-base font-bold text-center outline-none focus:outline-none focus:ring-0 focus-visible:outline-none",
                        onclick: move |_| {
                            log::info!("Sending email to {email}");
                        },
                        "Send Email"
                    }
                } else if !apply_url.is_empty() && has_responded() {
                    a {
                        class: "w-full block min-h-14 px-6 py-4 bg-[#6b7280] text-white/90 rounded-xl hover:bg-[#7b8492] transition-colors text-base font-bold text-center opacity-90 outline-none focus:outline-none focus:ring-0 focus-visible:outline-none",
                        href: "{apply_url}",
                        target: "_blank",
                        onclick: move |_| {
                            save_responded_vacancy_id(vacancy_id);
                            has_responded.set(true);
                        },
                        "Apply Now"
                    }
                } else if !apply_url.is_empty() {
                    a {
                        class: "w-full block min-h-14 px-6 py-4 bg-[#FF6B00] text-white rounded-xl hover:bg-[#FF7A1A] transition-colors text-base font-bold text-center outline-none focus:outline-none focus:ring-0 focus-visible:outline-none",
                        href: "{apply_url}",
                        target: "_blank",
                        onclick: move |_| {
                            save_responded_vacancy_id(vacancy_id);
                            has_responded.set(true);
                        },
                        "Apply Now"
                    }
                }
                span { class: "text-xs text-gray-500 text-center",
                    "via {source_label}"
                }
            }
        }
    }
}
