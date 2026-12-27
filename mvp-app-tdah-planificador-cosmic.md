> Nota: este documento fue enmendado por `mvp-app-tdah-planificador-cosmic-v2-agenda.md`.
> En caso de conflicto prevalece la enmienda.

# MVP — App de planificación para TDAH

Documento para desarrollar la primera versión con OpenCode.

Basado en tres elementos de *The Adult ADHD Tool Kit: Using CBT to Facilitate Coping Inside and Out*, de J. Russell Ramsay y Anthony L. Rostain:

1. **Comprehensive To-Do List** — lista integral de tareas.
2. **Daily To-Do List** — lista diaria de tareas.
3. **Daily Planner** — planificador diario.

> Este documento describe solo el MVP. No añadir funciones fuera de este alcance sin una decisión explícita posterior.

---

## 1. Objetivo

Crear una aplicación de escritorio sencilla para COSMIC DE que una los tres elementos anteriores en un solo flujo diario.

La idea es que sea como una libreta en el escritorio: siempre disponible, difícil de perder y sin fricción para usarla.

El flujo principal es:

```text
Capturar todo
    ↓
Elegir las tareas de hoy
    ↓
Ponerles una hora de inicio y fin
    ↓
Recibir un aviso antes de cada tarea
```

La app debe ayudar a externalizar la planificación. No debe convertirse en un gestor de proyectos ni en una app de productividad llena de opciones.

## 2. Principios del producto

1. **Simple antes que completa.** Si una función no ayuda a capturar, elegir para hoy o planificar con hora, queda fuera del MVP.
2. **Privada por diseño.** Sin cuenta, sin servidor, sin nube, sin analíticas y sin rastreo.
3. **Local primero.** Todos los datos se guardan en el dispositivo y la app funciona sin internet.
4. **Código abierto y libre.** Cualquiera debe poder revisar el código y comprobar que la app no envía datos a ningún sitio.
5. **Pocas decisiones.** Capturar una tarea debe llevar segundos. Configurar la app no debe ser una tarea más.
6. **Avisar sin castigar.** Recordatorios mediante notificaciones de escritorio, no alarmas intrusivas.

## 3. Alcance del MVP

### Incluido

- Lista integral de tareas.
- Lista diaria de tareas.
- Planificador diario con hora de inicio y fin.
- Sesión diaria de planificación de 10 minutos.
- Temporizador de 600 segundos para la sesión de planificación.
- Notificación de escritorio 10 o 15 minutos antes de cada tarea planificada.
- Notificación de escritorio antes de la sesión de planificación.
- Marcar tareas como hechas.
- Exportar e importar los datos en un archivo local.
- Ajustes mínimos: anticipación del aviso y hora habitual de planificación.

### Fuera del MVP

No implementar en esta versión:

- Cuentas de usuario.
- Sincronización entre dispositivos.
- Servidor, nube o copias automáticas en internet.
- Proyectos, etiquetas, categorías, prioridades complejas o tableros.
- Plugins o extensiones.
- Colaboración o tareas compartidas.
- Estadísticas, rachas, puntos o gamificación.
- Inteligencia artificial.
- Integración con calendarios externos.
- Versión para móvil, web u otros sistemas operativos.
- Temas visuales configurables más allá de un diseño claro y legible.

## 4. Plataforma y tecnología recomendada

### Plataforma del MVP

- **COSMIC DE en Linux.**

Motivo: mantiene el foco en el escritorio que se va a usar a diario, aprovecha el stack nativo de Rust y evita la complejidad añadida de notificaciones en segundo plano de Android.

### Stack recomendado

- **Lenguaje:** Rust.
- **Interfaz:** `libcosmic`, usando la **plantilla oficial COSMIC App Template** como punto de partida.
- **Generación del proyecto:** `cargo generate gh:pop-os/cosmic-app-template`.
- **Arquitectura:** MVU (Model-View-Update) de `libcosmic`/iced. Separar `update`, `view` y estado; usar `cosmic::Task` para operaciones asíncronas.
- **Persistencia local:** archivo JSON en el directorio de datos del usuario (por ejemplo, `~/.local/share/<app-id>/`), gestionado con `serde`/`serde_json`. No se requiere una base de datos relacional para el MVP.
- **Notificaciones de escritorio:** `notify-rust` mediante D-Bus / XDG Desktop Notifications. Son notificaciones locales del escritorio, no push ni de servidor.
- **Temporizador y avisos programados:** `tokio` como runtime asíncrono. El temporizador de 600 segundos y los avisos previos se gestionan en el proceso de la app con tareas `tokio` (por ejemplo, `tokio::time::sleep` o un scheduler ligero en proceso).
- **Exportación/importación:** `cosmic::dialog::file_chooser` (open/save) con el backend `xdg-portal`, para elegir el archivo JSON en la ubicación que decida el usuario.
- **Sin dependencias de red para funcionar.** La app no necesita acceso a internet para el MVP.

