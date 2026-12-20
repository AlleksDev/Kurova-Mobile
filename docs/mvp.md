# Kurova · bitácora local y respaldo

## Qué se guarda

El dominio trabaja en gramos enteros y milisegundos UTC. Cambiar entre kg y lb solo cambia la presentación. Los campos sin confirmar son temporales. La sesión activa y sus series confirmadas sobreviven al cierre. La preferencia de descanso, la rutina, el gimnasio y la unidad son locales. El servidor solo recibe el historial terminado tras la activación voluntaria.

## Rutinas y sesiones

- Rutinas permite crear, editar, ordenar y eliminar planes locales. El nombre admite hasta 60 caracteres. Si se omite, el primer movimiento y la cantidad restante forman el título. El calendario usa siete bits, con lunes en el primero. Cero indica horario libre. Inicio prioriza las rutinas de hoy y muestra hasta dos de la biblioteca cuando no hay coincidencias.
- Cada plan lleva hasta 12 ejercicios diferentes con objetivos de 1 a 50 series, de 1 a 999 repeticiones, hasta 1 000 kg de carga externa y de 0 a 600 segundos de descanso. Rige un máximo de 200 series por sesión. Los valores iniciales son tres series y la última carga y repeticiones disponibles, con 0 kg y 10 repeticiones como alternativa.
- En el editor, los cambios quedan en el borrador hasta guardar la rutina. La ficha abierta desde una rutina ya guardada permite cambiar directamente sus objetivos. Los borradores no sobreviven a cerrar el proceso. La flecha de regreso solicita confirmación si se descartan cambios.
- Iniciar copia la rutina al entrenamiento en curso. Sustituir un ejercicio durante la sesión actualiza solo esa copia y mantiene los registros ya realizados. El botón de la casilla propone registrar las series restantes con sus valores previstos y pide confirmación. Para cargas diferentes usa Registrar serie en la ficha. Desde ahí puedes corregir o borrar series. Abre la fila de series y descanso para ajustar los objetivos. Guardar objetivos modifica solo la meta. El descanso empieza al registrar y corre independientemente de las pausas. También puedes iniciarlo manualmente si dura entre 1 y 600 segundos. Al terminar o cancelarlo se habilita de nuevo el botón de inicio. No hay avisos con la aplicación cerrada.
- Historial agrupa por sesión con fecha local, título y duración activa. Las pausas quedan fuera. Se guardan solo las series efectivamente registradas. Se muestran 12 entrenamientos por página. La biblioteca de rutinas, el tema, la sede y los objetivos son locales. Las sesiones anteriores sin metadatos se muestran como entrenamiento libre y conservan el intervalo original.

El volumen suma gramos por repeticiones y después convierte a la unidad elegida. El peso corporal sin carga adicional suma cero al volumen. No se generan recomendaciones médicas.

## Progreso por ejercicio

[Inicio](progreso.png) reúne las sesiones y el tiempo activo en el calendario semanal. La gráfica aparece tras finalizar el primer entrenamiento. Elige un ejercicio y toca una barra o actívala con el teclado para ver el valor de esa fecha y la diferencia frente a la sesión anterior de la gráfica.

- Se toman hasta cuatro sesiones terminadas con ese ejercicio hasta el domingo de la semana elegida, aunque pertenezcan a semanas anteriores. La ficha usa el historial completo como punto de partida. Los días sin entrenamiento quedan fuera.
- **Peso** muestra la carga máxima de una serie. **Reps** suma las repeticiones. **Volumen** suma el producto del peso y las repeticiones de cada serie. Los pesos se convierten a kg o lb al presentar los resultados.
- En los ejercicios sin carga externa se abre Reps. Si el usuario elige Peso o Volumen y todos los valores son cero, se explica el motivo. Una primera sesión se muestra sin inventar una variación.

La [proyección](../lib/features/workout/presentation/src/state/progress.rs) agrupa las series de la bitácora local. Inicio y la ficha comparten el [componente de gráfica](../lib/features/workout/presentation/src/screens/chart.rs). No se guarda una copia de los totales ni se consulta la red para dibujarla.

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

