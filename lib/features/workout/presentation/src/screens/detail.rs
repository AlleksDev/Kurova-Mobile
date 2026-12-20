use super::*;
fn field<R: Repository>(
    vm: Vm<R>,
    label: String,
    k: &'static str,
    value: RwSignal<String>,
) -> impl IntoView + use<R> {
    view! {<label>{label}<input aria-invalid=move||(vm.invalid.get()==k).to_string() aria-describedby="form-error" inputmode=if k=="weight"{"decimal"}else{"numeric"} prop:value=move||value.get() on:focus=move|e|{event_target::<web_sys::HtmlInputElement>(&e).select()} on:input=move|e|value.set(event_target_value(&e))/></label>}
}
pub(super) fn exercise<R: Repository>(vm: Vm<R>, b: &Book) -> impl IntoView + use<R> {
    let origin = vm.origin.get_untracked();
    let live = origin == Page::Session;
    let slot = vm.slot.get_untracked();
    let t = vm.target.get_untracked();
    let name = t.exercise.clone();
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
    <div class="line detail-title"><h2>{name.clone()}</h2><button class="link" aria-label="Cambiar ejercicio" on:click=move |_|if !vm.dirty()||confirm("¿Cambiar el ejercicio sin guardar los cambios del formulario?"){vm.pick(origin,slot)}>{icon("ArrowLeftRight")}"Cambiar"</button></div>
    <button class="illustration" class:large=move||enlarged.get() aria-expanded=move||enlarged.get().to_string() aria-label="Ampliar o reducir ilustración" on:click=move |_|enlarged.update(|v|*v=!*v)><img src=art(&name) alt=name.clone()/>{icon("Maximize2")}</button>
    {s.map(|s|clocks(vm,s,b))}
    {previous.map(|r|view!{<p>{format!("Último entrenamiento · {} {} × {}",display(r.grams,lb),unit(lb),r.reps)}</p>})}
    {(!live).then(||view!{<p>"Objetivo por serie. Usa 0 para entrenar sin carga externa."</p>})}
    <form class="target" on:submit=move|e|{e.prevent_default();vm.save(live)}>
    <div class="line"><h2>{move||if editing(){"Corregir serie"}else if live{"Registro"}else{"Objetivos"}}</h2>{live.then(||view!{<small>{format!("{count} de {} series",t.series)}</small>})}</div>
    <div class="fields">{field(vm,format!("Peso ({})",unit(lb)),"weight",vm.weight)}{field(vm,"Repeticiones".into(),"reps",vm.reps)}</div>
    <div class="fields" hidden=editing>{field(vm,"Series objetivo".into(),"series",vm.series)}{field(vm,"Descanso (s)".into(),"rest",vm.rest)}</div>
    <div id="form-error" role="alert">{move||if vm.invalid.get().is_empty(){""}else{vm.error.get()}}</div>
    <button class="primary" type="submit" disabled=move||vm.busy.get()||paused>{icon("Check")}{move||if paused{"Sesión en pausa"}else if editing(){"Guardar corrección"}else if live{"Registrar serie"}else{label}}</button>
    {live.then(||view!{<button type="button" class="secondary" on:click=move |_|if editing(){vm.reset()}else{vm.save(false)}>{move||if editing(){"Cancelar corrección"}else{"Guardar objetivos"}}</button>})}
    </form>
    {s.map(|s|view!{
    <h2>"Series de hoy"</h2>
    {(count==0).then(||view!{<p>"Aún no has registrado series de este ejercicio."</p>})}
    {s.sets.iter().enumerate().filter(|(_,r)|r.exercise==name).enumerate().map(|(n,(i,r))|view!{
    <div class="row"><small>{format!("{:02}",n+1)}</small><span>{format!("{} {} × {}",display(r.grams,lb),unit(lb),r.reps)}</span>
    <button aria-label="Editar serie" on:click=move |_|vm.edit_row(i)>{icon("Pencil")}</button>
    <button aria-label="Eliminar serie" on:click=move |_|if confirm("¿Eliminar esta serie?"){vm.run(Action::Remove(i))}>{icon("Trash2")}</button></div>}).collect_view()}
    <button class="link" on:click=move |_|if !vm.dirty()||confirm("¿Volver sin guardar los cambios?"){vm.go(Page::Session)}>{icon("ArrowLeft")}"Volver a sesión"</button>
    })}
    }
}
