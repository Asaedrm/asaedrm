## Cuatro filas, tres compras

Una tienda exporta las ventas del día. En el archivo hay cuatro filas y el encargado recuerda haber cobrado tres veces. ¿Falta una venta en la caja o sobra una en el reporte?

Vamos a investigar con [DuckDB](https://duckdb.org/), un motor de consultas de código abierto que puedes ejecutar en tu computadora. La [versión 1.5](https://duckdb.org/2026/03/09/announcing-duckdb-150) renovó la terminal y añadió más información a `.tables`. Esa vista resulta útil cuando recibes un archivo que nunca has visto y quieres saber qué columnas detectó el motor.

## Prepara un archivo que puedas revisar a mano

El ejemplo usa ventas ficticias en pesos mexicanos inspiradas en la [demo de Point](/#point). Cada fila corresponde a un producto dentro de una compra. Guarda el texto en un archivo llamado `ventas.csv`.

```csv
sucursal,ticket,producto,centavos
Centro,101,Refresco,2000
Centro,101,Leche,2850
Centro,102,Pan,1800
Norte,101,Cafe,3600
```

Instala la [terminal de DuckDB](https://duckdb.org/install/) y abre una terminal del sistema en la carpeta del archivo. Ejecuta `duckdb` para iniciar una sesión en memoria. Pega la siguiente consulta en el indicador de DuckDB.

```sql
CREATE VIEW ventas AS
SELECT *
FROM read_csv('ventas.csv');
```

Escribe `.tables` en su propia línea, sin punto y coma. Después ejecuta `DESCRIBE ventas;` y comprueba que `centavos` tenga un tipo numérico. La [lectura de CSV](https://duckdb.org/docs/stable/data/csv/overview.html) infiere los tipos a partir del contenido. Si tu archivo real mezcla importes con símbolos de moneda, revisa esa columna antes de sumar.

## Encuentra la unidad correcta

```sql
SELECT
  count(*) AS filas,
  count(DISTINCT ticket) AS folios
FROM ventas;
```

Obtendrás cuatro filas y dos folios. El primer conteo incluye el refresco y la leche por separado. El segundo junta las compras con folio 101 de Centro y Norte. La pista está en la columna `sucursal`. En este ejemplo cada sucursal lleva su propia numeración.

Agrupa primero los productos de una misma compra. Luego calcula el número de tickets y el importe del día.

```sql
WITH compras AS (
  SELECT sucursal, ticket,
         sum(centavos) AS total
  FROM ventas
  GROUP BY sucursal, ticket
)
SELECT
  count(*) AS tickets,
  sum(total) / 100 AS pesos
FROM compras;
```

El resultado es **tres tickets y 102,50 pesos**. Puedes comprobarlo a mano. La primera compra suma 48,50 pesos, la segunda 18 y la tercera 36.

## Pon a prueba la regla

Agrega la línea `Norte,101,Pan,1800` al final del CSV, guarda y vuelve a ejecutar la última consulta. La vista lee el archivo actualizado. El importe debe subir a 120,50 pesos y el número de compras debe quedarse en tres.

Ahora cambia solo el folio de esa última línea a 102. El importe seguirá igual, pero contarás cuatro compras. Esa pequeña prueba separa dos errores frecuentes en un reporte. Puedes sumar bien el dinero y, aun así, calcular mal el ticket promedio.

Antes de reutilizar la consulta con otro sistema, averigua cuándo se reinicia la numeración. Si cada caja vuelve al folio 1 por la mañana, necesitarás incluir también la caja y la fecha en la agrupación.
