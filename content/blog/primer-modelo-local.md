## Una reunión, dos pendientes

Imagina que ya tienes la transcripción de una reunión y estás a punto de subirte a un avión. Quieres saber qué quedó por hacer y quién se encargará. Para esa tarea puedes llevar un modelo de lenguaje en tu laptop. Necesitas internet para descargarlo. La prueba la harás con el equipo desconectado.

Vamos a usar Ollama, el programa que ejecuta el modelo, y [Qwen3 en su versión 1.7B](https://ollama.com/library/qwen3:1.7b), que ocupa unos 1,4 GB en disco. Reserva espacio adicional para Ollama y deja algo de memoria libre cerrando las aplicaciones pesadas.

## Instala Ollama

Abre la [página de descarga](https://ollama.com/download) y elige tu sistema operativo.

**En [Windows](https://docs.ollama.com/windows)**, ejecuta el instalador y abre Ollama desde Inicio. Cuando veas su icono en la bandeja del sistema, abre una ventana nueva de PowerShell.

**En [macOS](https://docs.ollama.com/macos)**, abre el archivo `.dmg`, arrastra Ollama a Aplicaciones e inicia la app. Si te pide permiso para instalar el comando `ollama`, acéptalo y abre Terminal.

**En [Linux](https://docs.ollama.com/linux)**, sigue las instrucciones del instalador oficial para tu distribución. Si el servicio quedó detenido, ejecuta `ollama serve` y deja esa terminal abierta. Usa otra para los siguientes pasos.

Comprueba que el programa y su servicio están disponibles.

```sh
ollama -v
ollama ls
```

Deberías ver la versión y una lista de modelos. Si la lista solo tiene encabezados, ya puedes descargar el primero. Si aparece un error de conexión, revisa que Ollama esté abierto antes de repetir el comando.

## Descarga el modelo y desconéctate

Con internet todavía activo, ejecuta estas dos líneas en orden.

```sh
ollama pull qwen3:1.7b
ollama ls
```

Busca `qwen3:1.7b` en la lista. Copia el siguiente ejemplo a un bloc de notas para tenerlo a mano y desconecta el equipo de la red. Inicia el chat desde la terminal.

```sh
ollama run qwen3:1.7b
```

Cuando aparezca `>>>`, pega el mensaje completo. Las comillas triples permiten enviar varias líneas en [un solo turno del chat](https://docs.ollama.com/cli).

```text
"""
Extrae solo los pendientes.
Indica responsable y fecha.
Para datos ausentes escribe
«sin definir».

Ana ya envió el presupuesto.
Luis revisará costos el jueves.
Falta confirmar la sala.
"""
```

## Comprueba los detalles

Busca **dos pendientes** en la respuesta. Luis revisará los costos el jueves. La confirmación de la sala sigue sin responsable ni fecha. Si el modelo le asigna la sala a Ana, acaba de inventar un dato. Si vuelve a pedirle el presupuesto, confundió una tarea terminada con una pendiente.

Escribe `/clear` para vaciar el contexto del chat. Cambia la última línea de la nota por «Ana confirmó la sala ayer» y repite la prueba. Ahora solo debería quedar la tarea de Luis. Este cambio pequeño te permite comprobar si el modelo entiende qué se resolvió.

Sal con `/bye`. Para liberar la memoria y conservar el modelo en el disco, ejecuta lo siguiente en la terminal.

```sh
ollama stop qwen3:1.7b
```

El chat que acabas de probar funciona sin internet. La búsqueda web y los modelos alojados en la nube requieren conexión. Si quieres mantener esas funciones desactivadas al volver a conectarte, consulta cómo configurar `OLLAMA_NO_CLOUD` en las [preguntas frecuentes de Ollama](https://docs.ollama.com/faq).

Si el equipo se quedó sin memoria o tardó demasiado en responder, puedes [comparar modelos y ajustar el contexto](/blog/memoria-ia-local) antes de intentar resumir una reunión completa.
