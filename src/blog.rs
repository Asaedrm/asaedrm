use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, html};
use wasm_bindgen_futures::JsFuture;

struct Post {
    slug: &'static str,
    title: &'static str,
    topic: &'static str,
    summary: &'static str,
    markdown: &'static str,
}

const POSTS: &[Post] = &[
    Post {
        slug: "unreal-engine-navegador",
        title: "Cómo llevar una demo de Unreal Engine 5.9 al navegador",
        topic: "Unreal Engine · WebGPU",
        summary: "Prepara un nivel para WebAssembly, ábrelo en Chrome y mide cuánto tarda el jugador en dar el primer salto.",
        markdown: include_str!("../content/blog/unreal-engine-navegador.md"),
    },
    Post {
        slug: "unreal-python-actores",
        title: "Cuenta los actores de un nivel de Unreal con Python",
        topic: "Unreal Engine · Python",
        summary: "Genera un inventario por clase desde el editor y descubre por qué una lámpara dentro de un Blueprint puede pasar inadvertida.",
        markdown: include_str!("../content/blog/unreal-python-actores.md"),
    },
    Post {
        slug: "godot-luz-de-ventana",
        title: "Cómo simular la luz de una ventana en Godot 4.7",
        topic: "Godot · Iluminación 3D",
        summary: "Monta una escena con dos cajas y una esfera para ver cómo el tamaño de una luz rectangular cambia los reflejos y las sombras.",
        markdown: include_str!("../content/blog/godot-luz-de-ventana.md"),
    },
    Post {
        slug: "steam-fps-generados",
        title: "¿Por qué un juego a 120 FPS puede sentirse lento?",
        topic: "Steam · Videojuegos",
        summary: "Usa el monitor de rendimiento de Steam para distinguir los fotogramas generados de los que renderiza el juego y comparar dos partidas.",
        markdown: include_str!("../content/blog/steam-fps-generados.md"),
    },
    Post {
        slug: "localsend-archivos-sin-nube",
        title: "Del celular a la PC sin cables ni nube con LocalSend",
        topic: "Código abierto · LocalSend",
        summary: "Transfiere una grabación por Wi-Fi entre dispositivos de distintos sistemas y revisa qué ocurre si no se encuentran en la red.",
        markdown: include_str!("../content/blog/localsend-archivos-sin-nube.md"),
    },
    Post {
        slug: "duckdb-ventas-csv",
        title: "Cómo contar ventas en un CSV con DuckDB",
        topic: "Código abierto · SQL",
        summary: "Averigua por qué cuatro filas representan tres compras y cómo detectar un error que cambia el ticket promedio de una tienda.",
        markdown: include_str!("../content/blog/duckdb-ventas-csv.md"),
    },
    Post {
        slug: "primer-modelo-local",
        title: "Tu primera IA local en una PC o laptop",
        topic: "Ollama · Primeros pasos",
        summary: "Instala Ollama en Windows, macOS o Linux y usa Qwen3 para extraer los pendientes de una reunión sin conexión a internet.",
        markdown: include_str!("../content/blog/primer-modelo-local.md"),
    },
    Post {
        slug: "memoria-ia-local",
        title: "¿Qué modelo de IA cabe en tu equipo?",
        topic: "IA local · Rendimiento",
        summary: "Compara dos versiones de Qwen3 y mide cómo cambian el consumo de memoria y la velocidad al ajustar el contexto.",
        markdown: include_str!("../content/blog/memoria-ia-local.md"),
    },
    Post {
        slug: "buscar-notas-con-ia",
        title: "Cómo buscar en tus notas sin recordar las palabras exactas",
        topic: "Python · Búsqueda local",
        summary: "Usa EmbeddingGemma para ordenar tus apuntes por su parecido con una pregunta. Solo necesitas Python, Ollama y un archivo de texto.",
        markdown: include_str!("../content/blog/buscar-notas-con-ia.md"),
    },
    Post {
        slug: "ollama-desde-rust",
        title: "Clasifica mensajes con Ollama y Rust",
        topic: "Rust · IA local",
        summary: "Conecta una aplicación de terminal a Qwen3, pide una categoría en JSON y valida la respuesta antes de usarla.",
        markdown: include_str!("../content/blog/ollama-desde-rust.md"),
    },
    Post {
        slug: "cuda-rust",
        title: "Rust y CUDA paso a paso con ReLU",
        topic: "Rust · CUDA",
        summary: "Programa una función de activación en una GPU NVIDIA y comprueba el resultado con la misma operación en CPU.",
        markdown: include_str!("../content/blog/cuda-rust.md"),
    },
];