No usar backend, servicios de analíticas, publicidad, informes de fallos en la nube ni notificaciones push de un servidor.

**Nota importante sobre el modelo de ejecución:** en Android las notificaciones locales las programa el sistema y sobreviven a que la app no esté en primer plano. En COSMIC/escritorio, los avisos gestionados por la app con `tokio` + `notify-rust` requieren que la app esté en ejecución para disparar el aviso. El MVP debe asumir este modelo: la app se mantiene abierta o residente durante el día de planificación; no se promete un servicio en segundo plano persistente entre reinicios ni con la app cerrada. Si el usuario cierra la app, los avisos pendientes se pierden hasta que la vuelva a abrir. Esto es coherente con “libreta en el escritorio” y evita añadir un daemon o un servicio systemd fuera del alcance del MVP.

### Licencia recomendada

- **GPL-3.0-or-later**, si se quiere que las versiones derivadas sigan siendo libres. La plantilla oficial de COSMIC permite trabajar con licencias libres; revisar el `LICENSE` generado y las licencias de las dependencias antes de publicar.
- Incluir el archivo `LICENSE` desde el primer repositorio público.
- Revisar que todas las dependencias sean compatibles con la licencia elegida.

La licencia puede cambiarse antes de publicar el proyecto, pero debe quedar decidida antes de aceptar contribuciones externas.

## 5. Pantallas

La navegación principal tendrá tres secciones. Deben poder alcanzarse con un toque.

```text
[ Integral ] [ Hoy ] [ Planificador ]
```

La sesión de planificación y los ajustes serán pantallas secundarias.

### 5.1. Lista integral

Es el lugar para capturar todo lo que hay que hacer, sin tener que organizarlo en ese momento.

Debe permitir:

- Añadir una tarea escribiendo solo su título.
- Ver las tareas pendientes.
- Editar el título de una tarea.
- Borrar una tarea, con confirmación o posibilidad de deshacer.
- Marcar una tarea como hecha.
- Enviar una tarea a la lista de hoy.
- Ver si una tarea ya está seleccionada para hoy.

Reglas:

- El título es el único campo obligatorio.
- No pedir fecha, prioridad, categoría ni descripción al capturar.
- Las tareas hechas no deben estorbar en la lista principal. Pueden ocultarse o mostrarse en una sección separada y sencilla.
- Añadir una tarea debe ser posible en menos de 5 segundos desde que se abre la pantalla, sin contar el tiempo de escribir.

### 5.2. Lista diaria — Hoy

Es la selección pequeña de tareas para el día actual, tomada de la lista integral.

Debe permitir:

- Ver solo las tareas elegidas para hoy.
- Añadir tareas desde la lista integral.
- Quitar una tarea de hoy sin borrarla de la lista integral.
- Marcar una tarea de hoy como hecha.
- Pasar una tarea de hoy al planificador asignándole hora de inicio y fin.
- Ver claramente cuáles ya tienen hora y cuáles todavía no.

Reglas:

- Una tarea puede estar en la lista integral sin estar en la lista de hoy.
- Quitarla de hoy no la borra ni la marca como hecha.
- Si una tarea de hoy se marca como hecha, también queda hecha en la lista integral.
- La pantalla debe favorecer una lista corta. No imponer un límite duro en el MVP, pero mostrar el número de tareas elegidas para hoy.

### 5.3. Planificador diario

Muestra las tareas de hoy que tienen hora, ordenadas por hora de inicio.

Debe permitir:

- Ver la hora de inicio, la hora de fin y el título de cada tarea.
- Asignar o cambiar la hora de inicio y fin de una tarea de hoy.
- Quitar la hora de una tarea sin quitarla de la lista de hoy.
- Marcar una tarea planificada como hecha.
- Ver la sesión de planificación de 10 minutos como un bloque más del día.
- Identificar visualmente el bloque actual y el siguiente, sin colores estridentes.

Reglas:

