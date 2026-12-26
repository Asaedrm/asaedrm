## Una demo que se abre con un enlace

Imagina que quieres probar el salto de tu personaje con tres amigos. Antes de preparar un instalador, te gustaría mandarles un enlace a una sala con dos plataformas. En diciembre de 2026, [Epic presentó Unreal Engine 5.9](https://dev.epicgames.com/documentation/unreal-engine/unreal-engine-5-9-release-notes?application_version=5.9) con un destino experimental para ese tipo de prueba.

El navegador descarga el juego, ejecuta el código compilado a **WebAssembly** y dibuja la escena con **WebGPU**. La computadora de cada jugador hace el trabajo gráfico. Por eso conviene probar la demo en la laptop más modesta del grupo, aunque vuele en la tuya.

## Empieza por una sala vacía

La [guía de empaquetado de Epic](https://dev.epicgames.com/documentation/unreal-engine/packaging-your-project-for-webassembly) documenta Windows como sistema de desarrollo. Para esta prueba usa una compilación desde el código fuente de UE 5.9, Visual Studio con las herramientas de C++, Git y Chrome. El destino web usa el renderizador móvil, así que el aspecto puede cambiar respecto al visor del editor.

Crea un proyecto **Third Person** en C++. Si ya tienes uno que solo usa Blueprints, trabaja sobre una copia y añade una clase desde **Tools → New C++ Class**. En el mapa inicial, coloca dos cubos a distinta altura y comprueba que el personaje puede saltar de uno a otro.

## Comprueba el compilador antes de empaquetar

Descarga el [SDK de Emscripten](https://emscripten.org/docs/getting_started/downloads.html) y abre el símbolo del sistema de Windows en la carpeta que contiene `emsdk.bat`. La guía de UE 5.9 pide una versión concreta. Instálala y actívala para esa sesión.

```sh
emsdk install 6.0.10
emsdk activate 6.0.10
emsdk_env.bat
```

Abre el editor desde **esa misma terminal** para que herede las variables del SDK. En **Platforms → SDK Management → Wasm**, compara la versión admitida con la instalada. Si difieren, resuelve eso antes de cambiar nada en el nivel.

En **Project Settings → Maps & Modes**, asigna la sala a **Game Default Map**. En la configuración de **Wasm (Web)** elige **Click** como modo de inicio. Ese primer clic permite que el navegador también inicie el audio. Regresa al menú de Wasm y selecciona **Local Browser** para compilar y abrir la prueba con el servidor del motor.

## Mide el tiempo hasta el primer salto

Abre la pestaña Red de las herramientas de desarrollo de Chrome. Con la caché desactivada, recarga la página y anota los bytes transferidos y el tiempo hasta que puedas controlar al personaje. Activa la caché y repite. Si la segunda visita es rápida y la primera tarda demasiado, revisa el peso de los recursos que entran en el paquete inicial.

Para compartir la demo, genera un paquete **Shipping** para **Wasm** y prueba el archivo `Play_<Proyecto>.bat` de la carpeta de salida. Abrir el HTML con doble clic omite las cabeceras que necesita el juego. Para alojarlo en internet, sigue la sección de alojamiento de la guía de Epic y publica únicamente el contenido de `Wasm` mediante HTTPS. Conserva los símbolos de depuración en tu equipo.

Antes de mandar el enlace, pide a alguien que abra la demo por primera vez y salte sin instrucciones. Si entra al mapa correcto, oye el sonido y entiende dónde aterrizar, ya puedes evaluar el salto en lugar de dedicar la sesión a instalar el juego.
