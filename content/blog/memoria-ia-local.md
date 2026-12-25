## ¿Cuánta memoria queda libre?

Supón que tu laptop tiene 8 GB de RAM y que, con tu navegador y editor abiertos, quedan 3 GB disponibles. Una descarga de 2,2 GB parece caber de sobra. Pero cuando el modelo empieza a responder, también necesita espacio para hacer cálculos y conservar el contexto de la conversación.

Antes de elegir un modelo, abre el Administrador de tareas en Windows, el Monitor de Actividad en macOS o ejecuta `free -h` en Linux. Mantén abiertas las aplicaciones con las que sueles trabajar. En Linux fíjate en la columna `available`. En Mac observa si aumenta la presión de memoria durante la prueba.

Si tienes una tarjeta gráfica dedicada, revisa también su memoria de video (VRAM). En una PC con 16 GB de RAM y 6 GB de VRAM, la GPU dispone de esos 6 GB para compartir entre el modelo y los demás procesos gráficos. En un Mac con [memoria unificada](https://www.apple.com/newsroom/2020/11/apple-unleashes-m1/), la CPU y la GPU comparten la misma reserva.

## Un modelo, dos descargas

La [cuantización](https://github.com/ggml-org/llama.cpp/blob/master/tools/quantize/README.md) reduce la precisión con la que se guardan los pesos del modelo. Eso ahorra memoria y puede afectar la calidad de las respuestas. El [catálogo de Qwen3](https://ollama.com/library/qwen3/tags) permite comparar dos versiones del mismo modelo. La variante `1.7b` usa `Q4_K_M` y ocupa unos 1,4 GB en disco. La variante `1.7b-q8_0` ocupa unos 2,2 GB. Con 3 GB libres empezaría por la primera.

Si todavía necesitas [instalar Ollama](/blog/primer-modelo-local), hazlo antes de abrir el chat en la terminal.

```sh
ollama run qwen3:1.7b
```

Cuando veas `>>>`, introduce estas instrucciones una por una. Activan las estadísticas, desactivan el razonamiento extendido y fijan el tamaño del contexto en 4096 tokens. Un token es un fragmento de texto que puede ser tan corto como un signo de puntuación.

```text
/set verbose
/set nothink
/set parameter num_ctx 4096
```

Escribe «Hola» para que termine de cargar el modelo. Usa `/clear` para vaciar la conversación y pega esta tarea con las comillas triples.

```text
"""
Redacta un aviso para el equipo.
Incluye los cambios de horario.
La demo se mueve del martes
al jueves. Sigue a las 10.
La retrospectiva queda
sin fecha.
"""
```

## Mide la velocidad y revisa el aviso

Al final de la respuesta, anota `eval rate`, la velocidad de generación en tokens por segundo. La cifra `prompt eval rate` mide la lectura de la entrada. Son [dos etapas distintas](https://docs.ollama.com/api/usage). Apunta también si el aviso conserva el jueves a las 10 y deja la retrospectiva sin fecha.

Con el chat abierto, ejecuta en otra terminal el siguiente comando.

```sh
ollama ps
```

Anota el tamaño en memoria (`SIZE`) y el contexto asignado (`CONTEXT`). La columna [`PROCESSOR`](https://docs.ollama.com/faq) indica dónde se cargó el modelo. Si marca `100% GPU`, todo el modelo está en la GPU. Un reparto entre CPU y GPU significa que una parte está en memoria del sistema.

Repite el aviso dos veces más con `/clear` entre intentos. Si aún tienes memoria disponible, sal del chat con `/bye`, libera la primera versión y arranca la segunda. Ollama la descargará si hace falta.

```sh
ollama stop qwen3:1.7b
ollama run qwen3:1.7b-q8_0
```

Repite los ajustes, el saludo y los tres intentos con la segunda versión. Para cada versión, ordena las tres velocidades de menor a mayor y quédate con la del medio. Compara esa cifra y cuenta cuántos avisos podrías enviar sin corregirlos.

## Ajusta el contexto si el equipo se vuelve lento

La [ventana de contexto](https://docs.ollama.com/context-length) determina cuánto texto puede tener presente el modelo entre instrucciones, historial y respuesta. Ampliarla consume más memoria. Si solo vas a redactar avisos cortos, prueba a reducirla. Dentro del mismo chat, escribe estas dos líneas por separado.

```text
/clear
/set parameter num_ctx 2048
```

Repite el aviso y verifica con `ollama ps` que cambió `CONTEXT`. Si el equipo recupera fluidez y el aviso conserva los datos, ya tienes un ajuste útil para esa tarea. Si necesitas procesar un documento que excede la ventana, divídelo por secciones y contrasta el resumen de cada una con el original.

Si el equipo sigue lento incluso con la versión pequeña, revisa la [compatibilidad de tu GPU y sus controladores](https://docs.ollama.com/gpu). Para trabajar solo con CPU y poca RAM, otra opción es probar `qwen3:0.6b` con los mismos avisos antes de decidir si te sirve.
