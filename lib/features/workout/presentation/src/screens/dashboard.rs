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
    let latest = b.sessions.iter().rev().find(|s| s.finished.is_some());
    view! {
        <div class="dashboard" class:populated=latest.is_some()><div><article class="summary">
        <div class="welcome"><h2>{greeting}</h2><span class="streak">{icon("Flame")}{streak}</span></div>
        <div class="line period"><h2>{if offset==0{"Esta semana"}else{"Semana"}}</h2>
    <div class="tools"><button aria-label="Semana anterior" on:click=move |_|vm.weeks_ago.update(|n|*n+=1)>{icon("ChevronRight")}</button>
    <small>{format!("{} – {}",date(local_midnight(start)).split_whitespace().take(2).collect::<Vec<_>>().join(" "),date(local_midnight(start+6)))}</small>
    <button aria-label="Semana siguiente" disabled={offset==0} on:click=move |_|vm.weeks_ago.update(|n|*n=n.saturating_sub(1))>{icon("ChevronRight")}</button></div></div>
        <div class="week">{(0..7).map(|i|{let d=Date::new(&(local_midnight(start+i as i64) as f64).into());view!{<div class:today=(i==today&&offset==0) class:trained=(counts[i]>0) aria-label=format!("{}, {} sesiones",date(d.get_time()as i64),counts[i])><small>{if i==today&&offset==0{"Hoy"}else{DAYS[i]}}</small><b>{d.get_date()}</b>{if counts[i]>0{icon("Check").into_any()}else{view!{<span></span>}.into_any()}}</div>}}).collect_view()}</div>
        <div class="week-total"><span>{format!("{total} {}",if total==1{"sesión"}else{"sesiones"})}</span><span>{icon("Clock3")}{if seconds<60{format!("{seconds} s")}else{format!("{} min",seconds/60)}}</span></div>
        </article>
        {(offset==0||b.active().is_some()).then(||upcoming(vm,b,today))}
        <div class="other-training">
            {b.active().is_none().then(||view!{<button class="link" on:click=move |_|vm.run(Action::Start)>{icon("Dumbbell")}"Entrenamiento libre"</button>})}
            {(!b.plans.is_empty()).then(||view!{<button class="link" on:click=move |_|vm.go(Page::Plans)>"Mis rutinas"{icon("ChevronRight")}</button>})}
        </div></div>
        <div class="results" hidden=latest.is_none()>
        {latest.is_some().then(||view!{<div class="line trend-title"><h2>"Progreso"</h2>{icon("ChartNoAxesCombined")}</div><article class="report">{chart::chart(b,cutoff,None)}</article>})}
        <div class="line"><h2>"Última sesión"</h2><button class="link" on:click=move |_|vm.go(Page::History)>"Historial"{icon("ChevronRight")}</button></div>
        {latest.map(|s|entry(s,b.pounds))}
        </div></div>
    }
}

fn upcoming<R: Repository>(vm: Vm<R>, b: &Book, today: usize) -> AnyView {
    use crate::state::{next_day, suggested_plan};
    if let Some(s) = b.active() {
        let title = b.live.title();
        let done = s.sets.len();
        let n = b.live.sets_per_session();
        let completed: usize = b
            .live
            .items
            .iter()
            .map(|t| t.count(s).min(t.series as usize))
            .sum();
        return view!{
            <article class="up-next">
                <div class="eyebrow">{icon("Timer")}{if b.paused>0{"Sesión en pausa"}else{"Sesión en curso"}}</div>
                <h2 class="heading">{title}</h2>
                <small>{if done==1{"1 serie registrada".to_string()}else{format!("{done} series registradas")}}</small>
                {(n>0).then(||view!{<progress aria-label="Series previstas completadas" value=completed max=n></progress>})}
                <button class="primary" on:click=move |_|vm.go(Page::Session)>{icon("Play")}"Continuar sesión"</button>
            </article>}.into_any();
    }
    let chosen = vm.home_choice.with_untracked(|id| {
        id.as_ref()
            .and_then(|key| b.plans.iter().position(|p| &p.id == key))
    });
    let Some(initial) = chosen.or_else(|| suggested_plan(&b.plans, today)) else {
        return view!{
            <article class="up-next">
                <div class="eyebrow">{icon("CalendarDays")}"Sin rutinas guardadas"</div>
                <h2>"Organiza tu semana"</h2>
                <p>"Elige una plantilla o combina tus ejercicios y repite la rutina cuando quieras."</p>
                <button class="primary" on:click=move |_|vm.plan(Plan::default(),Page::Editor)>{icon("Plus")}"Crear rutina"</button>
            </article>
        }.into_any();
    };
    let selected = RwSignal::new(initial);
    let choose = move |ev| {
        if let Ok(i) = event_target_value(&ev).parse::<usize>()
            && let Some(id) = vm
                .book
                .with_untracked(|book| book.plans.get(i).map(|p| p.id.clone()))
        {
            vm.home_choice.set(Some(id));
            selected.set(i);
        }
    };
    view!{
        <article class="up-next">
            <div class="next-head" class:single=b.plans.len()==1>
                <div class="eyebrow">{icon("CalendarDays")}{move||vm.book.with_untracked(|b| match b.plans.get(selected.get()).and_then(|p|next_day(p.days,today)){
                    None=>"Sin día fijo".to_string(),
                    Some(0)=>"Para hoy".into(),
                    Some(1)=>"Mañana".into(),
                    Some(n)=>format!("Próxima sesión · {}",DAYS[(today+n)%7]),
                })}</div>
                {(b.plans.len()>1).then(||view!{<label class="swap-plan">"Cambiar"{icon("ChevronDown")}
                    <select aria-label="Elegir rutina" on:change=choose>
                        {b.plans.iter().enumerate().map(|(i,p)|view!{<option value=i.to_string() selected=i==initial>{format!("{} · {}",p.title(),schedule(p))}</option>}).collect_view()}
                    </select>
                </label>})}
            </div>
            {move||{
                let index=selected.get();
                let plan=vm.book.with_untracked(|b|b.plans[index].clone());
                let p=&plan;
                let id=p.id.clone();
                let title=p.title();
                let illustration=p.items.first().map(|t|pose(&t.exercise));
                let n=p.items.len();
                let count=p.sets_per_session();
                view!{<button class="next-body" on:click=move |_|vm.plan(plan.clone(),Page::Preview)>
                    <span><b>{title}</b>
                    <small>{format!("{n} {} · {count} {}",if n==1{"ejercicio"}else{"ejercicios"},if count==1{"serie"}else{"series"})}</small>
                    <span class="see-plan">"Ver rutina"{icon("ChevronRight")}</span></span>
                    {illustration}
                </button>
                <button class="primary" disabled=move||vm.busy.get() on:click=move |_|vm.run(Action::Begin(id.clone()))>{icon("Play")}"Iniciar rutina"</button>}
            }}
        </article>
    }.into_any()
}
