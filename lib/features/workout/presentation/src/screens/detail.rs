use super::*;
fn field<R: Repository>(
    vm: Vm<R>,
    label: String,
    k: &'static str,
    value: RwSignal<String>,
) -> impl IntoView + use<R> {
    view! {<label><span>{label}{icon("Pencil")}</span><input aria-invalid=move||(vm.invalid.get()==k).to_string() aria-describedby="form-error" inputmode=if k=="weight"{"decimal"}else{"numeric"} prop:value=move||value.get() on:focus=move|e|{event_target::<web_sys::HtmlInputElement>(&e).select()} on:keydown=move|e|{if matches!(k,"series"|"rest") && e.key()=="Enter" && vm.origin.get_untracked()==Page::Session{e.prevent_default();vm.config.set(false)}} on:input=move|e|value.set(event_target_value(&e))/></label>}
}
pub(super) fn exercise<R: Repository>(vm: Vm<R>, b: &Book) -> impl IntoView + use<R> {
    let origin = vm.origin.get_untracked();
    let live = origin == Page::Session;
    let slot = vm.slot.get_untracked();
    let t = vm.target.get_untracked();
    let name = t.exercise.clone();
    let movement = kurova_workout_domain::use_cases::movement(&name);
    let lb = b.pounds;
    let s = b.active().filter(|_| live);
    let count = s.map_or(0, |s| t.count(s));
    let previous = b
        .sessions
        .iter()
        .rev()
        .filter(|s| s.finished.is_some())
        .flat_map(|s| s.sets.iter().rev())
        .find(|r| r.exercise == name);
    let enlarged = RwSignal::new(false);
    let total = vm.current(origin).items.len();
    let deadline = b.rest_end;
    let tick = s.map(|_| clock_tick());
    let ready = Memo::new(move |_| tick.is_some_and(|t| t.get() >= deadline));
    let order = slot.unwrap_or(0) + 1;
    let goal = t.series as usize;
    let next = if count < goal {
        format!("Serie {} de {goal}", count + 1)
    } else {
        format!("Serie extra · {}", count + 1)
    };
    let goal_label = s
        .and_then(|s| s.sets.iter().rev().find(|r| r.exercise == name))
        .map_or_else(
            || format!("Meta · {} reps", t.reps),
            |r| {
                format!(
                    "Última · {} {} × {}",
                    display(r.grams, lb),
                    unit(lb),
                    r.reps
                )
            },
        );
    let current = b.notes.get(&name).cloned().unwrap_or_default();
    let has_note = !current.is_empty();
    let note_name = name.clone();
    let save = move |record: bool| {
        if record
            || !vm.note_changed()
            || confirm("La anotación aún no está guardada. ¿Salir sin guardarla?")
        {
            vm.save(record)
        }
    };
    let rest = vm.rest;
    let series = vm.series;
    let can_start = move || {
        rest.get()
            .parse::<u16>()
            .ok()
            .is_some_and(|v| (1..=600).contains(&v))
    };
    let plan_fields = move || view! {<div class="fields plan-fields">{field(vm,"Series objetivo".into(),"series",vm.series)}{field(vm,"Descanso (s)".into(),"rest",vm.rest)}</div>};

    let paused = live && b.paused > 0;
    let editing = move || vm.editing.get().is_some();
    let label = if live {
        "Guardar objetivos"
    } else if origin == Page::Editor {
        "Aplicar al borrador"
    } else {
        "Guardar cambios"
    };

    view! {
    <section class="exercise-focus">
    {s.zip(tick).map(|(s,tick)|clocks(vm,s,b,tick))}
    <button class="illustration" class:large=move||enlarged.get() aria-expanded=move||enlarged.get().to_string() aria-label="Ampliar o reducir ilustración" on:click=move |_|enlarged.update(|v|*v=!*v)>
    <img src=art(&name) alt=name.clone()/>{icon("Maximize2")}</button>
    <div class="detail-title"><div><small>{format!("Ejercicio {order} de {total}")}</small><h2>{name.clone()}</h2></div>

    <button class="link" aria-label="Cambiar ejercicio" on:click=move |_|if !vm.dirty()||confirm("¿Cambiar el ejercicio sin guardar los cambios del formulario?"){vm.pick(origin,slot)}>{icon("ArrowLeftRight")}"Cambiar"</button></div>
    {movement.map(|m|view!{<small class="movement-meta">{format!("{} · {}",m.group,m.equipment)}</small>})}
    </section>
    <form class="target" on:submit=move|e|{e.prevent_default();save(live)}>
    <h2>{move||if editing(){"Corregir serie".to_owned()}else if live{next.clone()}else{"Objetivos".to_owned()}}</h2>
    <div class="hints">
    {live.then(||view!{<small>{icon("ListChecks")}{goal_label}</small>})}
    {previous.map(|r|view!{<small>{icon("RotateCcw")}{format!("Anterior · {} {} × {}",display(r.grams,lb),unit(lb),r.reps)}</small>})}
    </div>
    <div class="fields key-fields">{field(vm,format!("Peso ({})",unit(lb)),"weight",vm.weight)}{field(vm,"Repeticiones".into(),"reps",vm.reps)}</div>
    {if live{view!{
    <div class="configure" hidden=editing>
    <div class="adjust">
    <button class="tune" type="button" aria-label="Ajustar series y descanso" aria-expanded=move||vm.config.get().to_string() on:click=move |_|vm.config.update(|v|*v=!*v)>
    {icon("Timer")}<span>{move||{let n=series.get();let time=rest.get().parse::<u16>().map(|s|duration(i64::from(s))).unwrap_or_else(|_|"—".into());format!("{n} {} · Descanso {time}",if n=="1"{"serie"}else{"series"})}}</span>{icon("ChevronDown")}</button>
    {move||(can_start()&&ready.get()).then(||view!{<button type="button" class="rest-play" aria-label="Iniciar descanso" on:click=move |_|if let Ok(n)=rest.get_untracked().parse(){vm.run(Action::StartRest(n))}>{icon("Play")}</button>})}
    </div>
    <div class="options" hidden=move||!vm.config.get()>{plan_fields()}
    <button type="button" class="link" on:click=move |_|save(false)>"Guardar objetivos"</button></div>
    </div>}.into_any()}else{view!{{plan_fields()}<p>"Usa 0 si entrenas sin carga externa."</p>}.into_any()}}
    <div id="form-error" role="alert">{move||if vm.invalid.get().is_empty(){""}else{vm.error.get()}}</div>
    <button class="primary" type="submit" disabled=move||vm.busy.get()||paused>{icon("Check")}{move||if paused{"Sesión en pausa"}else if editing(){"Guardar corrección"}else if live{"Registrar serie"}else{label}}</button>
    {move||editing().then(||view!{<button type="button" class="link" on:click=move |_|vm.reset()>"Cancelar corrección"</button>})}
    </form>
    {s.filter(|_|count>0).map(|s|view!{
    <h2>{format!("Series de hoy · {count}")}</h2>
    <div class="log">
    {s.sets.iter().enumerate().filter(|(_,r)|r.exercise==name).enumerate().map(|(n,(i,r))|view!{
    <div class="row"><small>{format!("{:02}",n+1)}</small><span>{format!("{} {} × {}",display(r.grams,lb),unit(lb),r.reps)}</span>
    <button aria-label="Editar serie" on:click=move |_|if !vm.dirty()||confirm("¿Dejar los valores actuales para corregir esta serie?"){vm.edit_row(i)}>{icon("Pencil")}</button>
    <button aria-label="Eliminar serie" on:click=move |_|if confirm(if vm.dirty(){"¿Eliminar esta serie y descartar los cambios de los campos?"}else{"¿Eliminar esta serie?"}){vm.run(Action::Remove(i))}>{icon("Trash2")}</button></div>}).collect_view()}
    </div>
    })}
    <div class="extras">
    <details><summary>{icon("ChartNoAxesCombined")}"Evolución del ejercicio"{icon("ChevronDown")}</summary>{chart::chart(b,i64::MAX,Some(&name))}</details>
    {movement.map(|m|view!{<details class="guide"><summary>{icon("BookOpen")}"Guía del movimiento"{icon("ChevronDown")}</summary>
        <small>{format!("{} · {}",m.group,m.equipment)}</small>
        <p>{m.description}</p>
        </details>})}
    <details open=vm.note_changed()><summary>{icon("Pencil")}"Mis anotaciones"{icon("ChevronDown")}</summary>
    <label>"Nota para este ejercicio"<textarea maxlength="500" rows="3" placeholder="Ej. Ajustar el asiento a la posición 4" prop:value=move||vm.note.get() on:input=move|e|vm.note.set(event_target_value(&e))></textarea></label>
    <p>"Solo en este dispositivo."</p>
    <button class="link" disabled=move||vm.busy.get()||current==vm.note.get() on:click=move |_|vm.run(Action::Note(note_name.clone(),vm.note.get_untracked()))>{move||if has_note&&vm.note.get().trim().is_empty(){"Borrar anotación"}else{"Guardar anotación"}}</button>
    </details>
    </div>
    {live.then(||view!{<button class="link" on:click=move |_|if !vm.dirty()||confirm("¿Volver sin guardar los cambios?"){vm.go(Page::Session)}>{icon("ArrowLeft")}"Volver a sesión"</button>})}
    }
}
