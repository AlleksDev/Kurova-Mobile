use super::*;
use std::time::Duration;
pub(super) fn duration(seconds: i64) -> String {
    let n = seconds.max(0);
    format!("{:02}:{:02}", n / 60, n % 60)
}
pub(super) fn clock_tick() -> RwSignal<i64> {
    let tick = RwSignal::new(Date::now() as i64);
    if let Ok(handle) =
        set_interval_with_handle(move || tick.set(Date::now() as i64), Duration::from_secs(1))
    {
        on_cleanup(move || handle.clear())
    }
    tick
}
pub(super) fn clocks<R: Repository>(
    vm: Vm<R>,
    s: &Session,
    b: &Book,
    tick: RwSignal<i64>,
) -> impl IntoView + use<R> {
    let start = s.started + b.pause_ms;
    let paused = b.paused;
    let deadline = b.rest_end;
    let remaining = move || ((deadline - tick.get() + 999) / 1000).max(0);
    view! {
    <div class="clocks"><button class="clock" aria-label={if paused>0{"Reanudar sesión"}else{"Pausar sesión"}} on:click=move |_|vm.run(if paused>0{Action::Resume}else{Action::Pause})>
    {icon(if paused>0{"Play"}else{"Pause"})}{move||duration(((if paused>0{paused}else{tick.get()})-start)/1000)}</button>
    {move||if remaining()>0{view!{<button class="link clock" on:click=move |_|vm.run(Action::StopRest)>{icon("Timer")}"Descanso "{duration(remaining())}{icon("X")}</button>}.into_any()}else{view!{<span>{if deadline>0{"Descanso listo"}else if paused>0{"En pausa"}else{"En curso"}}</span>}.into_any()}}</div>
    }
}
pub(super) fn preferences<R: Repository>(vm: Vm<R>, b: &Book) -> impl IntoView + use<R> {
    let rest = b.rest;
    let current = b.gym.clone();
    let name = RwSignal::new(current.clone());
    view! {<section class="setting">
    <label for="rest">{icon("Timer")}"Descanso predeterminado"</label><div class="select"><select id="rest" on:change=move|e|if let Ok(n)=event_target_value(&e).parse(){vm.run(Action::Rest(n))}>
    {[0u16,30,45,60,90,120,180,240,300].map(|n|view!{<option selected={rest==n} value=n.to_string()>{if n==0{"Desactivado".into()}else{duration(n as i64)}}</option>})}</select>{icon("ChevronDown")}</div>
    <p>"Para ejercicios nuevos. Puedes ajustarlo en cada ejercicio."</p>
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
