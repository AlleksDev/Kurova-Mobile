# Kurova · bitácora local y respaldo

## Qué se guarda

El dominio trabaja en gramos enteros y milisegundos UTC. Cambiar entre kg y lb solo cambia la presentación. Los campos sin confirmar son temporales. La sesión activa y sus series confirmadas sobreviven al cierre. La preferencia de descanso, la rutina, el gimnasio y la unidad son locales. El servidor solo recibe el historial terminado tras la activación voluntaria.

La rutina actual es una lista ordenada de hasta 12 ejercicios. Se pueden seleccionar manualmente o partir de dos plantillas. La rutina se guarda explícitamente. En Sesión se cambia de ejercicio mediante la tira superior, el selector o la búsqueda por alias. Deshacer pide confirmación. El tiempo de sesión descuenta las pausas. El descanso usa una fecha límite independiente y continúa si se pausa la sesión. Se recalcula al volver a la vista. No hay avisos del sistema con la app cerrada.

Historial muestra semana local, carga máxima por ejercicio, volumen externo acumulado y detalle de cada sesión. El volumen suma gramos por repeticiones y después convierte a la unidad elegida. El peso corporal sin carga adicional suma cero al volumen. No se generan recomendaciones médicas.

## Límites de código

- ui usa core/di para inyectar el cliente de entrenamiento y el selector independiente de lugares. El selector comparte el nombre elegido mediante una señal. El módulo de lugares no recibe credenciales de entrenamiento.
- workout/presentation renderiza señales y llama a Log. El puerto Repository recibe una acción y la revisión esperada. workout/data traduce DTO y envía el comando por IPC. El adaptador Rust ejecuta apply con fecha e identificador inyectados. Los paquetes de dominio no importan dependencias externas. Las vistas de rutina, ajustes, actividad e historial son proyecciones del agregado de entrenamiento en este incremento.
- El cliente de navegador solo sirve en debug para pruebas con datos ficticios en localStorage. La aplicación nativa usa Tauri y SQLCipher. No hay conexión de la WebView a PostgreSQL.

## Persistencia y migración

[001](../lib/features/workout/data/src/datasources/001.sql) define preferencias y sesiones. [002](../lib/features/workout/data/src/datasources/002.sql) añade opciones, outbox, vínculo y cursor. El primer arranque nativo genera una clave de 32 bytes. En Windows se guarda en el almacén de credenciales, en iOS se selecciona el adaptador Apple de keyring y en Android se envuelve con AES-GCM mediante Android Keystore. La apertura verifica cipher_version y exige una clave válida. La ruta de Android desactiva el respaldo automático de la aplicación.

Si existe guest.sqlite v1, sqlcipher_export copia el contenido a un archivo temporal, comprueba su apertura y el número de sesiones y después lo renombra a guest-v2.sqlite. **La copia antigua sigue sin cifrar.** No se borra automáticamente. Antes de retirar la copia y sus archivos auxiliares verifica el historial migrado con la aplicación cerrada y conserva un respaldo protegido. Si se pierde la clave, no se genera otra sobre una base ya existente.

## Respaldo

La primera sincronización verifica la identidad contra GET /v1/sync/identity, vincula la URL y el UUID obtenido y encola sesiones previas. Los cierres posteriores encolan la operación en la misma transacción que la sesión. Cada UUID de sesión identifica una creación inmutable. Solo applied o duplicate eliminan la operación de la cola. Ante un fallo parcial se puede reintentar. Una identidad distinta no puede importar ni exportar en el mismo perfil vinculado.

Las páginas de pull se aplican junto al cursor. Ante 410 se vuelve a leer desde el inicio. Los registros idénticos se omiten. Una colisión de contenido interrumpe el intercambio sin sobrescribir la copia local. El control de sincronización automática es opcional. Al activarlo se inicia el intercambio, se reintenta al terminar y cada dos minutos en Inicio sin entrenamiento abierto. No existe tarea persistente del sistema con la aplicación cerrada. Quedan pendientes la resolución visual de conflictos, múltiples perfiles locales y las ediciones remotas.

## Criterios visuales

La tarjeta de Agarre se usa como recurso de fondo recortado al atleta y el disco. Barlow Condensed se reserva a titulares, Manrope a controles y cantidades. Los radios de 9 y 14 px, el contraste y las superficies viven en ui/theme.css. Se eliminan los marcos repetidos de los días de la semana. Los SVG locales de [Lucide](https://lucide.dev/guide/) mantienen el trazo del kit sin cargar una fuente de iconos ni un paquete JavaScript en ejecución.

Las [preferencias de Hevy](https://www.hevyapp.com/features/workout-settings/) y su [guía en español](https://help.hevyapp.com/hc/es/articles/45310273244823-Hevy-Trainer-explicaci%C3%B3n-del-ajuste-Duraci%C3%B3n-del-temporizador-de-descanso) inspiraron el descanso configurable. El [temporizador de Dribbble](https://dribbble.com/shots/4620241-Workout-Timer) prioriza el intervalo. En Kurova se conservan dos relojes pequeños para que siga destacando la carga. Se mantienen el foco visible, los errores junto a los campos, el movimiento reducido y los estados de carga.

Los 12 pictogramas lift0 a lift11 son esquemas vectoriales propios vinculados al orden del catálogo. Son ayudas de identificación, no instrucciones técnicas. Al cambiar el orden del catálogo se deben actualizar sus asociaciones. La [licencia del conjunto externo](https://github.com/hasaneyldrm/exercises-dataset/blob/main/LICENSE) y su [aviso](https://github.com/hasaneyldrm/exercises-dataset/blob/main/NOTICE.md) excluyen los GIF y miniaturas de la licencia MIT. No se distribuyen esos archivos. Antes de integrarlos se requiere comprobar la licencia de Gym visual.

## Verificación pendiente

Medir con 10 000 series y paginar las proyecciones locales. Se sigue reconstruyendo la bitácora completa por comando. Probar dispositivos reales, lector de pantalla, texto grande, interrupciones, pérdida de clave y retorno del proveedor de identidad. No se ha desplegado el servicio.

## Comprobación local del MVP

En un emulador Android, con APK de depuración ARM64 y perfil de invitado, se guardó una serie de press de banca de 72,5 kg × 8. Se forzó el cierre y se instaló la actualización conservando datos. Al abrir, la [sesión recuperada](android-sesion.png) mostró una serie y el tiempo transcurrido. Al finalizar, el [historial](android-historial.png) mostró una sesión, una serie y 580 kg de volumen. MainActivity reserva el espacio de las barras y recortes del sistema incluso si la WebView informa márgenes CSS de cero.

La prueba de navegador cubrió 320, 390, 768 y 1366 píxeles de ancho, incluidos [Inicio en modo oscuro](inicio-oscuro.png), rutina, validación, doble toque, descanso, recarga y conversión a libras. El intercambio de respaldo se verificó con PostgreSQL local, credenciales de prueba y dos bases cifradas independientes. Esta prueba no cubre el navegador de autenticación del proveedor.