El registro de opciones de la versión 2 incorpora plans, live, dark y notes. Las versiones anteriores se leen con un mapa de notas vacío. Mis anotaciones admite hasta 500 caracteres por ejercicio y se comparte entre rutinas del mismo dispositivo. Guardar el campo vacío elimina la nota. En la aplicación nativa las notas quedan en la base cifrada y se excluyen del respaldo remoto. El cliente convierte la antigua lista routine al leerla y la consolida al siguiente guardado. La sesión cerrada incorpora routine y paused_ms opcionales. El respaldo conserva esos campos y omite los ausentes. Actualiza la API antes de habilitar sincronización de clientes nuevos para evitar perder los metadatos en servidores antiguos.

## Criterios visuales

En [claro](progreso-claro.png) y [oscuro](progreso.png) el fondo distingue las superficies. Los paneles llevan radios de 4 y 6 px, sin sombras inferiores. Las selecciones tienen un contorno fino uniforme y el foco de teclado conserva un trazo visible. Se mantienen Manrope y los cortes inclinados de Agarre. El azul sólido destaca el botón principal y la barra interactiva seleccionada.

El diseño de barras retoma la gráfica de la landing. Los [indicadores de Hevy](https://www.hevyapp.com/use-cases/5x5-app/) orientaron la selección de métricas. Una sola escala por vista permite comparar valores en la misma unidad. En la [ficha de sesión](ejercicio.png) se priorizan la ilustración, la serie actual y el registro, siguiendo las capturas aportadas, el [registro de series de Hevy](https://www.hevyapp.com/es/funciones/series-y-repeticiones/) y la [referencia de Forge](https://dribbble.com/shots/27657680-Forge-Workout-App-UI).

Aplicación de las [leyes de Hick, Fitts y proximidad](https://lawsofux.com/laws/) en la interfaz

- Durante la sesión, peso y repeticiones quedan a mano. El ajuste de objetivos, la evolución y las notas se despliegan cuando se necesitan. En planificación se muestran los cuatro campos porque definirlos es la tarea principal.
- Toda la superficie de cada campo activa la edición. El botón de registro ocupa el ancho disponible y mide entre 46 y 52 px de alto. Las barras se pueden pulsar a lo largo de toda su columna. Se tomó como referencia el [tamaño táctil recomendado por W3C](https://www.w3.org/WAI/WCAG22/Understanding/target-size-enhanced.html).
- Se agrupan el reloj, la ilustración y el nombre, y se dejan de 8 a 12 px entre campos relacionados. La [vista compacta](ejercicio-claro.png) reduce la ilustración para mantener accesible el registro. La [lista de la sesión](sesion.png) conserva el progreso por ejercicio.

Los 12 SVG de [Open Exercise Art / Alex Mollard](https://github.com/AlexMollard/Open-Exercise-Art) se conservan sin modificar. Ver [atribución y revisión de origen](../ui/assets/exercises/ATTRIBUTION.md) y [licencia CC BY-SA 4.0](../ui/assets/exercises/LICENSE-ARTWORK.md). El catálogo usa el nombre del ejercicio para resolver cada imagen. Los iconos de controles son SVG locales de Lucide.

## Pruebas

La prueba scripts/smoke.cjs usa datos sintéticos en Chrome aislado a 320, 390, 768 y 1366 px. Cubre plantillas, edición, regreso, corrección de series, persistencia, sustitución, eliminación, cambio de tema y unidad, semanas y 25 sesiones para paginación. También verifica la gráfica con ratón y teclado, la cuenta atrás manual, la persistencia de anotaciones y que el botón de registro y las fechas de la gráfica entren en la primera pantalla móvil. Las capturas web usan datos sintéticos. El intercambio con PostgreSQL local usa dos bases cifradas independientes. No incluye el proveedor de autenticación real.

En el APK ARM64 de depuración se creó una rutina sin nombre en el emulador Android, se abrió la [ficha de sentadilla](android-ejercicio.png) y se [registró una serie](android-serie.png) de 45 kg × 10. Tras volver con Atrás del sistema y finalizar con ejercicios pendientes, [Inicio](android-progreso.png) mostró una sesión y una única barra de 45 kg.

La prueba previa del primer incremento en emulador Android verificó que una serie de 72,5 kg × 8 sobrevivía a un cierre forzado y una actualización. Las capturas android-sesion.png, android-historial.png e inicio-oscuro.png corresponden a esa interfaz anterior.

## Verificación pendiente

Medir con 10 000 series. La paginación limita el contenido renderizado y la bitácora aún se reconstruye completa por comando. Probar dispositivos reales, lector de pantalla, texto grande, pérdida de clave y retorno del proveedor de identidad. No se ha desplegado el servicio.
