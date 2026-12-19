use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use pulldown_cmark::{Parser, html};

struct Post {
    slug: &'static str,
    title: &'static str,
    topic: &'static str,
    summary: &'static str,
    markdown: &'static str,
}

const POSTS: &[Post] = &[
    Post {
        slug: "rutas-leptos-con-nginx",
        title: "Cómo recargar una ruta de Leptos detrás de Nginx",
        topic: "Leptos · Despliegue",
        summary: "Qué revisar cuando un enlace funciona dentro de la aplicación, pero al abrirlo en otra pestaña aparece un 404.",
        markdown: include_str!("../content/blog/rutas-leptos-con-nginx.md"),
    },
    Post {
        slug: "cliente-compartido-web-movil",
        title: "Un cliente de catálogo para web y móvil",
        topic: "TypeScript · Arquitectura",
        summary: "Cómo probar el mismo catálogo con datos de demo y con una API sin duplicar la lógica en cada pantalla.",
        markdown: include_str!("../content/blog/cliente-compartido-web-movil.md"),
    },
];

#[component]
pub fn Blog() -> impl IntoView {
    view! {
        <header class="intro">
            <h1>"Blog"</h1>
            <p class="lead">"Notas sobre cómo construí este portafolio y las aplicaciones que aparecen en él."</p>
        </header>
        <div class="entries">
            {POSTS.iter().map(|post| view! {
                <article>
                    <p class="topic">{post.topic}</p>
                    <div>
                        <h2><a href=format!("/blog/{}", post.slug)>{post.title}</a></h2>
                        <p>{post.summary}</p>
                    </div>
                </article>
            }).collect_view()}
        </div>
    }
}

#[component]
pub fn Article() -> impl IntoView {
    let params = use_params_map();
    move || {
        let slug = params.read().get("slug");
        let Some(post) = POSTS.iter().find(|p| Some(p.slug) == slug.as_deref()) else {
            return view! { <crate::NotFound/> }.into_any();
        };
        let mut body = String::new();
        html::push_html(&mut body, Parser::new(post.markdown));
        view! {
            <article class="reading"><a href="/blog">"Todos los artículos"</a>
                <header><p class="topic">{post.topic}</p><h1>{post.title}</h1><p class="lead">{post.summary}</p></header>
                <div class="prose" inner_html=body></div>
            </article>
        }.into_any()
    }
}
