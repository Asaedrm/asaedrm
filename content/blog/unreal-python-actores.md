## ¿Por qué hay tantas luces en este nivel?

Alguien duplica un tramo de pasillo para extender un mapa. Cada tramo trae una puerta, dos lámparas y varias cajas. Un día el equipo quiere saber cuántas luces independientes hay en el nivel. Contar los nombres en el panel de objetos funciona hasta que alguien llama «Lámpara» a una malla que solo sirve de adorno.

[Unreal Engine 5.9 amplió las herramientas de Python](https://dev.epicgames.com/documentation/unreal-engine/unreal-engine-5-9-release-notes?application_version=5.9) para automatizar tareas del editor. Vamos a empezar con una consulta de solo lectura que ya era posible en versiones anteriores. El resultado será un inventario por clase que puedes repetir cada vez que cambie el mapa.

## Prepara un cambio que puedas contar

En **Edit → Plugins** activa **Python Editor Script Plugin** y reinicia el editor. Epic también recomienda **Editor Scripting Utilities**. Abre un mapa de prueba y deja detenida la partida. El [intérprete de Python del editor](https://dev.epicgames.com/documentation/en-us/unreal-engine/scripting-the-unreal-editor-using-python) permite trabajar sobre la escena durante el desarrollo. El jugador no necesita ejecutar el script.

Guarda este archivo como `inventario.py`. El módulo `unreal` lo proporciona el propio editor.

```python
from collections import Counter
import unreal

editor = unreal.get_editor_subsystem(
    unreal.EditorActorSubsystem
)
actores = editor.get_all_level_actors()
cuenta = Counter(
    actor.get_class().get_name()
    for actor in actores
)

print(f"Total de actores: {len(actores)}")
for clase in sorted(cuenta):
    print(f"{clase}: {cuenta[clase]}")
```

Ejecuta el archivo desde **File → Execute Python Script** y busca el resultado en **Output Log**. Guarda la salida. Ahora arrastra dos luces de tipo **Point Light** directamente al nivel y vuelve a ejecutar el archivo. Si todo lo demás permanece igual, el total y la fila `PointLight` deberían aumentar en dos. Si la clase no aparecía antes, el valor inicial era cero.

## La lámpara que falta en el informe

Haz una tercera prueba con un Blueprint de una lámpara que tenga dentro un componente de luz puntual. Coloca una instancia. Verás crecer el contador de la clase del Blueprint. La fila `PointLight` seguirá igual porque la luz forma parte de otro actor.

Esa diferencia importa al interpretar los resultados. [EditorActorSubsystem](https://dev.epicgames.com/documentation/en-us/unreal-engine/python-api/class/EditorActorSubsystem) enumera los actores cargados en el mundo del editor. Si usas World Partition, carga las mismas zonas en ambas mediciones. Si quieres contar también las luces de los Blueprints, el siguiente paso es inspeccionar sus componentes.

Un recuento sirve para localizar un cambio inesperado. Para saber si esas lámparas cuestan tiempo de dibujo, compara la misma toma con ellas encendidas y apagadas. Mantén la cámara quieta durante la prueba.
