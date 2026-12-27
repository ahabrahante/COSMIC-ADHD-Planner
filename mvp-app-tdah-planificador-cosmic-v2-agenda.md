# Enmienda MVP — Planificador como agenda diaria (v2)

Este documento modifica `mvp-app-tdah-planificador-cosmic.md`.
En caso de conflicto, prevalece este documento.
Todo lo no mencionado aquí sigue igual.

## 1. Motivo

El libro describe el Daily Planner como una agenda de columnas y filas que representan
incrementos de tiempo, un lugar para citas, trabajo, comidas, tareas personales,
recreativas y de autocuidado. La Daily To-Do List son tareas que no forman parte de
la rutina y requieren una inversión especial de tiempo y esfuerzo; se les asigna un
marco de tiempo realista y se les busca un hueco en el planner.

Por eso se separan las responsabilidades:
- Integral: capturar todo.
- Hoy: seleccionar tareas no rutinarias, sin hora obligatoria, con notas y duración estimada.
- Planificador: agenda del día con todos los bloques y huecos visibles.

## 2. Modelo de datos v2

### Task
```text
id: String
title: String                 // obligatorio
notes: Option<String>         // opcional; ej. "llevar tarjeta e identificación"
estimatedMinutes: Option<u32> // opcional; para prellenar duración del bloque
isDone: bool
createdAt: DateTime
completedAt: Option<DateTime>
selectedForDate: Option<Date> // fecha local; indica que está en Hoy
```

### PlannerBlock
```text
id: String
date: Date                    // fecha local
start: Time                   // HH:MM local
end: Time                     // HH:MM local; end > start
title: String                 // obligatorio
kind: BlockKind               // task | appointment | work | meal | selfcare | recreation | other
taskId: Option<String>        // si kind == task
notes: Option<String>
remind: bool                  // default true para task y appointment; false para el resto
isDone: bool                  // para eventos; para task se deriva de Task.isDone
createdAt: DateTime
```

### PlanningSession
```text
date: Date
plannedStart: Time
durationSeconds: u32          // 600
```

### Settings
```text
reminderMinutesBefore: 10 | 15
planningTime: Time
notificationsEnabled: bool
```

### Reglas del modelo
- Una tarea puede estar en Hoy sin tener bloque en el planificador.
- Como máximo un bloque `kind=task` por tarea y fecha.
- Un bloque `kind=task` referencia a una tarea de Hoy; su título y notas se toman de la tarea.
- Los bloques de agenda que no son tarea (cita, trabajo, comida, autocuidado, recreación, otro)
  no aparecen en Hoy ni en Integral.
- Al cambiar de día, los bloques de días anteriores no se muestran en el planificador de hoy
  ni generan avisos. Las tareas no hechas siguen en Integral.
- El planificador es del día actual. No semanal ni mensual.
- No eventos recurrentes en esta enmienda.
- Si dos bloques se solapan, avisar de forma sencilla, pero no bloquear.
- El bloque de planificación se muestra en la agenda a `planningTime` con duración 600 s;
  no es una tarea normal y no se guarda en Integral.

## 3. Pantallas

### 3.1 Integral
Sin cambios sustanciales. Añadir edición de `notes` opcional.
"Enviar a Hoy" establece `selectedForDate = hoy`. Mostrar si ya está en Hoy.

### 3.2 Hoy
- Lista de tareas con `selectedForDate = hoy`.
- Cada tarea muestra: título, notas opcionales expandibles, duración estimada opcional,
  y estado `Sin programar` o `Programada HH:MM–HH:MM`.
- Acciones: añadir desde Integral, quitar de Hoy (no borra), marcar hecha,
  editar título/notas/duración, `Programar en agenda`.
- `Programar en agenda` abre un diálogo con inicio y fin sugeridos
  (duración = `estimatedMinutes` o 30 min por defecto). Si ya existe bloque para la tarea,
  lo edita en vez de crear otro.
- No pedir hora al añadir una tarea a Hoy.
- Mostrar contador de tareas de Hoy.

### 3.3 Planificador (agenda)
- Vista vertical con eje horario; los bloques se posicionan según `start` y `end`.
- Si el grid es costoso en libcosmic, usar fallback: lista cronológica con separadores
  de hora y filas de hueco. El requisito es que los huecos sean visibles.
