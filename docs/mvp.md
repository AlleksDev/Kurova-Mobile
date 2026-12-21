# Kurova · bitácora local y respaldo

[Decisiones de interfaz, comparaciones y plan de implementación](plan-implementacion.md)

## Qué se guarda

El dominio trabaja en gramos enteros y milisegundos UTC. Cambiar entre kg y lb solo cambia la presentación. Los campos sin confirmar son temporales. La sesión activa y sus series confirmadas sobreviven al cierre. La preferencia de descanso, la rutina, el gimnasio y la unidad son locales. El servidor solo recibe el historial terminado tras la activación voluntaria.

## Rutinas y sesiones

- Rutinas permite crear, editar, ordenar y eliminar planes locales. El nombre admite hasta 60 caracteres. Si se omite, el primer movimiento y la cantidad restante forman el título. El calendario usa siete bits, con lunes en el primero. Cero indica horario libre. En el [editor](editor.png), Organizar muestra los controles para quitar y mover ejercicios. Objetivo y descripción permite escoger una de cinco categorías o dejarla vacía y escribir hasta 240 caracteres. Al guardar se recortan los espacios de los extremos.
- La [ficha](rutina.png) distingue el número de ejercicios, las series por sesión y las series previstas por semana. Esta última cifra suma las series objetivo y multiplica el resultado por la cantidad de días elegidos. Se omite sin horario fijo. Gestionar rutina muestra fechas conocidas, permite preparar un duplicado independiente y confirma antes de eliminar. Al duplicar se copian ejercicios y metadatos descriptivos. El identificador y las fechas se generan solo al guardar.
- Cada plan lleva hasta 12 ejercicios diferentes con objetivos de 1 a 50 series, de 1 a 999 repeticiones, hasta 1 000 kg de carga externa y de 0 a 600 segundos de descanso. Rige un máximo de 200 series por sesión. Los valores iniciales son tres series y la última carga y repeticiones disponibles, con 0 kg y 10 repeticiones como alternativa.
- En el [selector](catalogo.png) busca por nombre, alias, grupo o equipo. La búsqueda combina términos sin exigir tildes. Prueba «máquina piernas» o «sin equipo». En el detalle abre la [guía del movimiento](guia.png). Las descripciones breves identifican la variante ilustrada. El catálogo continúa incluido en la aplicación y funciona en modo avión.
- En el editor, los cambios quedan en el borrador hasta guardar la rutina. La ficha abierta desde una rutina ya guardada permite cambiar directamente sus objetivos. Los borradores no sobreviven a cerrar el proceso. La flecha de regreso solicita confirmación si se descartan cambios.
- Iniciar copia la rutina al entrenamiento en curso. Sustituir un ejercicio durante la sesión actualiza solo esa copia y mantiene los registros ya realizados. El botón de la casilla propone registrar las series restantes con sus valores previstos y pide confirmación. Para cargas diferentes usa Registrar serie en la ficha. Desde ahí puedes corregir o borrar series. Abre la fila de series y descanso para ajustar los objetivos. Guardar objetivos modifica solo la meta. El descanso empieza al registrar y corre independientemente de las pausas. También puedes iniciarlo manualmente si dura entre 1 y 600 segundos. Al terminar o cancelarlo se habilita de nuevo el botón de inicio. No hay avisos con la aplicación cerrada.
- Historial agrupa por sesión con fecha local, título y duración activa. Las pausas quedan fuera. Se guardan solo las series efectivamente registradas. Se muestran 12 entrenamientos por página. La biblioteca de rutinas, el tema, la sede y los objetivos son locales. Las sesiones anteriores sin metadatos se muestran como entrenamiento libre y conservan el intervalo original.

El volumen suma gramos por repeticiones y después convierte a la unidad elegida. El peso corporal sin carga adicional suma cero al volumen. No se generan recomendaciones médicas.

## Inicio y progreso por ejercicio

[Inicio](inicio.png) incluye un saludo según la hora local, la racha vigente y las sesiones y el tiempo activo de la semana elegida. La racha siempre corresponde a hoy. Las flechas cambian la semana y la fecha límite de la gráfica. Con un entrenamiento abierto aparece Continuar sesión, incluso si está en pausa. El avance suma las series de los movimientos actuales hasta su meta individual. Las series extra siguen en el registro.

En la semana actual, sin sesión abierta, Inicio elige primero una rutina de hoy y después la más próxima recorriendo los siete días. En empates mantiene el orden de la biblioteca. Si todas tienen horario libre, propone la primera. Cambiar solo modifica la selección de Inicio. Se conserva al consultar su ficha y volver. La programación se mantiene intacta. Esta sugerencia usa el calendario de la plantilla y puede volver a mostrar una rutina hecha hoy. El historial todavía carece de vínculo estable con una versión del plan.