- La hora de fin debe ser posterior a la hora de inicio.
- Si dos bloques se solapan, avisar de forma sencilla, pero no bloquear al usuario en el MVP.
- Cambiar la hora de una tarea debe reprogramar su aviso.
- Quitar la hora o marcarla como hecha debe cancelar su aviso pendiente.
- El planificador es del día actual. No construir un calendario semanal o mensual en el MVP.

### 5.4. Planificación de 10 minutos

Es la sesión diaria para revisar la lista integral, elegir las tareas de hoy y ponerles hora.

Debe permitir:

- Configurar una hora habitual para planificar.
- Recibir un aviso 10 o 15 minutos antes de esa hora, según el ajuste general.
- Iniciar un temporizador de **600 segundos** en cuenta atrás.
- Ver el tiempo restante en formato `MM:SS`.
- Pausar y reanudar el temporizador.
- Reiniciar el temporizador.
- Terminar la sesión antes de que llegue a cero.
- Durante la sesión, moverse entre la lista integral, la lista de hoy y el planificador sin perder el temporizador.

Reglas:

- El temporizador es de 600 segundos. No convertirlo en un temporizador genérico configurable en el MVP.
- Al llegar a cero, mostrar un aviso sencillo de que terminó el tiempo de planificación. Puede ser una notificación de escritorio suave o un aviso visual dentro de la app.
- El aviso de fin no debe ser una alarma intrusiva.
- El temporizador se gestiona dentro del proceso de la app. Si la app se cierra, el temporizador en curso se pierde; no se requiere persistencia entre cierres en el MVP.
- La sesión de planificación no crea una tarea normal en la lista integral.

### 5.5. Ajustes mínimos

Solo estos ajustes en el MVP:

- Anticipación de las notificaciones: **10 minutos** o **15 minutos**.
- Hora habitual de planificación diaria.
- Activar o desactivar las notificaciones.
- Exportar datos.
- Importar datos.

No añadir más ajustes sin una razón clara relacionada con el flujo principal.

## 6. Flujo diario esperado

1. Llega el aviso de planificación, 10 o 15 minutos antes de la hora elegida.
2. El usuario abre la app e inicia el temporizador de 600 segundos.
3. Revisa la lista integral.
4. Elige las tareas de hoy.
5. Les asigna hora de inicio y fin en el planificador.
6. Cuando el temporizador llega a cero, termina de planificar y empieza el día.
7. Antes de cada tarea planificada llega una notificación de escritorio.
8. Al terminar una tarea, la marca como hecha.
9. Las tareas no terminadas siguen existiendo en la lista integral para poder elegirlas otro día.

Durante el día, si aparece algo nuevo, se captura directamente en la lista integral sin interrumpir lo que se está haciendo para clasificarlo.

## 7. Notificaciones

- Son **notificaciones de escritorio locales**, enviadas a través del sistema de notificaciones de COSMIC/Linux mediante `notify-rust`. No usar notificaciones push ni ningún servidor.
- Anticipación global: 10 o 15 minutos, elegida en ajustes.
- Se aplican a:
  - Cada tarea de hoy con hora de inicio.
  - La sesión diaria de planificación.
- El texto debe ser breve. Ejemplo: `En 10 minutos: Llamar a…`.
- Al tocar o activar la notificación, si el entorno lo permite, abrir o enfocar la pantalla relacionada: planificador o planificación. Si COSMIC no ofrece acciones en la notificación, basta con que la app esté abierta en la pantalla correcta; no es un requisito bloqueante del MVP.
- No se requiere un permiso especial de Android para notificaciones. En COSMIC/Linux, el usuario puede desactivar notificaciones a nivel de sistema; la app debe seguir funcionando sin ellas.
- Si las notificaciones están desactivadas en la app o en el sistema, la app debe seguir funcionando con normalidad.
- Reprogramar los avisos cuando cambie la hora, la anticipación o la hora de planificación. Dado que los avisos se gestionan en proceso, esto implica cancelar la tarea `tokio` anterior y crear una nueva.
- Cancelar el aviso si la tarea se borra, se marca como hecha o se le quita la hora.
- Los avisos pendientes viven mientras la app esté en ejecución. Al reiniciar el equipo o cerrar la app, no hay garantía de que se disparen avisos futuros; al volver a abrir la app, recalcular y reprogramar los avisos del día si corresponde. No añadir un daemon, un servicio systemd ni un autostart fuera del alcance del MVP.

## 8. Datos y privacidad

### Reglas de privacidad

