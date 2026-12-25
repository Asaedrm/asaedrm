mod blog;
mod components;
mod data;
mod portfolio;

use blog::{Article, Blog};
use leptos::mount::mount_to_body;
use leptos::prelude::*;
use leptos_router::{components::*, path};
use portfolio::Portfolio;

const EMAIL: &str = "mailto:asaedreyesmedina@gmail.com";
const GITHUB: &str = "https://github.com/Asaedrm";
const LINKEDIN: &str = "https://www.linkedin.com/in/asaed-reyes-medina/";

#[component]
fn ThemeToggle() -> impl IntoView {
    let root = document()
        .document_element()
        .expect("Falta el elemento html");
    let (dark, set_dark) = signal(root.get_attribute("data-theme").as_deref() != Some("light"));
    let label = move || {
        if dark.get() {
            "Cambiar a tema claro"
        } else {
            "Cambiar a tema oscuro"
        }
    };
    let switch_theme = move |_| {
        let next_dark = !dark.get_untracked();
        let theme = if next_dark { "dark" } else { "light" };
        if root.set_attribute("data-theme", theme).is_ok() {
            set_dark.set(next_dark);
            if let Ok(Some(storage)) = window().local_storage() {
                let _ = storage.set_item("asaedrm-theme", theme);
            }
        }
    };

    view! {
        <button class="theme-toggle" type="button" aria-label=label title=label on:click=switch_theme>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"
                stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <g class="theme-sun">
                    <circle cx="12" cy="12" r="4.5"/>
                    <path d="M12 2v2M12 20v2M2 12h2M20 12h2M5 5l1.5 1.5M17.5 17.5 19 19M5 19l1.5-1.5M17.5 6.5 19 5"/>
                </g>
                <path class="theme-moon" d="M20.8 14A9 9 0 0 1 10 3.2 9 9 0 1 0 20.8 14Z"/>
            </svg>
        </button>
    }
}

#[component]
fn Navigation() -> impl IntoView {
    view! {
        <nav class="navigation" aria-label="Navegación principal">
            <a class="brand" href="/" aria-label="Asaed Reyes, inicio">"ar"<span>"."</span></a>
            <div class="pages">
                <a href="/#proyectos">"Proyectos"</a>
                <a href="/#experiencia">"Experiencia"</a>
                <A href="/blog">"Blog"</A>
            </div>
            <div class="networks">
                <a href=GITHUB aria-label="GitHub" title="GitHub">
                    <i class="devicon-github-original" aria-hidden="true"></i>
                </a>
                <a href=LINKEDIN aria-label="LinkedIn" title="LinkedIn">
                    <i class="devicon-linkedin-plain" aria-hidden="true"></i>
                </a>
            </div>
            <ThemeToggle/>
        </nav>
    }
}

#[component]
fn NotFound() -> impl IntoView {
    document().set_title("Página no encontrada | Asaed Reyes");
    view! { <section class="intro"><h1>"Página no encontrada"</h1><a class="text-link" href="/blog">"Volver al blog"</a></section> }
}

#[component]
fn App() -> impl IntoView {
    view! {
        <Router>
            <div class="shell">
                <Navigation/>
                <main><Routes fallback=NotFound>
                    <Route path=path!("") view=Portfolio/>
                    <Route path=path!("/blog") view=Blog/>
                    <Route path=path!("/blog/:slug") view=Article/>
                </Routes></main>
                <footer class="footer-links">
                    <div>
                        <strong>"Asaed Reyes"</strong>
                        <a href=EMAIL>"asaedreyesmedina@gmail.com"</a>
                    </div>
                    <a href="/">"Portafolio"</a>
                    <a href="/blog">"Blog"</a>
                    <a href=GITHUB>"GitHub"</a>
                    <a href=LINKEDIN>"LinkedIn"</a>
                </footer>
            </div>
        </Router>
    }
}

fn main() {
    mount_to_body(App);
}
