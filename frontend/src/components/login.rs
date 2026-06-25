use crate::models::auth::LoginRequest;
use crate::utils::api::api_url;
use dioxus::prelude::*;

#[component]
pub fn Login(is_open: bool, on_login: EventHandler<String>) -> Element {
    if !is_open {
        return rsx! {};
    }

    let mut username = use_signal(|| "".to_string());
    let mut password = use_signal(|| "".to_string());
    let mut error = use_signal(|| None::<String>);
    let mut is_loading = use_signal(|| false);

    let handle_login = move |_| {
        spawn(async move {
            is_loading.set(true);
            error.set(None);

            let client = reqwest::Client::new();
            let res = client
                .post(api_url("/api/login"))
                .json(&LoginRequest {
                    username: username(),
                    password: password(),
                })
                .send()
                .await;

            match res {
                Ok(resp) if resp.status().is_success() => {
                    if let Ok(auth_res) = resp.json::<crate::models::auth::AuthResponse>().await {
                        on_login.call(auth_res.token);
                    } else {
                        error.set(Some("Ошибка парсинга ответа".to_string()));
                    }
                }
                Ok(resp) => {
                    error.set(Some(format!("Ошибка входа: {}", resp.status())));
                }
                Err(e) => {
                    error.set(Some(format!("Ошибка сети: {}", e)));
                }
            }
            is_loading.set(false);
        });
    };

    rsx! {
        div {
            class: "fixed inset-0 w-full h-full bg-black/90 flex items-center justify-center z-[10000] backdrop-blur-sm",

            div {
                class: "bg-[#0a0a0a] border border-[#2a2a2a] rounded-2xl p-10 w-full max-w-md min-h-[500px] flex flex-col justify-center shadow-2xl relative",
                onclick: move |e| e.stop_propagation(),

                div { class: "text-center mb-10",
                    h1 { class: "text-5xl font-extrabold mb-4",
                        span { class: "text-white", "Job apply " }
                        span { class: "text-[#FF6B00]", "CRM" }
                    }
                }

                div {
                    class: "space-y-8",

                    div {
                        label { class: "block text-sm font-medium text-gray-300 mb-3", "Придумай логин" }
                        input {
                            r#type: "text",
                            class: "w-full px-5 py-4 bg-black border border-[#2a2a2a] rounded-xl text-white text-lg focus:outline-none focus:border-[#FF6B00] transition-all placeholder-gray-600",
                            placeholder: "Например: world",
                            value: "{username}",
                            oninput: move |evt| username.set(evt.value()),
                            required: true,
                            autofocus: true,
                        }
                    }

                    div {
                        label { class: "block text-sm font-medium text-gray-300 mb-3", "Пароль" }
                        input {
                            r#type: "password",
                            class: "w-full px-5 py-4 bg-black border border-[#2a2a2a] rounded-xl text-white text-lg focus:outline-none focus:border-[#FF6B00] transition-all placeholder-gray-600",
                            placeholder: "Пароль администратора",
                            value: "{password}",
                            oninput: move |evt| password.set(evt.value()),
                            required: true,
                        }
                    }

                    if let Some(err) = error() {
                        div { class: "p-4 bg-red-500/10 border border-red-500/20 rounded-xl text-red-500 text-sm text-center animate-pulse",
                            "{err}"
                        }
                    }

                    button {
                        r#type: "button",
                        disabled: is_loading(),
                        onclick: handle_login,
                        class: "w-full py-4 bg-[#FF6B00] text-white rounded-xl font-bold text-lg hover:bg-[#FF7A1A] transition-all transform active:scale-[0.98] disabled:opacity-50 disabled:cursor-not-allowed shadow-xl shadow-[#FF6B00]/20",
                        if is_loading() { "Авторизация..." } else { "Войти в систему" }
                    }
                }
            }
        }
    }
}
