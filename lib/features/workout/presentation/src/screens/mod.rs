mod training;
use training::*;
fn icon(name: &'static str) -> impl IntoView {
    view! {<i aria-hidden="true" style=format!("--icon:url(assets/icons/{name}.svg)")></i>}
}
fn art(name:&str)->String {
let slug=match name {
"Press de banca"=>"bench-press",
"Sentadilla"=>"back-squat",
"Peso muerto"=>"deadlift",
"Remo con mancuerna"=>"dumbbell-row",
"Press militar"=>"overhead-press",
"Curl de bíceps"=>"bicep-curl",
"Dominadas"=>"pull-up",
"Flexiones"=>"push-up",
"Hip thrust"=>"hip-thrust",
"Prensa de piernas"=>"leg-press",
"Zancadas"=>"forward-lunge",
"Elevaciones laterales"=>"lateral-raise",
_=>return "assets/Ejercicio.svg".into(),
};
format!("assets/exercises/{slug}.svg")
}
fn pose(name: &str) -> impl IntoView + use<> {
    view! {<img class="pose" alt="" loading="lazy" src=art(name)/>}
}
use crate::{state::Page, view_models::Vm};
use js_sys::Date;
use kurova_workout_domain::{
    entities::{Action, Book, Session},
    repositories::Repository,
    services::display,
    use_cases::find,
};
use leptos::prelude::*;

