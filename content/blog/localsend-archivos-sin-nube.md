## Una grabación de pantalla que pesa demasiado

Acabas de reproducir un fallo en el celular. El botón de compra desaparece cuando se abre el teclado. Grabaste el recorrido y ahora quieres revisar el video cuadro por cuadro en la computadora. El cable está en casa y tu aplicación de mensajería comprime el archivo.

[LocalSend](https://localsend.org/) es un proyecto de código abierto que transfiere archivos entre dispositivos de la misma red local. Funciona en Android, iOS, Windows, macOS y Linux. Una vez instalada la aplicación, puedes hacer la transferencia sin cuenta y sin conexión a internet.

La [versión 1.19.1 de diciembre de 2026](https://github.com/localsend/localsend/releases/tag/v1.19.1) añadió un indicador de carga al importar selecciones grandes desde el menú de envío del sistema o al iniciar la aplicación con archivos. Hay dos esperas distintas en ese flujo. La primera ocurre mientras la app prepara la selección. La segunda empieza cuando los datos viajan al otro equipo.

## Haz una primera transferencia pequeña

Instala la aplicación en ambos dispositivos desde la [página de descargas](https://localsend.org/download). Conéctalos a la misma red Wi-Fi de confianza. Si el teléfono pide permiso para encontrar dispositivos de la red local, concédelo para esta prueba. Abre LocalSend en la computadora y anota el alias que aparece en **Recibir**.

En el teléfono entra en **Enviar**, elige una captura sin datos personales y toca el nombre que anotaste. Comprueba el remitente en la computadora y acepta la transferencia. Busca la imagen en Descargas o en la carpeta de destino que hayas configurado.

Cuando funcione, repite con la grabación original. Abre la copia en la computadora y salta al último segundo. Comprueba también las dimensiones y la duración. Si la entrega parece completa pero el reproductor solo muestra audio, prueba otro reproductor antes de repetir el envío. El equipo puede tener problemas para decodificar el video.

## Cuando la computadora no aparece

Primero cambia el sentido del envío. Intenta mandar un texto corto desde la computadora al teléfono. Si uno ve al otro pero la transferencia inversa falla, ya tienes una pista para revisar los permisos del dispositivo que no recibe.

Si los dos están conectados al Wi-Fi de invitados de un hotel o una oficina, es posible que la red mantenga aislados a los clientes. El [repositorio de LocalSend](https://github.com/localsend/localsend#setup) explica cómo afecta ese aislamiento al descubrimiento. Prueba en una red doméstica donde ambos equipos puedan comunicarse. Mantén el cortafuegos activo y comprueba los permisos de la aplicación para esa red.

## Una copia por cada intento

Para documentar el fallo del teclado, puedes nombrar las grabaciones `android-antes.mp4` y `android-despues.mp4`. Si editas el archivo en la computadora, la copia del teléfono seguirá igual. LocalSend solo transfiere el archivo cuando se lo pides. Esa independencia viene bien cuando necesitas conservar tanto la prueba original como la versión recortada que adjuntarás al reporte.
