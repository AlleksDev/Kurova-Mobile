# Kurova-Mobile

Aplicación Android e iOS con MVVM por funcionalidad y arquitectura limpia.

Cada funcionalidad en lib/features agrupa domain, data, presentation y di. Los servicios transversales viven en lib/core y la interfaz común en lib/shared. Las entradas ui y src-tauri quedan preparadas para integrar Leptos y Tauri.

## Estado inicial

Sólo se incluye la estructura de paquetes Rust. Las entradas están vacías y todavía no se ejecutan funciones de producto.

## Verificación

Con rustup y el compilador nativo de la plataforma instalados, ejecutar desde la raíz.

~~~sh
cargo fmt --all --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
~~~

## Ramas

La rama main conserva la base estable. Integrar cada rama feature/* en develop mediante revisión antes de preparar una entrega a main.
