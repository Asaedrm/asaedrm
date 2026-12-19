use crate::EMAIL;
use crate::components::{latency::Latency, skill_badge::SkillBadge};
use leptos::prelude::*;

#[component]
fn Intro() -> impl IntoView {
    view! {
        <header class="intro home-intro">
            <div class="hero-copy">
                <h1>"Asaed Reyes"</h1>
                <p class="role">"Senior Frontend Engineer"</p>
                <p class="lead">
                    "Llevo más de cuatro años creando microfrontends y bibliotecas de componentes para productos financieros. También desarrollo servicios en Rust y uso "
                    <a href="#desarrollo-ia">"agentes de IA"</a>" para probarlos."
                </p>
                <div class="contact">
                    <a class="action" href=EMAIL>
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
                            <rect x="2" y="4" width="20" height="16" rx="3" />
                            <path d="M3 6L12 13L21 6" />
                        </svg>
                        "Escríbeme"
                    </a>
                    <span>"Disponible para nuevos proyectos"</span>
                </div>
            </div>
            <div class="street" inner_html=include_str!("illustrations/calle.svg")></div>
        </header>
    }
}

#[component]
fn PilotLink(href: &'static str, label: &'static str, access: &'static str) -> impl IntoView {
    view! {
        <div class="project-note">
            <a href=href target="_blank" rel="noopener noreferrer">
                {label}
                <svg width="18" height="18" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
                    <path d="M4 16L16 4M5 4H16V15"/>
                </svg>
            </a>
            <small>{access}</small>
        </div>
    }
}

#[component]
fn Projects() -> impl IntoView {
    view! {
        <section class="section projects" id="proyectos" aria-labelledby="projects-title">
            <h2 id="projects-title">"Proyectos recientes"</h2>
            <div class="pilots">
                <article id="medora">
                    <h3>
                        <svg viewBox="-4 -4 39 39" aria-hidden="true">
                            {leptos::svg::r#use().attr("href", "#medora-logo").attr("transform", "rotate(-8 15 15)")}
                        </svg>
                        "Medora"
                    </h3>
                    <p>"Una agenda para clínicas y consultorios. Recepción registra pacientes y asigna citas por médico. Si dos personas eligen el mismo horario, solo se confirma una reserva."</p>
                    <p class="stack">"Angular, Rust y PostgreSQL"</p>
                    <PilotLink
                        href="https://medora-pruebas.asaedrm.com/login"
                        label="Probar Medora"
                        access="Requiere una cuenta de prueba"
                    />
                </article>
                <article id="ventu">
                    <h3>
                        <svg viewBox="0 0 40 40" aria-hidden="true">
                            {leptos::svg::r#use().attr("href", "#ventu-logo")}
                        </svg>
                        "Ventu"
                    </h3>
                    <p>"Tienda web y móvil con un panel de pedidos. Las dos aplicaciones comparten un cliente de TypeScript. Con una cuenta de prueba puedes simular un pago y cancelar la compra."</p>
                    <p class="stack">"Next.js, Expo y TypeScript"</p>
                    <PilotLink
                        href="https://ventu-pruebas.asaedrm.com/catalogo"
                        label="Ver catálogo de Ventu"
                        access="Sin iniciar sesión"
                    />
                </article>
            </div>
            <article class="forge" id="forge">
                <div>
                    <h3>"Forge Core"</h3>
                    <p>"Construí las API de Medora y Ventu con las mismas bibliotecas de Rust. Cada aplicación gestiona sus propios datos. La herramienta de línea de comandos permite crear módulos y probar actualizaciones en una copia del proyecto."</p>
                    <p>"Durante la validación de Forge 0.9, las dos API procesaron "<strong>"72 000 solicitudes sin errores"</strong>" en una prueba local de 30 minutos."</p>
                    <p class="stack">"Rust, Axum y PostgreSQL"</p>
                </div>
                <Latency/>
            </article>
        </section>
    }
}

#[component]
fn Experience() -> impl IntoView {
    view! {
        <section class="section experience" id="experiencia" aria-labelledby="experience-title">
            <h2 id="experience-title">"Experiencia"</h2>
            <article>
                <header>
                    <h3>"Kubo Financiero"</h3>
                    <p>"Desde 2022"</p>
                </header>
                <ul>
                    <li>"Lidero el desarrollo de una biblioteca de componentes de React y Tailwind que distribuimos con Module Federation."</li>
                    <li>"Migré los flujos de inversiones, créditos y transferencias a una arquitectura de microfrontends."</li>
                    <li>"Implementé un proceso de alta por etapas con validación en tiempo real."</li>
                </ul>
            </article>
            <article id="desarrollo-ia">
                <header>
                    <h3>"Desarrollo con IA"</h3>
                    <p>"Agentes de código con Codex"</p>
                </header>
                <ul>
                    <li>"En Forge usé Codex para implementar la firma de webhooks y verificar el origen de cada aviso."</li>
                    <li>"En Medora preparé una prueba de concurrencia para comprobar qué sucede cuando dos personas reservan la misma cita."</li>
                    <li>"En Ventu automaticé las pruebas de compra y recuperación de contraseña en Android."</li>
                </ul>
            </article>
        </section>
    }
}

#[component]
pub fn Portfolio() -> impl IntoView {
    // Al volver del blog, el router busca el ancla antes de montar estas secciones.
    let hash = leptos_router::hooks::use_location().hash.get_untracked();
    if !hash.is_empty() {
        request_animation_frame(move || {
            if let Some(target) = document().get_element_by_id(hash.trim_start_matches('#')) {
                target.scroll_into_view();
            }
        });
    }

    view! {
        <Intro/>
        <Projects/>
        <Experience/>
        <section class="section technologies">
            <h2>"Tecnologías"</h2>
            <div class="skills">
                {["React", "Next.js", "TS", "Tailwind", "Leptos", "NestJS", "AWS", "Git"]
                    .into_iter().map(|name| view! { <SkillBadge name=name/> }).collect_view()}
            </div>
        </section>
    }
}