fn unit(lb: bool) -> &'static str {
    if lb { "lb" } else { "kg" }
}
fn date(ms: i64) -> String {
    let d = Date::new(&(ms as f64).into());
    format!(
        "{} {} {}",
        d.get_date(),
        [
            "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic"
        ][d.get_month() as usize],
        d.get_full_year()
    )
}
fn week(b: &Book) -> impl IntoView + use<> {
    let now = Date::new_0();
    let today = (now.get_day() + 6) % 7;
    let mut total = 0;
    let days=["L","M","X","J","V","S","D"].into_iter().enumerate().map(|(i,label)|{
 let d=Date::new(&now);d.set_hours(12);d.set_time(d.get_time()+(i as f64-today as f64)*86400000.);
 let day=date(d.get_time() as i64);
 let count=b.sessions.iter().filter(|s|s.finished.is_some_and(|t|date(t)==day)).count();
 total+=count;
 view!{<div class:today=(i==today as usize) class:done=(count>0) aria-label=format!("{day}, {count} sesiones")><small>{label}</small><strong>{d.get_date()}</strong><span>{if count>0{"✓"}else{"·"}}</span></div>}
 }).collect_view();
    view! {<div class="line"><h2>"Esta semana"</h2><span>{format!("{total} {}",if total==1{"sesión"}else{"sesiones"})}</span></div><section class="week">{days}</section>}
}
fn rows(s: &Session, lb: bool) -> impl IntoView + use<> {
    s.sets.iter().enumerate().rev().map(|(i,r)|view!{<div class="row"><small>{format!("{:02}",i+1)}</small><span>{r.exercise.clone()}</span><b>{format!("{} {} × {}",display(r.grams,lb),unit(lb),r.reps)}</b></div>}).collect_view()
}
fn home<R: Repository>(vm: Vm<R>, b: &Book) -> impl IntoView + use<R> {
    let active = b.active().is_some();
    let recent = b.sessions.iter().rev().find(|s| s.finished.is_some());
    view! {
    <section class="hero"><div class="athlete"></div><small>{if active{"SESIÓN EN CURSO"}else{"ENTRENAMIENTO LIBRE"}}</small>
    <h1>{if active{"Continúa"}else{"La última"}}<br/><em>{if active{"tu sesión."}else{"también va."}}</em></h1>
    <button class="primary" on:click=move |_|if active{vm.go(Page::Session)}else{vm.run(Action::Start)}>{if active{"Continuar"}else{"Empezar sesión"}}{icon("ArrowUpRight")}</button></section>
    <button class="routine" on:click=move |_|vm.go(Page::Routine)>{icon("ListChecks")}<span>{if b.routine.is_empty(){"Crear rutina".into()}else{format!("Mi rutina · {} ejercicios",b.routine.len())}}</span>{icon("ChevronRight")}</button>
    {week(b)}
    <div class="line"><h2>"Última sesión"</h2><button class="link" on:click=move |_|vm.go(Page::History)>"Historial"{icon("ArrowRight")}</button></div>
    {if let Some(s)=recent{view!{<article><strong>{date(s.finished.unwrap())}</strong>{rows(s,b.pounds)}</article>}.into_any()}else{view!{<article class="empty">{icon("Dumbbell")}<div><b>"Todavía sin sesiones"</b><p>"Tu última carga aparecerá aquí al terminar."</p></div></article>}.into_any()}}
    }
}
fn session<R: Repository>(vm: Vm<R>, b: &Book) -> impl IntoView + use<R> {
    let s = b.active().unwrap();
    let n = s.sets.len();
    let lb = b.pounds;
    let prev = Memo::new(move |_| {
        vm.book.with(|book| {
            book.previous(&vm.exercise.get())
                .map(|r| {
                    format!(
                        "Última serie · {} {} × {}",
                        display(r.grams, lb),
                        unit(lb),
                        r.reps
                    )
                })
                .unwrap_or_else(|| "Sin series anteriores".into())
        })
    });
    view! {
    <div class="line"><small>{if b.gym.is_empty(){"SESIÓN EN CURSO".into()}else{b.gym.clone()}}</small><button class="link" on:click=move |_|vm.go(Page::Home)>"Minimizar"{icon("ChevronDown")}</button></div>
    <h1>"Serie "<em>{format!("{:02}",n+1)}</em></h1>{clocks(vm,s,b)}
    {(!b.routine.is_empty()).then(||view!{<div class="strip">{b.routine.iter().cloned().map(|name|{let label=name.clone();let key=name.clone();view!{<button aria-pressed=move||(vm.exercise.get()==key).to_string() on:click=move |_|vm.select(name.clone())>{label}</button>}}).collect_view()}</div>})}
    <label for="exercise">"Ejercicio"</label>
    <div class="select exercise">{move||pose(&vm.exercise.get())}<select id="exercise" prop:value=move||vm.exercise.get() on:change=move|e|vm.select(event_target_value(&e))>
    {find("").map(|name|view!{<option value=name selected=move||vm.exercise.get()==name>{name}</option>}).collect_view()}
    </select>{icon("ChevronDown")}</div>
    <details><summary>{icon("Search")}"Buscar por nombre o alias"</summary>
    <input aria-label="Buscar ejercicio" placeholder="Ej. squat" type="search" prop:value=move||vm.search.get() on:input=move|e|vm.search.set(event_target_value(&e))/>
    {move||{let q=vm.search.get();let names:Vec<_>=find(&q).collect();if names.is_empty(){view!{<p>"Sin resultados. Prueba otro nombre."</p>}.into_any()}else{names.into_iter().map(move|name|view!{<button class="choice" on:click=move|e|{vm.select(name.into());if let Some(el)=event_target::<web_sys::HtmlElement>(&e).closest("details").ok().flatten(){let _=el.remove_attribute("open");}}>{pose(name)}<span>{name}</span>{icon("ChevronRight")}</button>}).collect_view().into_any()}}}
    </details>
    <p class="previous">{move||prev.get()}</p>
    <form on:submit=move|e|{e.prevent_default();vm.save()}>
    <div class="fields">
    <label>{format!("Peso ({})",unit(lb))}<input aria-invalid=move||(vm.invalid.get()=="weight").to_string() aria-describedby="form-error" inputmode="decimal" placeholder="0" prop:value=move||vm.weight.get() on:input=move|e|vm.weight.set(event_target_value(&e))/></label>
    <label>"Repeticiones"<input aria-invalid=move||(vm.invalid.get()=="reps").to_string() aria-describedby="form-error" inputmode="numeric" placeholder="8" prop:value=move||vm.reps.get() on:input=move|e|vm.reps.set(event_target_value(&e))/></label></div>
    <div id="form-error" role="alert">{move||if vm.invalid.get().is_empty(){""}else{vm.error.get()}}</div><p>"Usa 0 para ejercicios sin carga externa."</p>
    <button class="primary" disabled=move||vm.busy.get()||vm.book.with(|b|b.paused>0)>{icon("Check")}{move||if vm.book.with(|b|b.paused>0){"Sesión en pausa"}else{"Guardar serie"}}</button>
    </form>
    <div class="line"><h2>{format!("Series · {n}")}</h2>{(n>0).then(||view!{<button class="link" on:click=move |_|{if window().confirm_with_message("¿Finalizar la sesión y guardarla en el historial?").unwrap_or(false){vm.run(Action::Finish)}}>"Finalizar"{icon("ArrowRight")}</button>})}</div>
    {rows(s,lb)}{(n>0).then(||view!{<button class="link" on:click=move |_|if window().confirm_with_message("¿Quitar la última serie guardada?").unwrap_or(false){vm.run(Action::Undo)}>{icon("RotateCcw")}"Deshacer última serie"</button>})}
    }
}
fn history(b: &Book) -> impl IntoView + use<> {
    let sessions: Vec<_> = b
        .sessions
        .iter()
        .rev()
        .filter(|s| s.finished.is_some())
        .collect();
    let empty = sessions.is_empty();
    view! {<h1>"Historial"</h1>{(!empty).then(||statistics(b))}{week(b)}
    {empty.then(||view!{<article>"Aquí verás tus sesiones terminadas."</article>})}
    {sessions.into_iter().map(|s|view!{<article><div class="line"><strong>{date(s.finished.unwrap())}</strong><span>{format!("{} {}",s.sets.len(),if s.sets.len()==1{"serie"}else{"series"})}</span></div>{rows(s,b.pounds)}</article>}).collect_view()}}
}
fn settings<R: Repository>(vm: Vm<R>, b: &Book) -> impl IntoView + use<R> {
    let count = b.sessions.iter().filter(|s| s.finished.is_some()).count();
    view! {<h1>"Ajustes"</h1><h2>"Unidad de peso"</h2><div class="units">{[false,true].map(|lb|view!{<button aria-pressed=(lb==b.pounds).to_string() on:click=move |_|vm.run(Action::Unit(lb))>{if lb{"Libras · lb"}else{"Kilogramos · kg"}}</button>})}</div><p>"Puedes cambiarla sin alterar las cargas guardadas."</p>
    {preferences(vm,b)}<article><h2>{if b.destination.is_some(){"Respaldo en la nube"}else{"Perfil de invitado"}}</h2><p>"Tus series se guardan en este dispositivo. Al desinstalar la app puedes perderlas."</p>
    {(b.login_available&&b.destination.is_none()).then(||view!{<button class="primary" on:click=move |_|vm.run(Action::SignIn)>"Iniciar sesión"</button>})}{(b.login_available&&b.destination.is_some()).then(||view!{<button class="link" on:click=move |_|vm.run(Action::SignOut)>"Cerrar sesión"</button>})}{b.destination.clone().map(|url|view!{<p>{format!("Destino del respaldo · {url}")}</p><label class="auto"><input type="checkbox" checked=b.auto disabled=move||vm.syncing.get() on:change=move|e|vm.run(Action::Auto(event_target_checked(&e)))/>"Sincronizar automáticamente"</label><button class="primary" disabled=move||vm.syncing.get() on:click=move |_|if window().confirm_with_message("¿Vincular este perfil, enviar sus sesiones terminadas y recuperar el historial de la cuenta?").unwrap_or(false){vm.run(Action::Backup)}>{format!("Sincronizar ({count})")}</button>})}</article>}
}
pub fn mount<R: Repository>(repo: R, picker: fn(RwSignal<String>) -> AnyView) {
    leptos::mount::mount_to_body(move || {
        provide_context(picker);
        let vm = Vm::new(repo);
        vm.run(Action::Load);
        if let Ok(handle) =
            set_interval_with_handle(move || vm.sync_idle(), std::time::Duration::from_secs(120))
        {
            on_cleanup(move || handle.clear())
        }
        view! {<main>
        <header><img src="assets/marca.svg" alt=""/><b>"KUROVA"</b><button on:click=move |_|vm.go(Page::Settings) aria-label="Ajustes de unidad">{move||vm.book.with(|b|unit(b.pounds))}{icon("ChevronDown")}</button></header>
        <div id="feedback" role="status" class:alert=move||!vm.error.get().is_empty()>{move||if vm.error.get().is_empty()||!vm.invalid.get().is_empty(){vm.message.get()}else{vm.error.get()}}
        {move||(!vm.error.get().is_empty()&&vm.invalid.get().is_empty()).then(||view!{<button class="link" on:click=move |_|vm.run(Action::Load)>"Recargar"</button>})}</div>
        {move||(vm.busy.get()||vm.syncing.get()).then(||view!{<div class="progress" role="progressbar" aria-label="Procesando"></div>})}
        {move||if vm.ready.get(){vm.book.with(|b|{
        let page=vm.page.get();
        view!{<section class="screen">{match page{Page::Home=>home(vm,b).into_any(),Page::Routine=>routine(vm,b).into_any(),Page::Session if b.active().is_some()=>session(vm,b).into_any(),Page::History=>history(b).into_any(),Page::Settings=>settings(vm,b).into_any(),_=>home(vm,b).into_any()}}</section>
        <nav>{[(Page::Home,"Inicio","House"),(Page::Session,"Sesión","Dumbbell"),(Page::History,"Historial","ChartNoAxesCombined"),(Page::Settings,"Ajustes","SlidersHorizontal")].map(|(p,name,icon)|view!{<button aria-current=if page==p{"page"}else{"false"} on:click=move |_|if p==Page::Session&&vm.book.with_untracked(|b|b.active().is_none()){vm.run(Action::Start)}else{vm.go(p)}>{self::icon(icon)}{name}</button>})}</nav>}.into_any()
        })}else{view!{<div class="skeleton"><i></i><i></i><i></i></div>}.into_any()}}
        </main>}
    });
}
