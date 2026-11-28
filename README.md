# EaglerRust

**Primer hito: shell web compilado desde Rust + cargador de compatibilidad para Eaglercraft 26.3.**

> Estado honesto: esto todavía no es una reimplementación completa del motor de Minecraft/Eaglercraft en Rust. El cliente 26.3 proporcionado es un HTML compilado con TeaVM/WebAssembly GC; no incluye el árbol de código Java original. El proyecto ya compila su propia aplicación Rust a WebAssembly y puede abrir ese cliente como runtime de compatibilidad.

## Qué funciona ahora

- Interfaz web pequeña compilada desde Rust con wasm-bindgen y web-sys.
- Selector local para abrir un archivo HTML o HTM de Eaglercraft.
- El archivo seleccionado se abre desde un Blob URL dentro de un iframe; no se sube al repositorio ni se envía a un servidor.
- Se puede cambiar o cerrar el cliente sin reconstruir el launcher.
- GitHub Actions compila el Rust/WASM y publica dist/ en GitHub Pages al hacer push a main.

El runtime del juego seleccionado sigue siendo el cliente original. El Rust actual controla el launcher y el ciclo de carga; no modifica la lógica interna del WASM de Eaglercraft.

## Ejecutar en Pages

Abre la GitHub Page del repositorio y pulsa **Seleccionar cliente HTML**. Selecciona tu archivo 26.3-wasm.html desde el dispositivo. Para cambiar de versión, usa **Cambiar cliente** y elige otro HTML.

El archivo de juego no está incluido en Git porque pesa aproximadamente 65 MiB y así las actualizaciones del launcher siguen siendo pequeñas. Cada persona selecciona el archivo localmente.

## Desarrollo local

Requisitos: Rust estable, el target wasm32-unknown-unknown y wasm-pack.

~~~bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --locked
wasm-pack build --target web --release --out-dir dist/pkg
~~~

Sirve la raíz del proyecto mediante un servidor HTTP estático y abre index.html. No abras la página con file://.

## Estructura

~~~text
.
├── .github/workflows/pages.yml  # build Rust/WASM y deploy de Pages
├── docs/PORTING_ROADMAP.md      # fases para migrar el motor real
├── src/
│   ├── lib.rs                   # punto de entrada WASM
│   └── runtime.rs               # carga/cambio/cierre del HTML de juego
├── Cargo.toml
└── index.html                   # shell de Pages
~~~

Los archivos generados (dist/, pkg/ y target/) no se versionan. Edita src/ y el workflow; Actions genera los artefactos en cada publicación.

## Qué hace falta para el port real

Para reemplazar el runtime original por uno Rust se necesita el código fuente del cliente y una reconstrucción verificable de sus sistemas. El HTML compilado conserva módulos Wasm y algunos nombres de clases, pero no ofrece los cuerpos de los métodos Java ni un mapa completo de símbolos a funciones. Consulta la hoja de ruta en docs/PORTING_ROADMAP.md.

Antes de publicar un cliente o recursos de terceros, verifica que tienes derecho a redistribuirlos. EaglerRust no descarga ni incorpora automáticamente esos archivos.