Con la biblioteca vacía se ofrecen Crear rutina y Entrenamiento libre. En [escritorio](escritorio.png), desde 960 px con historial, se separan entrenamiento y progreso en dos columnas. En pantallas pequeñas la gráfica se consulta desplazando la página.

Consulta el panel completo en [tema oscuro](progreso.png) o [tema claro](progreso-claro.png). Elige un ejercicio. Con una sesión se muestra el registro inicial. A partir de la segunda, desplázate por la gráfica, usa las flechas laterales o enfoca el control y pulsa las flechas del teclado. El selector de rango aparece al superar 12 sesiones y permite ver las últimas 12, las últimas 30 o todas.

- Cada posición horizontal representa una sesión terminada con ese ejercicio. Los intervalos entre puntos son uniformes. Dos sesiones en un día cuentan por separado. Se excluyen los días sin entrenamiento y los borradores.
- El eje vertical expresa cada valor como porcentaje del máximo de **esa métrica en el intervalo visible**. Cambiar el intervalo puede modificar la escala. Coincidir al 100 % significa alcanzar ambos máximos. Una carga siempre nula se mantiene en 0 %. Al cambiar de kg a lb se conservan las proporciones.
- Los tres trazos representan la mayor carga externa de una serie, las repeticiones sumadas y el número de series. Encima se leen los valores originales y el cambio frente al punto previo visible. El volumen de la sesión seleccionada, calculado como suma de peso por repeticiones para ese ejercicio, aparece junto a la fecha.

La [proyección](../lib/features/workout/presentation/src/state/progress.rs) agrupa las series de la bitácora local. Inicio toma sesiones hasta el domingo de la semana consultada. La ficha usa toda la historia disponible del ejercicio. Ambas vistas comparten el [componente](../lib/features/workout/presentation/src/screens/chart.rs), que crea tres trazos SVG y mueve el indicador sin crear un botón por registro. No se consulta la red.

## Perfil y calendario

La quinta pestaña abre Perfil en [modo oscuro](perfil.png) o [modo claro](perfil-claro.png). El [lápiz de Perfil](editar-perfil.png) permite cambiar el nombre y una meta opcional de uno a siete días. Sin meta oculta el indicador. Cada día local entre el lunes actual y hoy cuenta una vez si tiene alguna sesión cerrada con series. El progreso se limita al 100 % y el indicador textual conserva el total real. El botón Ajustes en la esquina superior derecha lleva a apariencia, unidades, descanso, gimnasio y respaldo. Atrás regresa a Perfil. El nombre admite hasta 30 caracteres. Se eliminan los espacios al principio y al final al guardarlo. Dejarlo vacío conserva un saludo genérico. El nombre, la sede y las notas permanecen en el dispositivo.

La [actividad](../lib/features/workout/presentation/src/state/activity.rs) se reconstruye a partir de las sesiones finalizadas. La fecha corresponde al final de la sesión en la zona horaria del dispositivo. Se calcula por fecha civil para respetar los cambios de horario. La racha cuenta días consecutivos distintos hasta hoy o ayer. Una jornada completa sin entrenar corta la racha. Las pausas quedan fuera del tiempo activo.

El calendario muestra diez semanas de lunes a domingo. Los tonos indican el total diario de series en cinco intervalos. El punto identifica hoy y el contorno marca la selección. Toca una celda para ver los entrenamientos y despliega uno para consultar los ejercicios. Con teclado usa arriba y abajo para cambiar de día, izquierda y derecha para cambiar de semana e Inicio y Fin para los extremos. Las flechas de la cabecera permiten consultar períodos anteriores hasta el primer registro.

Las métricas, la racha y el calendario se derivan de la misma bitácora que recibe las sesiones importadas. No se envían totales duplicados. Cuenta y respaldo indica si el almacenamiento es local, existe un destino de respaldo manual o automático o se está sincronizando. La disponibilidad del destino por sí sola no acredita una copia completada. Este cambio conserva el flujo voluntario existente y no habilita un proveedor externo.

## Límites de código

- ui usa core/di para inyectar el cliente de entrenamiento y el selector independiente de lugares. El selector comparte el nombre elegido mediante una señal. El módulo de lugares no recibe credenciales de entrenamiento.
- workout/presentation renderiza señales y llama a Log. El puerto Repository recibe una acción y la revisión esperada. workout/data traduce DTO y envía el comando por IPC. El adaptador Rust ejecuta apply con fecha e identificador inyectados. Los paquetes de dominio no importan dependencias externas. Las vistas de rutina, ajustes, actividad e historial son proyecciones del agregado de entrenamiento en este incremento.
- El cliente de navegador solo sirve en debug para pruebas con datos ficticios en localStorage. La aplicación nativa usa Tauri y SQLCipher. No hay conexión de la WebView a PostgreSQL.

