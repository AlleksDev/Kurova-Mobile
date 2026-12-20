# Kurova · bitácora local y respaldo

## Qué se guarda

El dominio trabaja en gramos enteros y milisegundos UTC. Cambiar entre kg y lb solo cambia la presentación. Los campos sin confirmar son temporales. La sesión activa y sus series confirmadas sobreviven al cierre. La preferencia de descanso, la rutina, el gimnasio y la unidad son locales. El servidor solo recibe el historial terminado tras la activación voluntaria.

## Rutinas y sesiones

- Rutinas permite crear, editar, ordenar y eliminar planes locales. El nombre admite hasta 60 caracteres. Si se omite, el primer movimiento y la cantidad restante forman el título. El calendario usa siete bits, con lunes en el primero. Cero indica horario libre. Inicio prioriza las rutinas de hoy y muestra hasta dos de la biblioteca cuando no hay coincidencias.
- Cada plan lleva hasta 12 ejercicios diferentes con objetivos de 1 a 50 series, de 1 a 999 repeticiones, hasta 1 000 kg de carga externa y de 0 a 600 segundos de descanso. Rige un máximo de 200 series por sesión. Los valores iniciales son tres series y la última carga y repeticiones disponibles, con 0 kg y 10 repeticiones como alternativa.
- En el editor, los cambios quedan en el borrador hasta guardar la rutina. La ficha abierta desde una rutina ya guardada permite cambiar directamente sus objetivos. Los borradores no sobreviven a cerrar el proceso. La flecha de regreso solicita confirmación si se descartan cambios.
- Iniciar copia la rutina al entrenamiento en curso. Sustituir un ejercicio durante la sesión actualiza solo esa copia y mantiene los registros ya realizados. El botón de la casilla propone registrar las series restantes con sus valores previstos y pide confirmación. Para cargas diferentes usa Registrar serie en la ficha. Desde ahí puedes corregir o borrar series. Guardar objetivos modifica solo la meta. El descanso empieza al registrar y corre independientemente de las pausas. No hay avisos con la aplicación cerrada.
- Historial agrupa por sesión con fecha local, título y duración activa. Las pausas quedan fuera. Se guardan solo las series efectivamente registradas. Se muestran 12 entrenamientos por página. La biblioteca de rutinas, el tema, la sede y los objetivos son locales. Las sesiones anteriores sin metadatos se muestran como entrenamiento libre y conservan el intervalo original.

El volumen suma gramos por repeticiones y después convierte a la unidad elegida. El peso corporal sin carga adicional suma cero al volumen. No se generan recomendaciones médicas.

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

### Compatibilidad

El registro de opciones de la versión 2 incorpora plans, live y dark. El cliente convierte la antigua lista routine al leerla y la consolida al siguiente guardado. La sesión cerrada incorpora routine y paused_ms opcionales. El respaldo conserva esos campos y omite los ausentes. Actualiza la API antes de habilitar sincronización de clientes nuevos para evitar perder los metadatos en servidores antiguos.

## Criterios visuales

[Inicio](progreso.png) prioriza la semana, los acumulados y el siguiente entrenamiento. Los ejemplos proporcionados de Smart Fit muestran la frecuencia y el acceso a rutinas. Aquí el encabezado usa Manrope y el corte inclinado de Agarre. Los radios son de 4 y 6 px. El azul sólido queda para acciones. Ajustes ofrece Sistema, Claro y Oscuro. El CSS adapta el contraste de los trazos SVG al tema.

La [biblioteca de Hevy](https://help.hevyapp.com/hc/es/articles/36011518408983-C%C3%B3mo-acceder-y-utilizar-la-biblioteca-de-rutinas-y-programas-de-Hevy) distingue edición, sustitución y descanso. En Kurova se separan la plantilla y la copia de trabajo. El [registro de series](https://www.hevyapp.com/use-cases/fitness-log/) y la [referencia de Dribbble](https://dribbble.com/shots/23602753-Workout-Tracker-Exercise-Log-and-Rep-Counter-App-Design) inspiraron la [ficha](ejercicio.png). Separar detalle y lista mantiene el progreso visible durante la [sesión](sesion.png) sin repetir cuatro campos por fila. La pantalla compacta reduce la imagen antes de quitar campos. Los controles principales siguen la [referencia de tamaño táctil de W3C](https://www.w3.org/WAI/WCAG22/Understanding/target-size-enhanced.html). Los días usan siete columnas compactas.

Los 12 SVG de [Open Exercise Art / Alex Mollard](https://github.com/AlexMollard/Open-Exercise-Art) se conservan sin modificar. Ver [atribución y revisión de origen](../ui/assets/exercises/ATTRIBUTION.md) y [licencia CC BY-SA 4.0](../ui/assets/exercises/LICENSE-ARTWORK.md). El catálogo usa el nombre del ejercicio para resolver cada imagen. Los iconos de controles son SVG locales de Lucide.

## Pruebas

La prueba scripts/smoke.cjs usa datos sintéticos en Chrome aislado a 320, 390, 768 y 1366 px. Cubre plantillas, edición, regreso, corrección de series, persistencia, sustitución, eliminación, cambio de tema y unidad, semanas y 25 sesiones para paginación. Las capturas enlazadas corresponden a esta prueba. El intercambio con PostgreSQL local usa dos bases cifradas independientes. No incluye el proveedor de autenticación real.

En el APK ARM64 actualizado, un emulador Android abrió la [ficha de sentadilla](android-ejercicio.png) y volvió mediante Atrás del sistema. Al guardar sin nombre se mantuvieron el día y los tres ejercicios de la plantilla.

La prueba previa del primer incremento en emulador Android verificó que una serie de 72,5 kg × 8 sobrevivía a un cierre forzado y una actualización. Las capturas android-sesion.png, android-historial.png e inicio-oscuro.png corresponden a esa interfaz anterior.

## Verificación pendiente

Medir con 10 000 series. La paginación limita el contenido renderizado y la bitácora aún se reconstruye completa por comando. Probar dispositivos reales, lector de pantalla, texto grande, pérdida de clave y retorno del proveedor de identidad. No se ha desplegado el servicio.
