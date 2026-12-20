use super::*;
pub(super) fn rows(s: &Session, lb: bool) -> impl IntoView + use<> {
    let mut names = vec![];
    for r in &s.sets {
        if !names.contains(&r.exercise) {
            names.push(r.exercise.clone())
        }
    }
    names.into_iter().map(|name|{
let summary=s.sets.iter().filter(|r|r.exercise==name).map(|r|format!("{} {} × {}",display(r.grams,lb),unit(lb),r.reps)).collect::<Vec<_>>().join("  ·  ");
view!{<div class="row">{pose(&name)}<span><b>{name}</b><small>{summary}</small></span></div>}
}).collect_view()
}
fn elapsed(s: &Session) -> i64 {
    (s.finished.unwrap_or(s.started) - s.started - s.paused_ms.unwrap_or(0)).max(0) / 1000
}
fn entry(s: &Session, lb: bool) -> impl IntoView + use<> {
    let seconds = elapsed(s);
    view! {<details class="entry"><summary>{icon("CalendarCheck")}<span><b>{s.routine.clone().unwrap_or_else(||"Entrenamiento libre".into())}</b><small>{format!("{} · {} min {:02} s · {} {}",date(s.finished.unwrap()),seconds/60,seconds%60,s.sets.len(),if s.sets.len()==1{"serie"}else{"series"})}</small></span>{icon("ChevronDown")}</summary>{rows(s,lb)}</details>}
}
pub(super) fn history(b: &Book) -> impl IntoView + use<> {
    let sessions: Vec<_> = b
        .sessions
        .iter()
        .rev()
        .filter(|s| s.finished.is_some())
        .collect();
    view! {
    {if sessions.is_empty(){view!{<article class="empty">{icon("CalendarDays")}<b>"Sin entrenamientos todavía"</b><p>"Al finalizar una sesión verás aquí su duración y las series de cada ejercicio."</p></article>}.into_any()}else{view!{{statistics(b)}<h2>"Entrenamientos"</h2>
    {sessions.into_iter().map(|s|entry(s,b.pounds)).collect_view()}}.into_any()}}
    }
}
pub(super) fn home<R: Repository>(vm: Vm<R>, b: &Book) -> impl IntoView + use<R> {
    let now = Date::new_0();
    let today = ((now.get_day() + 6) % 7) as usize;
    let offset = vm.weeks_ago.get();
    let monday = Date::new(&now);
    monday.set_hours(12);
    monday.set_time(monday.get_time() - (today as f64 + offset as f64 * 7.) * 86400000.);
    let mut counts = [0; 7];
    let mut total = 0;
    let mut seconds = 0;
    let mut sets = 0;
    let mut load = 0u64;
    let dates = (0..7)
        .map(|i| Date::new(&(monday.get_time() + i as f64 * 86400000.).into()))
        .collect::<Vec<_>>();
    for s in b.sessions.iter().rev().filter(|s| s.finished.is_some()) {
        let ms = s.finished.unwrap();
        if ms < monday.get_time() as i64 - 86400000 {
            break;
        }
        let d = Date::new(&(ms as f64).into());
        let i = ((d.get_day() + 6) % 7) as usize;
        if d.get_date() != dates[i].get_date()
            || d.get_month() != dates[i].get_month()
            || d.get_full_year() != dates[i].get_full_year()
        {
            continue;
        }
        counts[i] += 1;
        total += 1;
        seconds += elapsed(s);
        sets += s.sets.len();
        load += s
            .sets
            .iter()
            .map(|r| r.grams as u64 * r.reps as u64)
            .sum::<u64>();
    }
    let volume = load as f64 / if b.pounds { 453.59237 } else { 1000. };
    let scheduled = b
        .plans
        .iter()
        .filter(|p| p.days & (1 << today) != 0)
        .collect::<Vec<_>>();
    let latest = b.sessions.iter().rev().find(|s| s.finished.is_some());
    view! {
        <div class="line period"><h2>{if offset==0{"Esta semana"}else{"Semana"}}</h2>
    <div class="tools"><button aria-label="Semana anterior" on:click=move |_|vm.weeks_ago.update(|n|*n+=1)>{icon("ChevronRight")}</button>
    <small>{format!("{} – {}",date(dates[0].get_time()as i64).split_whitespace().take(2).collect::<Vec<_>>().join(" "),date(dates[6].get_time()as i64))}</small>
    <button aria-label="Semana siguiente" disabled={offset==0} on:click=move |_|vm.weeks_ago.update(|n|*n=n.saturating_sub(1))>{icon("ChevronRight")}</button></div></div>
        <article class="summary">
        <div class="week">{dates.iter().enumerate().map(|(i,d)|view!{<div class:today=(i==today&&offset==0) class:trained=(counts[i]>0) aria-label=format!("{}, {} sesiones",date(d.get_time()as i64),counts[i])><small>{if i==today&&offset==0{"Hoy"}else{DAYS[i]}}</small><b>{d.get_date()}</b>{if counts[i]>0{icon("Check").into_any()}else{view!{<span></span>}.into_any()}}</div>}).collect_view()}</div>
        <div class="metrics">{[("Dumbbell","Sesiones",total.to_string()),("Clock3","Tiempo",if seconds<60{format!("{seconds} s")}else{format!("{} min",seconds/60)}),("ListChecks","Series",sets.to_string()),("ChartNoAxesCombined","Volumen",format!("{volume:.1} {}",unit(b.pounds)))].map(|(ico,label,value)|view!{<div><small>{icon(ico)}{label}</small><strong>{value}</strong></div>})}</div>
        </article>
        <div class="line"><h2>{if b.active().is_some(){"En curso"}else if !scheduled.is_empty(){"Para hoy"}else{"Mis rutinas"}}</h2><button class="link" on:click=move |_|vm.go(Page::Plans)>"Ver todas"{icon("ChevronRight")}</button></div>
        {if let Some(s)=b.active(){view!{<button class="primary" on:click=move |_|vm.go(Page::Session)>{icon("Play")}"Continuar sesión"</button><p>{format!("{} · {} series",b.live.title(),s.sets.len())}</p>}.into_any()}
        else if b.plans.is_empty(){view!{<button class="primary" on:click=move |_|vm.plan(Plan::default(),Page::Editor)>{icon("Plus")}"Crear rutina"</button>}.into_any()}
        else{let plans=if scheduled.is_empty(){b.plans.iter().take(2).collect()}else{scheduled};view!{<div class="stack">{plans.into_iter().map(|p|plan_row(vm,p)).collect_view()}</div>}.into_any()}}
        {b.active().is_none().then(||view!{<button class="secondary" on:click=move |_|vm.run(Action::Start)>{icon("Play")}"Entrenamiento libre"</button>})}
        <div class="line"><h2>"Última sesión"</h2><button class="link" on:click=move |_|vm.go(Page::History)>"Historial"{icon("ChevronRight")}</button></div>
        {latest.map(|s|entry(s,b.pounds))}{latest.is_none().then(||view!{<p>"Tu resumen aparecerá al terminar el primer entrenamiento."</p>})}
        }
}