## Persistencia y migración

El comando local de perfil guarda nombre y meta juntos con la revisión esperada. La representación en JSON de las preferencias cifradas incorpora el objetivo y la descripción de cada plan, dos fechas opcionales en milisegundos UTC y la meta semanal del perfil. Al leer formatos previos se aplican cadenas vacías, fechas ausentes y meta desactivada. La edición de un plan legado conserva la fecha de creación desconocida. No hay cambios de tablas, de la API ni del contenido sincronizado.

[001](../lib/features/workout/data/src/datasources/001.sql) define preferencias y sesiones. [002](../lib/features/workout/data/src/datasources/002.sql) añade opciones, outbox, vínculo y cursor. El primer arranque nativo genera una clave de 32 bytes. En Windows se guarda en el almacén de credenciales, en iOS se selecciona el adaptador Apple de keyring y en Android se envuelve con AES-GCM mediante Android Keystore. La apertura verifica cipher_version y exige una clave válida. La ruta de Android desactiva el respaldo automático de la aplicación.

Si existe guest.sqlite v1, sqlcipher_export copia el contenido a un archivo temporal, comprueba su apertura y el número de sesiones y después lo renombra a guest-v2.sqlite. **La copia antigua sigue sin cifrar.** No se borra automáticamente. Antes de retirar la copia y sus archivos auxiliares verifica el historial migrado con la aplicación cerrada y conserva un respaldo protegido. Si se pierde la clave, no se genera otra sobre una base ya existente.

## Respaldo

La primera sincronización verifica la identidad contra GET /v1/sync/identity, vincula la URL y el UUID obtenido y encola sesiones previas. Los cierres posteriores encolan la operación en la misma transacción que la sesión. Cada UUID de sesión identifica una creación inmutable. Solo applied o duplicate eliminan la operación de la cola. Ante un fallo parcial se puede reintentar. Una identidad distinta no puede importar ni exportar en el mismo perfil vinculado.

Las páginas de pull se aplican junto al cursor. Ante 410 se vuelve a leer desde el inicio. Los registros idénticos se omiten. Una colisión de contenido interrumpe el intercambio sin sobrescribir la copia local. El control de sincronización automática es opcional. Al activarlo se inicia el intercambio, se reintenta al terminar y cada dos minutos en Inicio sin entrenamiento abierto. No existe tarea persistente del sistema con la aplicación cerrada. Quedan pendientes la resolución visual de conflictos, múltiples perfiles locales y las ediciones remotas.

### Compatibilidad

El registro de opciones de la versión 2 incorpora plans, live, dark, alias y notes. Las versiones anteriores se leen con el nombre y el mapa de notas vacíos. Mis anotaciones admite hasta 500 caracteres por ejercicio y se comparte entre rutinas del mismo dispositivo. Guardar el campo vacío elimina la nota. En la aplicación nativa las notas quedan en la base cifrada y se excluyen del respaldo remoto. El cliente convierte la antigua lista routine al leerla y la consolida al siguiente guardado. La sesión cerrada incorpora routine y paused_ms opcionales. El respaldo conserva esos campos y omite los ausentes. Actualiza la API antes de habilitar sincronización de clientes nuevos para evitar perder los metadatos en servidores antiguos.

## Criterios visuales

En [claro](progreso-claro.png) y [oscuro](progreso.png) el fondo distingue las superficies. Los paneles llevan radios de 4 y 6 px, sin sombras inferiores. Las selecciones tienen un contorno fino uniforme y el foco de teclado conserva un trazo visible. Se mantienen Manrope y los cortes inclinados de Agarre. Los degradados translúcidos y las dos diagonales de Agarre agrupan el saludo semanal y la identidad local.

