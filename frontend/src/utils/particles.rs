use dioxus::prelude::*;
use crate::utils::config::PARTICLES_CONFIG;

pub fn init_particles() {
    let script = format!(
        r#"
        (function() {{
            function tryInit() {{
                const el = document.getElementById('particles-js');
                if (window.particlesJS && el) {{
                    window.particlesJS('particles-js', {});
                    console.log('Particles initialized');
                }} else {{
                    if (!window.particlesJS) console.log('Waiting for particlesJS script...');
                    if (!el) console.log('Waiting for #particles-js element...');
                    setTimeout(tryInit, 200);
                }}
            }}
            tryInit();
        }})();
        "#,
        PARTICLES_CONFIG
    );
    
    let _ = document::eval(&script);
}
