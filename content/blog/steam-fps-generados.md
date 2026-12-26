## El contador marca 120 y el ratón se siente lento

Activas la generación de fotogramas, giras la cámara y las fachadas de la calle se desplazan con más suavidad. Luego intentas apuntar a un objeto pequeño y el movimiento de la mira sigue pareciéndote pesado. Las dos impresiones pueden ser correctas.

En 2026 [NVIDIA lanzó la generación múltiple dinámica de DLSS 4.5](https://www.nvidia.com/en-us/geforce/news/dlss-4-5-dynamic-multi-frame-generation-6x-mode-released/) para la serie GeForce RTX 50. En equipos y juegos compatibles, el multiplicador puede variar durante la partida. Con eso, un único número en la esquina de la pantalla dice cada vez menos sobre cómo responde el juego.

## Qué mirar en Steam

En el cliente de escritorio de Steam para Windows entra en **Configuración → En la partida**. Busca el monitor de rendimiento de la interfaz superpuesta, elige una esquina que deje libre el mapa y sube el nivel de detalle hasta ver la gráfica de FPS y los datos de la GPU.

Cuando Steam puede distinguir los fotogramas generados, muestra una cifra que incluye las imágenes adicionales y otra para los FPS del juego. Las etiquetas pueden incluir `DLSS`, `FSR` o `FG`. La [guía de Valve](https://help.steampowered.com/en/faqs/view/3462-CD4C-36BD-5767) explica los indicadores disponibles y sus límites. Si solo ves una cifra, evita deducir la tasa base dividiendo entre el multiplicador anunciado.

Piensa en dos ejemplos hipotéticos. Un juego que renderiza 60 fotogramas por segundo dedica en promedio unos 16,7 milisegundos a cada uno. Si genera una imagen intermedia por cada fotograma renderizado, puede mostrar 120 imágenes por segundo. Otro juego que renderiza los 120 dedica unos 8,3 milisegundos por fotograma. En el primero, la imagen intermedia no incorpora una nueva lectura del ratón por sí sola.

Puedes hacer la cuenta dividiendo 1000 entre los FPS base. Obtienes el intervalo medio entre fotogramas. Para medir la latencia completa entre pulsar un botón y ver el resultado en pantalla haría falta otra prueba.

## Dos pasadas por la misma calle

Elige una partida guardada y recorre durante treinta segundos una zona que conozcas. Haz una vuelta de calentamiento. Después deja fijos el límite de FPS, la resolución y el modo de reescalado. Si hay resolución dinámica, desactívala para que la comparación sea más sencilla.

**Primera pasada.** Desactiva la generación de fotogramas. Camina junto a una reja, gira en la esquina y sigue con la mira una señal distante. Anota los FPS base y el lugar donde aparece cada tirón.

**Segunda pasada.** Activa únicamente la generación de fotogramas. Repite el recorrido y registra ambas cifras cuando estén disponibles. Mira los bordes de la reja, las letras de la señal y el contorno de la mira. Si aparecen estelas, vuelve a la primera configuración para comprobar si ya estaban ahí.

## Elige según lo que haces al jugar

Si el paseo se ve mejor y apuntar sigue siendo cómodo, tienes un buen motivo para conservar el ajuste. Si la mira responde tarde, empieza por mejorar los FPS base. Reduce la resolución de renderizado un paso y repite la primera pasada. Una mejora clara apunta a que el trabajo gráfico era parte del problema.

Si el tirón aparece en la misma esquina con ambas configuraciones, anota ese punto. Tener un lugar donde reproducir la caída te ayudará más en la próxima prueba que el promedio de toda la partida.
