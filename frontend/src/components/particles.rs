use dioxus::prelude::*;
use crate::utils::particles::init_particles;

#[component]
pub fn Particles() -> Element {
    use_effect(move || {
        init_particles();
    });

    rsx! {
        div { 
            id: "particles-js",
            class: "fixed inset-0 pointer-events-none z-0",
        }
    }
}