- Todos los datos se guardan localmente en el dispositivo.
- Sin cuenta de usuario.
- Sin servidor.
- Sin nube.
- Sin analíticas.
- Sin publicidad.
- Sin rastreo.
- Sin enviar títulos de tareas fuera del dispositivo.
- La app debe funcionar completamente sin conexión.
- No pedir permisos que no sean necesarios para las funciones del MVP.

### Exportar e importar

Como no hay nube, exportar es la forma de no perder la libreta si se cambia o se pierde el dispositivo.

- Exportar a un archivo JSON en la ubicación que elija el usuario, usando el diálogo de guardado de `libcosmic` (`cosmic::dialog::file_chooser` con `xdg-portal`).
- Importar desde un archivo JSON elegido por el usuario, usando el diálogo de apertura del mismo módulo.
- Antes de importar, avisar de que puede sustituir los datos actuales y pedir confirmación.
- El formato debe incluir una versión, por ejemplo `"version": 1`, para poder evolucionar sin romper copias antiguas.

## 9. Modelo de datos mínimo

Modelo orientativo. OpenCode puede ajustar nombres y detalles técnicos, pero no debe añadir entidades para funciones fuera del MVP.

### Task

```text
id: identificador único
title: texto obligatorio
isDone: booleano
createdAt: fecha y hora de creación
completedAt: fecha y hora o nulo
selectedForDate: fecha o nulo
plannedStart: hora o nulo
plannedEnd: hora o nulo
```

Notas:

- `selectedForDate` indica si la tarea está en la lista diaria de una fecha concreta.
- `plannedStart` y `plannedEnd` solo tienen sentido para la tarea seleccionada para ese día.
- Al pasar a un nuevo día, las tareas no hechas no deben desaparecer de la lista integral.
- Las tareas planificadas de días anteriores no deben seguir mostrando avisos.
- La persistencia puede ser un único archivo JSON con la lista de tareas y los ajustes, o un archivo separado por entidad si OpenCode lo considera más limpio. No se requiere una base de datos relacional.

### Settings

```text
reminderMinutesBefore: 10 o 15
planningTime: hora habitual de planificación
notificationsEnabled: booleano
```

### Planning session

La sesión de planificación puede tratarse como un bloque especial del planificador, no como una tarea normal.

```text
date: fecha
plannedStart: hora
durationSeconds: 600
```

El estado del temporizador en curso puede mantenerse en memoria mientras la app esté abierta. No se requiere persistirlo entre cierres en el MVP.

## 10. Diseño de interfaz

- Una sola cosa clara por pantalla.
- Texto grande y legible.
- Botones grandes y fáciles de activar.
- Captura de tareas siempre visible o a un toque en la lista integral.
- Sin menús escondidos para las acciones principales.
- Sin exceso de colores. Usar color solo para distinguir estado: pendiente, hoy, planificada, hecha y bloque actual.
- La app debe entenderse sin tutorial.
- Evitar animaciones que distraigan o ralenticen el uso.
- Respetar el modo claro/oscuro del sistema si no complica el MVP.

## 11. Orden de implementación

Implementar por hitos pequeños y comprobables. No construir todo de una vez.

### Hito 1 — Base local

- Generar el proyecto con la plantilla oficial: `cargo generate gh:pop-os/cosmic-app-template`.
- Revisar la estructura generada (`src/`, `Cargo.toml`, `justfile`, `resources/`).
- Configurar la navegación con las tres secciones principales usando los patrones de `libcosmic` (nav bar o equivalente).
- Preparar la persistencia local con `serde`/`serde_json` en el directorio de datos de la app.
- Añadir `LICENSE` y un `README.md` breve.
- Comprobar que la app compila con `just build-release` o `cargo build` y funciona sin internet.

### Hito 2 — Lista integral

- Añadir, editar, borrar y marcar tareas como hechas.
- Guardar los datos localmente y recuperarlos al cerrar y abrir la app.

### Hito 3 — Lista diaria y planificador

- Enviar tareas de la lista integral a hoy.
- Quitar tareas de hoy sin borrarlas.
- Asignar, cambiar y quitar hora de inicio y fin.
- Mostrar el planificador ordenado por hora.

### Hito 4 — Planificación y temporizador

- Configurar la hora habitual de planificación.
- Mostrar la sesión de planificación en el planificador.
- Implementar el temporizador de 600 segundos con pausa, reanudación, reinicio y fin anticipado, usando `tokio` y el estado de la app.

### Hito 5 — Notificaciones locales

