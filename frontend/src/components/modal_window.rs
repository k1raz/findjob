use dioxus::prelude::*;

#[component]
pub fn SettingsModal(is_open: bool, on_close: EventHandler<()>) -> Element {
    if !is_open {
        return rsx! {};
    }

    rsx! {
        div {
            class: "fixed inset-0 w-full h-full bg-black/80 flex items-center justify-center z-[9999]",
            onclick: move |_| on_close.call(()),

            div {
                class: "bg-[#0a0a0a] border border-[#2a2a2a] rounded-xl p-6 w-full max-w-md shadow-2xl relative",
                onclick: move |e| e.stop_propagation(),

                div { class: "flex items-center justify-between mb-6",
                    h2 { class: "text-xl font-medium text-white", "Настройки SMTP" }
                    button {
                        class: "text-gray-400 hover:text-white transition-colors p-1",
                        onclick: move |_| on_close.call(()),
                        svg { width: "24", height: "24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", view_box: "0 0 24 24",
                            line { x1: "18", y1: "6", x2: "6", y2: "18" }
                            line { x1: "6", y1: "6", x2: "18", y2: "18" }
                        }
                    }
                }

                div { class: "space-y-4",
                    div {
                        label { class: "block text-sm text-gray-300 mb-2", "SMTP Сервер" }
                        input {
                            r#type: "text",
                            class: "w-full bg-black border border-[#2a2a2a] rounded-lg px-4 py-2 text-white placeholder-gray-500 focus:outline-none focus:border-[#FF6B00]",
                            placeholder: "smtp.gmail.com"
                        }
                    }
                    div {
                        label { class: "block text-sm text-gray-300 mb-2", "Порт" }
                        input {
                            r#type: "text",
                            class: "w-full bg-black border border-[#2a2a2a] rounded-lg px-4 py-2 text-white placeholder-gray-500 focus:outline-none focus:border-[#FF6B00]",
                            placeholder: "587",
                            value: "587"
                        }
                    }
                    div {
                        label { class: "block text-sm text-gray-300 mb-2", "Email / Логин" }
                        input {
                            r#type: "email",
                            class: "w-full bg-black border border-[#2a2a2a] rounded-lg px-4 py-2 text-white placeholder-gray-500 focus:outline-none focus:border-[#FF6B00]",
                            placeholder: "your-email@example.com"
                        }
                    }
                    div {
                        label { class: "block text-sm text-gray-300 mb-2", "Пароль" }
                        input {
                            r#type: "password",
                            class: "w-full bg-black border border-[#2a2a2a] rounded-lg px-4 py-2 text-white placeholder-gray-500 focus:outline-none focus:border-[#FF6B00]",
                            placeholder: "••••••••",
                            value: "password123"
                        }
                    }
                    div {
                        label { class: "block text-sm text-gray-300 mb-2", "От кого (From Email)" }
                        input {
                            r#type: "email",
                            class: "w-full bg-black border border-[#2a2a2a] rounded-lg px-4 py-2 text-white placeholder-gray-500 focus:outline-none focus:border-[#FF6B00]",
                            placeholder: "sender@example.com"
                        }
                    }
                    div {
                        label { class: "block text-sm text-gray-300 mb-2", "Brave API KEY" }
                        input {
                            r#type: "text",
                            class: "w-full bg-black border border-[#2a2a2a] rounded-lg px-4 py-2 text-white placeholder-gray-500 focus:outline-none focus:border-[#FF6B00]",
                            placeholder: "helloprivet"
                        }
                    }
                }

                div { class: "flex gap-3 mt-6",
                    button {
                        class: "flex-1 px-4 py-2 bg-[#1a1a1a] text-white rounded-lg hover:bg-[#2a2a2a] transition-colors text-sm font-medium",
                        onclick: move |_| on_close.call(()),
                        "Отмена"
                    }
                    button {
                        class: "flex-1 px-4 py-2 bg-[#FF6B00] text-white rounded-lg hover:bg-[#FF7A1A] transition-colors text-sm font-medium",
                        onclick: move |_| on_close.call(()),
                        "Сохранить"
                    }
                }
            }
        }
    }
}
