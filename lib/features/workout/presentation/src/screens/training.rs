use super::*;
use std::time::Duration;
fn duration(seconds: i64) -> String {
    let n = seconds.max(0);
    format!("{:02}:{:02}", n / 60, n % 60)
}
pub(super) fn clocks<R: Repository>(vm: Vm<R>, s: &Session, b: &Book) -> impl IntoView + use<R> {
    let start = s.started + b.pause_ms;
    let paused = b.paused;
    let deadline = b.rest_end;
    let tick = RwSignal::new(Date::now() as i64);
    if let Ok(handle) =
        set_interval_with_handle(move || tick.set(Date::now() as i64), Duration::from_secs(1))
    {
        on_cleanup(move || handle.clear())
    }
    let remaining = move || ((deadline - tick.get() + 999) / 1000).max(0);
    view! {
    <div class="clocks"><button class="clock" aria-label={if paused>0{"Reanudar sesión"}else{"Pausar sesión"}} on:click=move |_|vm.run(if paused>0{Action::Resume}else{Action::Pause})>
    {icon(if paused>0{"Play"}else{"Pause"})}{move||duration(((if paused>0{paused}else{tick.get()})-start)/1000)}</button>
    {move||if remaining()>0{view!{<button class="link clock" on:click=move |_|vm.run(Action::StopRest)>{icon("Timer")}"Descanso "{duration(remaining())}{icon("X")}</button>}.into_any()}else{view!{<button class="link" on:click=move |_|vm.go(Page::Settings)>{icon("Timer")}{if deadline>0{"Descanso listo"}else{"Descanso"}}</button>}.into_any()}}</div>
    }
}
pub(super) fn routine<R: Repository>(vm: Vm<R>, b: &Book) -> impl IntoView + use<R> {
    let chosen = RwSignal::new(b.routine.clone());
    let saved = b.routine.clone();
    let dirty = Memo::new(move |_| chosen.get() != saved);
    view! {
    <button class="link" on:click=move |_|vm.go(Page::Home)>{icon("ArrowLeft")}"Inicio"</button>
    <h1>"Mi rutina"</h1><p>"Elige ejercicios en el orden en que quieras hacerlos."</p>
    <div class="plans">{[("Cuerpo completo",vec!["Sentadilla","Press de banca","Remo con mancuerna"]),("Sin equipo",vec!["Flexiones","Zancadas","Sentadilla"])].map(|(label,names)|view!{
    <button on:click=move |_|chosen.set(names.iter().map(|s|s.to_string()).collect())>{label}</button>})}</div>
    <div class="line"><h2>{move||format!("Elegidos · {}",chosen.with(Vec::len))}</h2><button class="link" on:click=move |_|chosen.set(vec![])>"Limpiar"</button></div>
    {find("").map(|name|view!{
    <button class="choice" aria-pressed=move||chosen.with(|v|v.iter().any(|x|x==name)).to_string() on:click=move |_|chosen.update(|items|if let Some(i)=items.iter().position(|x|x==name){items.remove(i);}else{items.push(name.into())})>
    {pose(name)}<span>{name}</span>{move||chosen.with(|v|v.iter().position(|x|x==name).map(|i|format!("{:02}",i+1)).unwrap_or_default())}{icon("Plus")}</button>
    }).collect_view()}
    <div class="savebar"><button class="primary" disabled=move||!dirty.get()||vm.busy.get() on:click=move |_|vm.run(Action::Routine(chosen.get_untracked()))>{icon("Check")}"Guardar rutina"</button></div>
    }
}
pub(super) fn preferences<R: Repository>(vm: Vm<R>, b: &Book) -> impl IntoView + use<R> {
    let rest = b.rest;
    let current = b.gym.clone();
    let name = RwSignal::new(current.clone());
    view! {<section class="setting">
    <label for="rest">{icon("Timer")}"Descanso entre series"</label><div class="select"><select id="rest" on:change=move|e|if let Ok(n)=event_target_value(&e).parse(){vm.run(Action::Rest(n))}>
    {[0u16,30,45,60,90,120,180,240,300].map(|n|view!{<option selected={rest==n} value=n.to_string()>{if n==0{"Desactivado".into()}else{duration(n as i64)}}</option>})}</select>{icon("ChevronDown")}</div>
    <p>"Comienza al guardar cada serie."</p>
    </section><section class="setting">
    <label for="gym">{icon("MapPin")}"Gimnasio habitual"</label>
    <form class="inline" on:submit=move |e|{e.prevent_default();vm.run(Action::Gym(name.get_untracked()))}>
    <input id="gym" maxlength="80" placeholder="Nombre de la sede" prop:value=move||name.get() on:input=move|e|name.set(event_target_value(&e))/>
    <button aria-label="Guardar sede" disabled=move||name.get()==current>{icon("Check")}</button></form>
    <p>"Solo se guarda en este dispositivo."</p>{expect_context::<fn(RwSignal<String>)->AnyView>()(name)}</section>}
}
pub(super) fn statistics(b: &Book) -> impl IntoView + use<> {
    let sessions = b
        .sessions
        .iter()
        .filter(|s| s.finished.is_some())
        .collect::<Vec<_>>();
    let sets = sessions
        .iter()
        .flat_map(|s| s.sets.iter())
        .collect::<Vec<_>>();
    let load: u64 = sets.iter().map(|r| r.grams as u64 * r.reps as u64).sum();
    let volume = load as f64 / if b.pounds { 453.59237 } else { 1000. };
    let lb = b.pounds;
    let records=find("").filter_map(|name|{
 let best=sets.iter().filter(|s|s.exercise==name).max_by_key(|s|(s.grams,s.reps))?;
 Some(view!{<div class="row">{pose(name)}<span>{name}</span><b>{format!("{} {} × {}",display(best.grams,lb),unit(lb),best.reps)}</b></div>})
 }).collect_view();
    view! {<div class="stats"><div><small>"Sesiones"</small><b>{sessions.len()}</b></div><div><small>"Series"</small><b>{sets.len()}</b></div><div><small>"Volumen"</small><b>{format!("{volume:.1} {}",unit(lb))}</b></div></div>
    <details class="records"><summary>{icon("Trophy")}"Mejores cargas"{icon("ChevronDown")}</summary>{records}</details>}
}
