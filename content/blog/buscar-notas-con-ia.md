## ¿Dónde anoté lo de la bici?

Recuerdas que llevaste la bici a reparar, pero en tus notas solo escribiste «El taller entrega la bicicleta el viernes». Buscar la palabra «reparar» te dejaría con las manos vacías. Vamos a hacer una búsqueda por significado y a comprobar si encuentra la nota del taller.

Para probarlo basta con [Python 3](https://www.python.org/downloads/), [Ollama en ejecución](/blog/primer-modelo-local) y tres notas cortas. Usaremos [EmbeddingGemma](https://ollama.com/library/embeddinggemma), un modelo que representa cada texto con una lista de números llamada *vector*. Descárgalo desde la terminal.

```sh
ollama pull embeddinggemma
```

## Prepara tres notas de prueba

En una carpeta nueva, crea un archivo de texto llamado `notas.txt`. Guárdalo en UTF-8, con una nota por línea. La segunda también habla del viernes para comprobar si el buscador distingue las dos actividades.

```text
El taller entrega la bicicleta el viernes.
El viernes hay cena con mis primos.
Devolver los libros el miércoles.
```

En esa misma carpeta crea `buscar.py`. El programa lee las líneas, agrega la pregunta y envía todo en una sola petición al servicio de Ollama en tu equipo. Los prefijos en inglés distinguen la consulta de los documentos, como recomienda la [ficha de EmbeddingGemma](https://huggingface.co/google/embeddinggemma-300m#prompt-instructions). Las notas y las preguntas pueden seguir en español.

```python
import json
import urllib.request as http
from pathlib import Path

archivo = Path("notas.txt")
texto = archivo.read_text(
    encoding="utf-8-sig"
)
notas = [
    s.strip()
    for s in texto.splitlines()
    if s.strip()
]
if not notas:
    raise SystemExit("Faltan notas")

pregunta = input("¿Qué buscas? ")
consulta = (
    "task: search result | query: "
    + pregunta
)
textos = [consulta]
for nota in notas:
    textos.append(
        "title: none | text: " + nota
    )

datos = {
    "model": "embeddinggemma",
    "input": textos,
    "truncate": False,
}
base = "http://127.0.0.1:11434"
tipo = "application/json"
peticion = http.Request(
    base + "/api/embed",
    data=json.dumps(datos).encode(),
    headers={"Content-Type": tipo},
)
with http.urlopen(
    peticion, timeout=120
) as r:
    datos = json.load(r)

q, *vectores = datos["embeddings"]
resultados = []
for nota, v in zip(notas, vectores):
    valor = sum(
        a * b for a, b in zip(q, v)
    )
    resultados.append((valor, nota))

resultados.sort(reverse=True)
for valor, nota in resultados:
    print(f"{valor:.3f}  {nota}")
```

La [API de Ollama](https://docs.ollama.com/api/embed) entrega vectores de longitud uno. Por eso basta con multiplicar sus componentes por parejas y sumar los productos para calcular la similitud del coseno. Cuanto mayor sea el valor, más cerca están los dos textos según el modelo.

## Prueba también una pregunta sin respuesta

Abre la terminal en la carpeta de los dos archivos y ejecuta `python3 buscar.py` en macOS o Linux. En Windows puedes usar `py buscar.py`. Cuando te lo pida, escribe «¿Cuándo recojo la bici que mandé a reparar?». Comprueba si la nota del taller aparece primero. Vuelve a ejecutar el programa y pregunta «¿Qué día veo a mi familia?». Esta vez busca la cena con tus primos.

Ahora pregunta «¿Dónde dejé las llaves?». El programa seguirá mostrando un primer lugar aunque ninguna nota lo diga. **La puntuación mide semejanza.** Para decidir si encontraste lo que buscabas, lee la nota original.

Si quieres probar con tus propios apuntes, empieza con unos cuantos párrafos cortos. Al usar `truncate: false`, una entrada demasiado larga producirá un error que puedes resolver dividiéndola. Cuando acumules más notas, guarda sus vectores junto al texto y calcula de nuevo solo los de las líneas que cambien. Si cambias de modelo, vuelve a generar todos los vectores antes de compararlos.
