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
pub(super) fn elapsed(s: &Session) -> i64 {
    (s.finished.unwrap_or(s.started) - s.started - s.paused_ms.unwrap_or(0)).max(0) / 1000
}
pub(super) fn entry(s: &Session, lb: bool) -> impl IntoView + use<> {
    let seconds = elapsed(s);
    view! {<details class="entry"><summary>{icon("CalendarCheck")}<span><b>{s.routine.clone().unwrap_or_else(||"Entrenamiento libre".into())}</b><small>{format!("{} · {} min {:02} s · {} {}",date(s.finished.unwrap()),seconds/60,seconds%60,s.sets.len(),if s.sets.len()==1{"serie"}else{"series"})}</small></span>{icon("ChevronDown")}</summary>{rows(s,lb)}</details>}
}
pub(super) fn history<R: Repository>(vm: Vm<R>, b: &Book) -> impl IntoView + use<R> {
    let sessions: Vec<_> = b
        .sessions
        .iter()
        .rev()
        .filter(|s| s.finished.is_some())
        .collect();
    let page = vm.history_page;
    const SIZE: usize = 12;
    let pages = sessions.len().div_ceil(SIZE);
    let current = page.get().min(pages.saturating_sub(1));
    let jump = move |index: usize| {
        page.set(index);
        window().scroll_to_with_x_and_y(0., 0.);
    };
    view! {
    {if sessions.is_empty(){view!{<article class="empty">{icon("CalendarDays")}<b>"Sin entrenamientos todavía"</b><p>"Al finalizar una sesión verás aquí su duración y las series de cada ejercicio."</p></article>}.into_any()}else{view!{{statistics(b)}<h2>"Entrenamientos"</h2>
        {sessions.into_iter().skip(current*SIZE).take(SIZE).map(|s|entry(s,b.pounds)).collect_view()}
    {(pages>1).then(||view!{<div class="line"><button class="link" disabled={current==0} on:click=move |_|jump(current.saturating_sub(1))>{icon("ArrowLeft")}"Anterior"</button><small>{format!("{} / {pages}",current+1)}</small><button class="link" disabled={current+1>=pages} on:click=move |_|jump(current+1)>"Siguiente"{icon("ArrowRight")}</button></div>})}}.into_any()}}
        }
}
