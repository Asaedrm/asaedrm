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
