# Kurova Mobile · bitácora de fuerza

Inicio muestra el saludo y la semana. Prioriza la sesión abierta y permite elegir o iniciar la próxima rutina. La gráfica reúne el peso máximo, las repeticiones y las series como porcentajes de sus máximos visibles. Toca una fecha para consultar los valores y el volumen. Puedes ver 12 sesiones, 30 o todo el historial.

En Perfil encontrarás el calendario de actividad y los totales. Toca un día para ver sus sesiones. El lápiz junto a las iniciales permite editar el nombre y una meta opcional de días activos por semana. Ajustes reúne unidades, apariencia, descanso, sede y respaldo.

En Rutinas puedes crear planes con nombre, días, objetivo y descripción opcionales. Gestionar rutina permite duplicar o eliminar una plantilla. Busca ejercicios por nombre, equipo o grupo muscular. Abre un ejercicio para ampliar su ilustración y elegir peso, repeticiones, series y descanso. Guarda la plantilla y pulsa Iniciar rutina. Durante la sesión pulsa una fila para registrar o corregir series, iniciar el descanso o guardar una anotación local. Cambiar sustituye el ejercicio en la sesión sin modificar la plantilla. Al finalizar, Historial muestra fecha y duración. Ajustes permite seleccionar kg o lb y el tema del sistema, claro u oscuro.

[Análisis de las seis referencias y plan de implementación](docs/plan-implementacion.md) · [Rutina](docs/rutina.png) · [Guía de uso y arquitectura](docs/mvp.md) · [Panel semanal](docs/progreso.png) · [Perfil](docs/perfil.png) · [Sesión](docs/sesion.png) · [Ficha](docs/ejercicio.png)

## Desarrollo

Instala Rust 1.100.1 con el compilador nativo de tu plataforma, los requisitos de Tauri 2, Trunk y wasm-bindgen-cli de la versión indicada por Cargo.lock. En Windows se necesita WebView2.

```powershell
rustup target add wasm32-unknown-unknown
Set-Location ui
trunk build
Set-Location ..
cargo run --locked -p kurova-native --features shell --bin kurova
```

Para revisar la interfaz en navegador ejecuta `trunk serve` en ui, en localhost. La vista web de depuración guarda muestras en localStorage, separadas de la base nativa. La versión de distribución requiere el puente nativo. Usa datos sintéticos durante este hito. SQLCipher cifra el perfil nativo. En Windows se requiere Perl nativo, por ejemplo Strawberry Perl, para construir OpenSSL. La primera compilación puede tardar varios minutos. Se conserva el archivo anterior guest.sqlite si existe. Puedes consultar los detalles de [migración](docs/mvp.md).

## Android ARM64

El proyecto está en src-tauri/gen/android. No sobrescribas el proyecto con android init, contiene los adaptadores Kotlin de este incremento. Instala JDK, SDK Android 36, NDK, Node y el objetivo aarch64-linux-android de Rust. Con ANDROID_HOME, NDK_HOME y JAVA_HOME definidos ejecuta desde la raíz móvil en PowerShell 7.

```powershell
rustup target add aarch64-linux-android wasm32-unknown-unknown
./scripts/android.ps1
```

El script instala la CLI en target/tools, verifica la huella del AAR de SQLCipher y compila el APK de depuración. Usa los mismos valores de KUROVA_API, KUROVA_PLACES, KUROVA_ISSUER y KUROVA_CLIENT en Rust y Gradle al compilar. Todos son opcionales para uso local. Usa URLs HTTPS en dispositivos y un cliente público de AppAuth con redirección mx.kurova.training:/oauth2redirect. El flujo Android usa código de autorización con PKCE y navegador del sistema. El token de acceso se mantiene en memoria. Al reiniciar o expirar vuelve a iniciar sesión. Falta renovación automática, enlaces verificados y prueba con proveedor real. La integración iOS requiere macOS, Xcode, generación del proyecto y pruebas de Keychain.

La búsqueda de gimnasios consulta el servicio de lugares solo bajo petición. Acepta las coordenadas aproximadas de un punto público. El nombre también puede guardarse sin conexión.

## Respaldo opcional

Para las pruebas de escritorio define KUROVA_API con la URL base HTTPS sin ruta de sincronización y KUROVA_TOKEN con el token de una cuenta de prueba. Se admite http://127.0.0.1:8091 para desarrollo. Tras finalizar, entra a Ajustes, comprueba el destino y confirma el envío. Sin configuración no se ofrece respaldo ni se contacta al servidor. La primera sincronización fija servidor y propietario en el perfil. No se admite cambiar de propietario en la misma base. El interruptor automático es opcional. La sincronización envía sesiones cerradas y recupera las remotas.

La API se configura en su propio repositorio. Prueba con una cuenta desechable vacía y la API en ejecución. El último comando escribe una sesión sintética, reintenta el intercambio, comprueba que la cola se vacíe y restaura el historial en una segunda base cifrada.

```powershell
./scripts/check-architecture.ps1
cargo fmt --all --check
cargo test --locked -p kurova-workout-presentation -p kurova-workout-domain -p kurova-catalog-domain -p kurova-workout-data
cargo test --locked -p kurova-workout-data backup_roundtrip -- --ignored
```

Consulta [decisiones del MVP](docs/mvp.md) y [límites entre paquetes](docs/ARCHITECTURE.md).

### Prueba visual opcional

Con Node, Chrome y Playwright disponibles en desarrollo, después de compilar ui en modo depuración, ejecuta desde la raíz del repositorio móvil.

```powershell
npm.cmd install --no-save --no-package-lock playwright
node scripts/smoke.cjs
```

Se usa un perfil temporal, un servidor en loopback y cuatro tamaños de ventana. Las capturas se guardan en target. El recorrido cubre varias rutinas, navegación de regreso, cambio temporal de ejercicio, doble toque, semanas, comparación de sesiones, descanso, notas, corrección de series, conversión e historial paginado. Es una prueba del cliente web de desarrollo. La persistencia SQLite se verifica con la prueba Rust reopen.
