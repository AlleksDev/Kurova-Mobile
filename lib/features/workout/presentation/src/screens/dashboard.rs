use super::*;
pub(super) fn home<R: Repository>(vm: Vm<R>, b: &Book) -> impl IntoView + use<R> {
    let now = Date::new_0();
    use crate::state::activity::{Activity, local_day, local_midnight, monday};
    let current_day = local_day(now.get_time() as i64);
    let today = (current_day - monday(current_day)) as usize;
    let stats = Activity::from_book(b, current_day, local_day);
    let offset = vm.weeks_ago.get();
    let start = monday(current_day) - i64::from(offset) * 7;
    let cutoff = local_midnight(start + 7);
    let mut total = 0;
    let mut seconds = 0;
    let counts: [usize; 7] = std::array::from_fn(|i| {
        let Some(d) = stats.days.get(&(start + i as i64)) else {
            return 0;
        };
        total += d.sessions.len();
        seconds += d.seconds;
        d.sessions.len()
    });
    let greeting = match now.get_hours() {
        5..=11 => "Buenos días",
        12..=18 => "Buenas tardes",
        _ => "Buenas noches",
    };
    let greeting = match b.alias.split_whitespace().next() {
        Some(first) => format!("{greeting}, {first}"),
        None => greeting.to_owned(),
    };
    let streak = match stats.current {
        1 => "1 día de racha".to_string(),
        n => format!("{n} días de racha"),
    };
    let scheduled = b
        .plans
        .iter()
        .filter(|p| p.days & (1 << today) != 0)
        .collect::<Vec<_>>();
    let latest = b.sessions.iter().rev().find(|s| s.finished.is_some());
    view! {
        <article class="summary">
        <div class="welcome"><h2>{greeting}</h2><span class="streak">{icon("Flame")}{streak}</span></div>
        <div class="line period"><h2>{if offset==0{"Esta semana"}else{"Semana"}}</h2>
    <div class="tools"><button aria-label="Semana anterior" on:click=move |_|vm.weeks_ago.update(|n|*n+=1)>{icon("ChevronRight")}</button>
    <small>{format!("{} – {}",date(local_midnight(start)).split_whitespace().take(2).collect::<Vec<_>>().join(" "),date(local_midnight(start+6)))}</small>
    <button aria-label="Semana siguiente" disabled={offset==0} on:click=move |_|vm.weeks_ago.update(|n|*n=n.saturating_sub(1))>{icon("ChevronRight")}</button></div></div>
        <div class="week">{(0..7).map(|i|{let d=Date::new(&(local_midnight(start+i as i64) as f64).into());view!{<div class:today=(i==today&&offset==0) class:trained=(counts[i]>0) aria-label=format!("{}, {} sesiones",date(d.get_time()as i64),counts[i])><small>{if i==today&&offset==0{"Hoy"}else{DAYS[i]}}</small><b>{d.get_date()}</b>{if counts[i]>0{icon("Check").into_any()}else{view!{<span></span>}.into_any()}}</div>}}).collect_view()}</div>
        <div class="week-total"><span>{format!("{total} {}",if total==1{"sesión"}else{"sesiones"})}</span><span>{icon("Clock3")}{if seconds<60{format!("{seconds} s")}else{format!("{} min",seconds/60)}}</span></div>
        </article>
        {b.active().is_some().then(||view!{<button class="primary" on:click=move |_|vm.go(Page::Session)>{icon("Play")}"Continuar sesión"</button>})}
        {latest.is_some().then(||view!{<div class="line trend-title"><h2>"Progreso"</h2>{icon("ChartNoAxesCombined")}</div><article class="report">{chart::chart(b,cutoff,None)}</article>})}
        <div class="line"><h2>{if !scheduled.is_empty(){"Para hoy"}else{"Mis rutinas"}}</h2><button class="link" on:click=move |_|vm.go(Page::Plans)>"Ver todas"{icon("ChevronRight")}</button></div>
        {if b.plans.is_empty(){view!{<button class="primary" on:click=move |_|vm.plan(Plan::default(),Page::Editor)>{icon("Plus")}"Crear rutina"</button>}.into_any()}
        else{let plans=if scheduled.is_empty(){b.plans.iter().take(2).collect()}else{scheduled};view!{<div class="stack">{plans.into_iter().map(|p|plan_row(vm,p)).collect_view()}</div>}.into_any()}}
        {b.active().is_none().then(||view!{<button class="secondary" on:click=move |_|vm.run(Action::Start)>{icon("Play")}"Entrenamiento libre"</button>})}
        <div class="line"><h2>"Última sesión"</h2><button class="link" on:click=move |_|vm.go(Page::History)>"Historial"{icon("ChevronRight")}</button></div>
        {latest.map(|s|entry(s,b.pounds))}{latest.is_none().then(||view!{<p>"Tu resumen aparecerá al terminar el primer entrenamiento."</p>})}
        }
}
