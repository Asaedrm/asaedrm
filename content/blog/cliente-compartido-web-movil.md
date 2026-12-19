## Empieza por una operación pequeña

En Ventu, el catálogo aparece tanto en la tienda web como en la app móvil. Para diseñar una interfaz compartida, empieza por una acción que ambas pantallas necesitan. Este ejemplo reducido busca productos por nombre:

```typescript
type Producto = { id: string; nombre: string };

interface Catalogo {
  buscar(texto: string): Promise<Producto[]>;
}

function catalogoDemo(productos: Producto[]): Catalogo {
  return {
    async buscar(texto) {
      const filtro = texto.trim().toLowerCase();
      return productos.filter(p =>
        p.nombre.toLowerCase().includes(filtro)
      );
    }
  };
}
```

Incluso con datos en memoria, la interfaz devuelve una promesa. Así la pantalla puede manejar la espera, los resultados y los errores desde el primer día.

## Cambia el origen en un solo sitio

Pasa el cliente a la pantalla o a la función que carga el catálogo. Cuando exista la API, implementa otro adaptador con la misma operación. Dentro de ese adaptador convierte la respuesta de red a `Producto[]` y comprueba el estado HTTP antes de leer los datos. Elegir el adaptador al iniciar la aplicación evita repartir condiciones de modo demo por los componentes.

## Prueba el mismo contrato

Prepara dos productos, «Taza azul» y «Cuaderno». Busca « TAZA » y comprueba que recibes únicamente la taza. Repite con una palabra ausente y espera una lista vacía. Ejecuta ambos casos contra el adaptador de demo y contra una API de prueba con los mismos datos.

Añade un tercer caso para una caída de red. La interfaz debe permitir reintentar la consulta. Si muestra «sin resultados», el usuario no puede distinguir un catálogo vacío de una búsqueda que falló.
