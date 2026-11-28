# Hoja de ruta del port a Rust

## Estado actual

El repositorio contiene el launcher Rust/WASM y un modo de compatibilidad que carga un HTML de cliente elegido localmente. **Todavía no contiene el motor del juego reimplementado en Rust.**

El archivo 26.3-wasm.html analizado es un build empaquetado, no un proyecto fuente. El inventario disponible en el workspace EaglerCraft-DECOMP identifica tres módulos TeaVM/WebAssembly GC (main, mesh y server) y paquetes de recursos EPK. También documenta que no se encontraron fuentes Java, secciones DWARF ni source maps que reconstruyan de forma directa los métodos originales.

Por eso no se debe intentar traducir el HTML entero a Rust ni escribir sobre el WASM compilado como si fuera código fuente.

## Fases

### 0. Launcher y publicación — implementado

- Rust compilado a wasm32-unknown-unknown.
- Interfaz web independiente del cliente de juego.
- Selección local del HTML de cliente.
- Deploy reproducible de Pages desde GitHub Actions.
- El cliente no forma parte del bundle de cada actualización.

### 1. Recuperar una base de código reproducible — pendiente

Antes de migrar la lógica hacen falta los archivos fuente del cliente, su versión exacta, instrucciones de compilación y avisos/licencias aplicables. Un inventario de strings o una descompilación parcial no sustituye los métodos originales.

### 2. Definir límites de módulos — pendiente

Cuando exista el código fuente, separar las responsabilidades en crates pequeños. Una posible división es:

- protocol: formatos de paquetes y compatibilidad de red.
- world: bloques, estados, chunks y datos de mundo.
- simulation: entidades, física, colisiones y ticks.
- render: recursos gráficos, meshes y renderizado.
- client: entrada, interfaz, cámara, inventario y ciclo de vida.
- web: integración del cliente Rust con Canvas/WebGL/WebGPU y APIs del navegador.

No crear estos crates vacíos antes de tener una primera responsabilidad real para cada uno.

### 3. Migrar por sistemas, no en un solo bloque — pendiente

Para cada sistema:

1. Documentar el comportamiento actual del cliente original.
2. Implementar el equivalente Rust detrás de una interfaz estrecha.
3. Añadir pruebas de unidades y datos de referencia.
4. Comparar resultados con el cliente original.
5. Activar el reemplazo solo cuando pase las pruebas.
6. Mantener el modo de compatibilidad hasta completar la migración.

### 4. Sustituir el runtime de compatibilidad — pendiente

Cuando el cliente Rust cubra el arranque, mundo, renderizado, entrada y red necesarios, el launcher podrá iniciar ese runtime directamente. El cargador HTML se puede conservar temporalmente como modo de comparación y respaldo.

## Reglas para que siga siendo actualizable

- No editar los archivos generados dentro de dist/, pkg/ o target/.
- Mantener la lógica Rust en src/ y dividir el motor en crates cuando se recupere el código fuente.
- Mantener el workflow de Pages separado del código del juego.
- No añadir el HTML gigante del cliente a cada commit.
- Cada migración debe tener pruebas y un commit independiente.