- Ajuste global de 10 o 15 minutos.
- Notificación de escritorio antes de cada tarea planificada, con `notify-rust`.
- Notificación de escritorio antes de la planificación.
- Cancelación y reprogramación al cambiar o completar tareas, gestionando las tareas `tokio` correspondientes.
- Manejo del caso en que las notificaciones estén desactivadas en la app o en el sistema.

### Hito 6 — Exportar e importar

- Exportar JSON a un archivo elegido por el usuario con `cosmic::dialog::file_chooser`.
- Importar JSON con confirmación previa.
- Comprobar que una copia exportada puede importarse en una instalación limpia.

### Hito 7 — Cierre del MVP

- Revisar que no haya dependencias de red ni peticiones salientes.
- Revisar que no haya analíticas ni rastreo.
- Probar el flujo diario completo.
- Corregir errores que impidan usarla a diario.
- No añadir funciones nuevas en este hito.

## 12. Criterios de aceptación del MVP

El MVP está terminado cuando se cumple todo esto:

- [ ] Puedo añadir una tarea a la lista integral escribiendo solo el título.
- [ ] Puedo cerrar y abrir la app sin perder las tareas.
- [ ] Puedo elegir tareas de la lista integral para hoy.
- [ ] Puedo quitar una tarea de hoy sin borrarla de la lista integral.
- [ ] Puedo poner hora de inicio y fin a una tarea de hoy.
- [ ] Veo las tareas planificadas ordenadas por hora.
- [ ] Puedo marcar una tarea como hecha desde hoy o desde el planificador.
- [ ] Puedo configurar la hora habitual de planificación.
- [ ] Puedo iniciar un temporizador de 600 segundos para planificar.
- [ ] Puedo pausar, reanudar, reiniciar y terminar antes el temporizador.
- [ ] Recibo una notificación de escritorio 10 o 15 minutos antes de una tarea planificada, según el ajuste elegido.
- [ ] Recibo una notificación de escritorio antes de la sesión de planificación.
- [ ] Si cambio la hora de una tarea, su aviso se reprograma.
- [ ] Si marco una tarea como hecha o le quito la hora, su aviso se cancela.
- [ ] La app funciona sin internet.
- [ ] La app no pide cuenta ni envía datos fuera del dispositivo.
- [ ] Puedo exportar mis datos a un archivo local.
- [ ] Puedo importar ese archivo y recuperar mis datos.
- [ ] El código está en un repositorio con una licencia libre y un `README.md` que explica qué hace y qué no hace la app.

## 13. Prompt inicial para OpenCode

Copiar y pegar al empezar el desarrollo:

```text
Lee el documento mvp-app-tdah-planificador.md completo antes de escribir código.

Vamos a construir solo el MVP descrito ahí: una app de escritorio privada, local, de código abierto y libre para COSMIC DE, escrita en Rust con libcosmic, que une la lista integral de tareas, la lista diaria y el planificador diario de The Adult ADHD Tool Kit.

Reglas:
- Usa la plantilla oficial COSMIC App Template: cargo generate gh:pop-os/cosmic-app-template.
- No añadas funciones fuera del MVP.
- Sin cuenta, sin servidor, sin nube, sin analíticas, sin rastreo y sin internet para funcionar.
- Todos los datos deben guardarse localmente en el dispositivo.
- Mantén la interfaz simple: Integral, Hoy y Planificador.
- Incluye la sesión de planificación de 10 minutos con temporizador de 600 segundos.
- Las notificaciones deben ser locales de escritorio, con notify-rust, 10 o 15 minutos antes según un ajuste global.
- Ten en cuenta que los avisos programados se gestionan en el proceso de la app; no añadas daemon, systemd ni autostart en el MVP.

Empieza solo por el Hito 1. Antes de implementarlo, dime en pocas líneas qué archivos vas a crear y qué decisiones técnicas vas a tomar. Después implementa el Hito 1, compila o ejecuta las comprobaciones disponibles y dime cómo probarlo. No avances al Hito 2 hasta que yo te lo pida.
```

## 14. Decisiones pendientes

Estas decisiones no bloquean el MVP y pueden tomarse durante el desarrollo:

- Nombre definitivo de la app.
- Licencia exacta, si no se usa GPL-3.0-or-later.
- Si las tareas hechas se ocultan o se muestran en una sección separada.
- Si al llegar a cero el temporizador vibra suavemente o solo muestra un aviso visual. En escritorio, “vibrar” puede traducirse en un aviso visual suave o una notificación de escritorio discreta.
- Publicación futura en Flathub, F-Droid u otra tienda, fuera del MVP.
