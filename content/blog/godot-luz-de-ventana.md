## Una ventana para una habitación sin sol

En una escena de interior hay una mesa junto a la ventana y una taza sobre ella. Una luz puntual deja un reflejo pequeño y redondo en la taza. Para sugerir una ventana ancha, interesa que el reflejo tenga la forma del hueco por el que entra la luz.

[Godot 4.7](https://godotengine.org/releases/4.7/) incorporó `AreaLight3D`, una fuente rectangular que permite probar ese efecto en tiempo real. Puedes hacer el experimento con una esfera y dos cajas antes de modelar la habitación.

## Monta la escena en cinco minutos

Crea un proyecto 3D con **Forward+**. Añade un nodo raíz `Node3D` y coloca debajo tres nodos `MeshInstance3D`. Las posiciones siguientes usan el orden X, Y, Z y las medidas están en metros.

**Mesa.** Asigna un `BoxMesh` de tamaño `(4, 0.2, 3)` y coloca el nodo en `(0, -0.1, 0)`. La superficie superior queda a la altura cero.

**Taza de prueba.** Usa una `SphereMesh` de radio `0.5` y altura `1`, centrada en `(0, 0.5, 0)`. En **Material Override** crea un `StandardMaterial3D` y baja la rugosidad a `0.2` para distinguir el reflejo.

**Pared.** Coloca otro `BoxMesh` de tamaño `(4, 3, 0.1)` en `(0, 1.5, -1.5)`. Servirá para ver la sombra detrás de la esfera.

Añade un `AreaLight3D` en `(0, 1.5, 2)` y deja la rotación a cero. La luz apunta hacia su eje Z negativo, en dirección a la esfera y la pared. Activa las sombras, fija el alcance en cinco metros y observa el conjunto desde un lado. Si la escena queda oscura, aumenta la energía antes de empezar a comparar.

## Separa la forma del brillo

Empieza con `area_size` en `(1, 1)`. Deja activada la normalización de energía y toma una captura. Ahora cambia el tamaño a `(2, 0.5)`. Las dos fuentes tienen un metro cuadrado de superficie. Con la cámara en el mismo lugar, busca cómo cambia la proporción del reflejo.

Luego prueba `(2, 2)` y alterna `area_normalize_energy`. Con la normalización activa, Godot reparte la energía total sobre la superficie. Al desactivarla, agrandar la fuente también puede aumentar mucho la iluminación. Es una forma sencilla de averiguar por qué una pared terminó sobreexpuesta al ensanchar la ventana.

## Si el juego también va a correr en celular

Según la [referencia de AreaLight3D](https://docs.godotengine.org/en/4.7/classes/class_arealight3d.html), el renderizador Mobile limita la variación de la penumbra y Compatibility no proyecta sombras con estas luces. En Forward+ incluso la primera luz de área visible tiene un costo adicional.

Prueba una segunda versión con una luz puntual y compara ambas desde la cámara real del juego. Si solo distingues el reflejo rectangular al acercarte a la mesa, puedes reservarlo para el primer plano de una cinemática.
