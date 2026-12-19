## Reproduce las dos navegaciones

Desde el inicio del portafolio, pulsa Blog y abre una entrada. Después copia la dirección del artículo en una pestaña nueva. En el primer recorrido, Leptos ya está ejecutándose y puede elegir la vista. En el segundo, la primera petición llega a Nginx antes de que el navegador haya descargado el módulo WebAssembly.

## Devuelve el punto de entrada

En una aplicación CSR compilada con Trunk, los artículos pueden tener una URL propia aunque el directorio de distribución solo contenga un documento HTML. Dentro del bloque `server`, configura la raíz de archivos y la resolución de rutas:

```nginx
root /usr/share/nginx/html;

location / {
    try_files $uri $uri/ /index.html;
}
```

Nginx intenta servir primero el archivo solicitado. Si la ruta del artículo no existe en disco, entrega el HTML de la aplicación. Leptos lee la dirección que sigue en el navegador y selecciona el artículo por su slug.

## Comprueba también los archivos estáticos

Abre las herramientas de desarrollo, recarga el artículo y revisa la pestaña Red. El documento debe devolver HTML y la petición del módulo debe devolver WebAssembly. Si el módulo devuelve HTML con estado 200, revisa la URL del recurso y que hayas copiado todo el directorio `dist`. El fallback puede ocultar un archivo ausente.

Por último, visita un slug inventado. La aplicación debe mostrar una vista de página no encontrada. Con este fallback estático, esa vista llega al navegador con estado HTTP 200.
