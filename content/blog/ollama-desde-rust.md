## ¿A quién le toca responder?

«Me cobraron dos veces» y «No puedo entrar a mi cuenta» llegan al mismo buzón. Una persona de soporte los separaría en pagos y acceso. Vamos a pedirle esa primera clasificación a [Qwen3 de 1.7B](https://ollama.com/library/qwen3:1.7b) y a reservar una tercera opción, `otro`, para lo que quede fuera.

Necesitas [Rust con Cargo](https://rustup.rs/) y Ollama en ejecución. Comprueba con `ollama list` que aparezca `qwen3:1.7b`. Si falta, descárgalo con `ollama pull qwen3:1.7b`. Después crea el programa en la terminal.

```sh
cargo new clasifica
cd clasifica
cargo add serde_json@1
```

Al final de `Cargo.toml`, añade la configuración del cliente HTTP. La opción `blocking` permite esperar la respuesta en la terminal.

```toml
[dependencies.reqwest]
version = "0.12"
default-features = false
features = ["blocking", "json"]
```

## Pide una sola etiqueta

La [API de generación de Ollama](https://docs.ollama.com/api/generate) suele devolver el texto por partes. Con `stream: false` recibes una sola respuesta. El campo `format` acepta un [esquema JSON](https://docs.ollama.com/capabilities/structured-outputs) que limita el valor de `tema` a las tres opciones del buzón.

Reemplaza el contenido de `src/main.rs` por este código.

```rust
use reqwest::blocking::Client;
use serde_json::{Value, json};
use std::error::Error;
use std::time::Duration;

const API: &str =
    "http://127.0.0.1:11434";
type Fallo = Box<dyn Error>;

fn main() -> Result<(), Fallo> {
    let texto = std::env::args()
        .nth(1)
        .ok_or("Falta el mensaje")?;
    let temas = [
        "pagos", "acceso", "otro"
    ];
    let regla = "Clasifica el texto. \
        Elige pagos, acceso u otro. \
        Responde en JSON con la \
        clave tema.";
    let pedido = json!({
        "model": "qwen3:1.7b",
        "system": regla,
        "prompt": texto,
        "think": false,
        "stream": false,
        "options": {
            "temperature": 0
        },
        "format": {
            "type": "object",
            "properties": {
                "tema": {
                    "type": "string",
                    "enum": temas
                }
            },
            "required": ["tema"]
        }
    });

    let limite =
        Duration::from_secs(120);
    let cliente = Client::builder()
        .no_proxy()
        .timeout(limite)
        .build()?;
    let url = format!(
        "{API}/api/generate"
    );
    let datos: Value = cliente
        .post(url)
        .json(&pedido)
        .send()?
        .error_for_status()?
        .json()?;

    let salida = datos["response"]
        .as_str()
        .ok_or("Falta response")?;
    let ficha: Value =
        serde_json::from_str(salida)?;
    let tema = ficha["tema"]
        .as_str()
        .filter(|t| temas.contains(t))
        .ok_or("Tema inválido")?;
    println!("{tema}");
    Ok(())
}
```

Hay dos lecturas de JSON. La primera abre la respuesta HTTP de Ollama. Dentro de `response` está el texto que generó el modelo, por ejemplo `{"tema":"pagos"}`. La segunda lectura convierte ese texto en un objeto para comprobar la etiqueta antes de imprimirla.

## Prueba una frase ambigua

```sh
cargo run -q -- "Me cobraron dos veces"
cargo run -q -- "Olvidé mi contraseña"
cargo run -q -- "¿Abren los domingos?"
```

Para estos casos esperamos `pagos`, `acceso` y `otro`, en ese orden. Si falla la conexión, abre Ollama o inicia `ollama serve` en otra terminal. Si recibes un 404, compara el nombre del modelo con el de `ollama list`.

Ahora prueba «No puedo entrar para pagar». Tanto `pagos` como `acceso` pasarían la validación. Si en tu equipo se atiende primero el bloqueo de la cuenta, añade esa regla al campo `system` y repite las cuatro pruebas. Así puedes detectar si resolver la ambigüedad cambió una clasificación que antes funcionaba.
