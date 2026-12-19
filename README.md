# Portafolio de Asaed Reyes

Aplicación en Rust y Leptos (CSR). Para desarrollo local instala Trunk y el target `wasm32-unknown-unknown`, ejecuta `trunk serve` y abre la dirección que imprime. El Dockerfile compila los estilos, genera la distribución y sirve la aplicación con Nginx.

## Publicar una entrada

1. Escribe el cuerpo del artículo en un archivo Markdown dentro de `content/blog/`. Empieza las secciones con `##`. La plantilla muestra el título principal.
2. Añade un registro al principio de `POSTS` en `src/blog.rs` con un slug único, título, tema, resumen y la referencia `include_str!` al archivo.
3. Comprueba el índice en `/blog` y abre `/blog/tu-slug` directamente. Compila y despliega la nueva versión para publicar.

Los artículos se incorporan al compilar. Conserva los slugs publicados para mantener sus enlaces.