#[component]
pub fn Blog() -> impl IntoView {
    document().set_title("Blog | Asaed Reyes");
    view! {
        <header class="intro blog-intro">
            <h1>"Blog"</h1>
            <p class="lead">"Guías prácticas sobre videojuegos, herramientas de código abierto, IA local y programación con Rust."</p>
        </header>
        <div class="entries">
            {POSTS.iter().map(|post| view! {
                <article>
                    <p class="topic">{post.topic}</p>
                    <div>
                        <h2>
                            <a href=format!("/blog/{}", post.slug)>
                                {post.title}
                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                                    <path d="M3 12H21M13 4L21 12L13 20"/>
                                </svg>
                            </a>
                        </h2>
                        <p>{post.summary}</p>
                    </div>
                </article>
            }).collect_view()}
        </div>
    }
}

// La barra va fuera del bloque para que siga visible al desplazar el código.
fn render_markdown(markdown: &str, can_copy: bool) -> String {
    let events = Parser::new(markdown).flat_map(|event| {
        let toolbar = match &event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(lang))) if can_copy => {
                let label = match lang.as_ref() {
                    "sh" => "Terminal",
                    "text" => "Texto",
                    "rust" => "Rust",
                    "toml" => "TOML",
                    "cpp" => "CUDA C++",
                    "python" => "Python",
                    "sql" => "SQL",
                    "csv" => "CSV",
                    _ => "Código",
                };
                Some(Event::Html(format!(
                    r#"<div class="code-toolbar">{label}<button type="button" aria-live="polite">Copiar</button></div>"#
                ).into()))
            }
            _ => None,
        };
        toolbar.into_iter().chain([event])
    });
    let mut body = String::new();
    html::push_html(&mut body, events);
    body
}

fn copy_code(ev: web_sys::MouseEvent) {
    let button = event_target::<web_sys::Element>(&ev);
    if !button.matches(".code-toolbar button").unwrap_or(false) {
        return;
    }
    let Some(code) = button
        .parent_element()
        .and_then(|bar| bar.next_element_sibling())
        .and_then(|pre| pre.text_content())
    else {
        return;
    };
    let copy = window()
        .navigator()
        .clipboard()
        .write_text(code.trim_end_matches('\n'));
    leptos::task::spawn_local(async move {
        let message = if JsFuture::from(copy).await.is_ok() {
            "Copiado"
        } else {
            "Copia manualmente"
        };
        button.set_text_content(Some(message));
        set_timeout(
            move || button.set_text_content(Some("Copiar")),
            std::time::Duration::from_secs(2),
        );
    });
}

#[component]
pub fn Article() -> impl IntoView {
    let params = use_params_map();
    move || {
        let slug = params.read().get("slug");
        let Some(index) = POSTS.iter().position(|p| Some(p.slug) == slug.as_deref()) else {
            return view! { <crate::NotFound/> }.into_any();
        };
        let post = &POSTS[index];
        document().set_title(&format!("{} | Asaed Reyes", post.title));
        let body = render_markdown(
            post.markdown,
            !window().navigator().clipboard().is_undefined(),
        );
        view! {
            <article class="reading">
                <a class="back-link" href="/blog"><span aria-hidden="true">"←"</span>"Todos los artículos"</a>
                <header><p class="topic">{post.topic}</p><h1>{post.title}</h1><p class="lead">{post.summary}</p></header>
                <div class="prose" on:click=copy_code inner_html=body></div>
                <nav class="article-end" aria-label="Más artículos">
                    <a class="back-link" href="/blog"><span aria-hidden="true">"←"</span>"Todos los artículos"</a>
                    {POSTS.get(index + 1).map(|next| view! {
                        <a href=format!("/blog/{}", next.slug)>
                            <span class="topic">"Siguiente guía →"</span>
                            <strong>{next.title}</strong>
                        </a>
                    })}
                </nav>
            </article>
        }.into_any()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blog_links_resolve_to_unique_posts() {
        let slugs: std::collections::HashSet<_> = POSTS.iter().map(|post| post.slug).collect();
        assert_eq!(slugs.len(), POSTS.len());
        for post in POSTS {
            for event in Parser::new(post.markdown) {
                if let Event::Start(Tag::Link { dest_url, .. }) = event
                    && let Some(slug) = dest_url.strip_prefix("/blog/")
                {
                    assert!(slugs.contains(slug), "{} enlaza a {dest_url}", post.slug);
                }
            }
        }
    }

    #[test]
    fn copy_toolbar_keeps_code_intact_and_is_optional() {
        let markdown = "Texto con `código`.\n\n```rust\n    a < b\n```";
        let plain = render_markdown(markdown, false);
        let enhanced = render_markdown(markdown, true);
        assert!(!plain.contains("<button"));
        assert_eq!(enhanced.matches("<button").count(), 1);
        let (_, after_button) = enhanced.split_once("</button></div>").unwrap();
        assert!(after_button.trim_start().starts_with("<pre>"));
        let (_, code) = plain.split_once("<pre>").unwrap();
        assert!(code.contains("    a &lt; b\n"));
        assert!(enhanced.ends_with(code));
    }
}