Se adaptaron el desglose de [estadísticas de Hevy](https://www.hevyapp.com/features/training-chart/) y la selección diaria del [calendario de GitHub](https://docs.github.com/es/account-and-profile/how-tos/contribution-settings/viewing-contributions-on-your-profile). El [concepto de Tatyana Lappi](https://dribbble.com/shots/27820879-Fitness-Tracking-Dashboard-Light-UI-Mobile-App) muestra la actividad anual junto a marcas personales. En móvil se usan bloques de diez semanas para mantener las fechas pulsables. La [guía de WAI sobre gráficas](https://www.w3.org/WAI/tutorials/images/complex/) orientó la combinación de marcadores, distintos trazos, valores en texto y descripción del punto seleccionado.

En la [ficha de sesión](ejercicio.png) se priorizan la ilustración, la serie actual y el registro, siguiendo las capturas aportadas, el [registro de series de Hevy](https://www.hevyapp.com/es/funciones/series-y-repeticiones/) y la [referencia de Forge](https://dribbble.com/shots/27657680-Forge-Workout-App-UI).

Aplicación de las [leyes de Hick, Fitts y proximidad](https://lawsofux.com/laws/) en la interfaz

- Durante la sesión, peso y repeticiones quedan a mano. El ajuste de objetivos, la evolución y las notas se despliegan cuando se necesitan. En planificación se muestran los cuatro campos porque definirlos es la tarea principal.
- Toda la superficie de cada campo activa la edición. El botón de registro ocupa el ancho disponible y mide entre 46 y 52 px de alto. La gráfica admite desplazamiento y avance de una sesión por vez. Se tomó como referencia el [tamaño táctil recomendado por W3C](https://www.w3.org/WAI/WCAG22/Understanding/target-size-enhanced.html).
- Se agrupan el reloj, la ilustración y el nombre, y se dejan de 8 a 12 px entre campos relacionados. La [vista compacta](ejercicio-claro.png) reduce la ilustración para mantener accesible el registro. La [lista de la sesión](sesion.png) conserva el progreso por ejercicio.

Los 12 SVG de [Open Exercise Art / Alex Mollard](https://github.com/AlexMollard/Open-Exercise-Art) se conservan sin modificar. Ver [atribución y revisión de origen](../ui/assets/exercises/ATTRIBUTION.md) y [licencia CC BY-SA 4.0](../ui/assets/exercises/LICENSE-ARTWORK.md). El catálogo usa el nombre del ejercicio para resolver cada imagen. Los iconos de controles son SVG locales de Lucide.

## Pruebas

La prueba scripts/smoke.cjs usa datos sintéticos en Chrome aislado a 320, 390, 768 y 1366 px. Cubre plantillas, edición, regreso, corrección de series, persistencia, sustitución, eliminación, cambio de tema y unidad, semanas y 25 sesiones para paginación. También verifica 100 sesiones, el cambio de rango, la gráfica con teclado, las flechas del calendario, el regreso a Perfil, texto ampliado en 320 px, la cuenta atrás manual, la persistencia de anotaciones y que el inicio de rutina y el registro de serie sean visibles en las pantallas móviles de prueba. La gráfica se comprueba tras desplazarla a la vista. Cubre además el duplicado independiente, el reordenamiento, la búsqueda por equipo, la guía, el regreso desde una rutina elegida y la persistencia de la meta. Las capturas web usan datos sintéticos. El intercambio con PostgreSQL local usa dos bases cifradas independientes. No incluye el proveedor de autenticación real.

En esta revisión pasaron 16 pruebas de Rust y la validación de dependencias de 77 paquetes. La prueba de respaldo con API y token quedó excluida. Se generaron el ejecutable de Windows y el APK ARM64 de depuración. Se verificó la firma del APK con apksigner. En un emulador temporal API 36.1 se creó una [rutina sin nombre](android-plan.png) para lunes y jueves con tres ejercicios de tres series. La ficha mostró 9 series por sesión y 18 por semana. Tras forzar el cierre se recuperó la [rutina en Inicio](android-retorno.png), sin cuenta. Se observó un intervalo en blanco durante el arranque en frío del emulador de depuración. Falta medir la versión optimizada en un equipo físico.

En una versión ARM64 de depuración anterior se comprobó en emulador Android el [perfil sin sesiones](android-perfil.png). Se guardó un nombre de prueba en Ajustes, se volvió a Perfil con Atrás del sistema y se forzó el cierre de la app. El [saludo al reabrir](android-saludo.png) conservó el nombre sin vincular una cuenta. Esta comprobación no usa el proveedor de identidad.

En la versión anterior del APK ARM64 de depuración se creó una rutina sin nombre en el emulador Android, se abrió la [ficha de sentadilla](android-ejercicio.png) y se [registró una serie](android-serie.png) de 45 kg × 10. Tras volver con Atrás del sistema y finalizar con ejercicios pendientes, [Inicio](android-progreso.png) mostró una sesión y una única barra de 45 kg.

La prueba previa del primer incremento en emulador Android verificó que una serie de 72,5 kg × 8 sobrevivía a un cierre forzado y una actualización. Las capturas android-sesion.png, android-historial.png e inicio-oscuro.png corresponden a esa interfaz anterior.

## Verificación pendiente

Medir con 10 000 series. La paginación limita el contenido renderizado y la bitácora aún se reconstruye completa por comando. Probar dispositivos reales, lector de pantalla, texto grande, pérdida de clave y retorno del proveedor de identidad. No se ha desplegado el servicio.