- Mostrar bloques de todos los `kind`, con color sutil solo para distinguir tipo/estado.
- Mostrar el bloque actual y el siguiente con un resaltado suave.
- Mostrar el bloque de planificación como bloque especial.
- Mostrar huecos libres entre bloques (por ejemplo, `Hueco 11:00–12:00`) cuando sean
  de al menos 15 minutos.
- Acciones:
  - `Nuevo bloque` para cita, trabajo, comida, autocuidado, recreación u otro.
  - `Programar tarea` para elegir una tarea de Hoy sin programar y asignarle inicio/fin.
  - Editar bloque: título, inicio, fin, kind, notas, remind.
  - Quitar bloque: si es tarea, confirmación suave "La tarea seguirá en Hoy"; no borra la tarea.
    Si es evento, confirmación normal.
  - Marcar hecho: en bloque de tarea marca la tarea; en evento marca el bloque.
- No mostrar tareas de Hoy sin programar dentro de la agenda; solo en Hoy.

## 4. Notificaciones

- Cada `PlannerBlock` con `remind=true` y `start` futuro programa aviso en
  `start - reminderMinutesBefore`.
- La sesión de planificación programa aviso antes de `planningTime`.
- Texto breve: `En 10 min: <título>`.
- Cancelar y reprogramar al editar, quitar, marcar hecho o cambiar ajustes.
- Se mantiene la limitación en proceso del MVP: si la app se cierra, los avisos pendientes
  se pierden hasta reabrir.
- Si las notificaciones están desactivadas en la app o en el sistema, la app sigue funcionando.
- Default de `remind`: true para `task` y `appointment`; false para `work`, `meal`,
  `selfcare`, `recreation`, `other`. El usuario puede cambiarlo por bloque.

## 5. Migración v1 → v2

- Leer JSON con `version: 1`.
- Para cada `Task` con `plannedStart` y `plannedEnd` no nulos:
  crear `PlannerBlock` con `kind=task`, `taskId=task.id`, `title=task.title`,
  `date = selectedForDate` o fecha actual si es nulo, `start/end` de la tarea,
  `remind=true`.
- Eliminar `plannedStart` y `plannedEnd` de `Task`.
- Escribir `version: 2`.
- Si hay solapamientos, conservarlos y avisar.
- Importar un JSON v1 debe aplicar la misma migración.
- Exportar siempre en v2.

## 6. Fuera de alcance de esta enmienda

No añadir:
- Vista semanal o mensual.
- Eventos recurrentes.
- Sincronización con calendarios externos.
- Drag and drop obligatorio.
- Categorías complejas, etiquetas o prioridades.
- Sincronización entre dispositivos.

## 7. Criterios de aceptación adicionales

- [ ] Puedo crear un bloque de agenda para una cita médica con título, inicio y fin,
      sin que aparezca en Hoy ni en Integral.
- [ ] Puedo crear bloques de trabajo, comida y autocuidado en el planificador.
- [ ] Puedo ver los huecos libres del día en el planificador.
- [ ] Puedo programar una tarea de Hoy en un hueco y verla como bloque en el planificador.
- [ ] Quitar un bloque de tarea del planificador no borra la tarea de Hoy ni de Integral.
- [ ] Una tarea de Hoy sin hora sigue en Hoy como "Sin programar".
- [ ] El planificador muestra el bloque de planificación a la hora configurada.
- [ ] Los avisos se reprograman al cambiar hora y se cancelan al quitar o marcar hecho.
- [ ] Los datos v1 se migran a v2 sin perder tareas.
- [ ] Exportar e importar v2 funciona en una instalación limpia.

## 8. Prompt para OpenCode

```text
Lee `mvp-app-tdah-planificador-cosmic.md` y
`mvp-app-tdah-planificador-cosmic-v2-agenda.md` completos.
Si hay conflicto, prevalece la enmienda v2.

Implementa solo los cambios de la enmienda:
- Separa Task de PlannerBlock según el modelo v2.
- Convierte el Planificador en agenda vertical con bloques y huecos visibles.
- Mantén Hoy como lista independiente sin hora obligatoria, con notas y duración estimada.
- Añade la acción "Programar en agenda" desde Hoy.
- Mantén Integral como captura.
- Ajusta notificaciones a bloques con remind=true y a la sesión de planificación.
- Implementa migración v1→v2.
- No añadas vista semanal, eventos recurrentes, sincronización ni funciones fuera de alcance.

Antes de codificar, dime en pocas líneas qué archivos vas a tocar y cómo vas a modelar
Task, PlannerBlock y la migración. Luego implementa y compila. No avances a funciones
no pedidas.
```