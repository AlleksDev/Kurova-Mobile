use super::*;
use crate::state::activity::{Activity, local_day, local_midnight, monday};
use js_sys::wasm_bindgen::JsCast;

fn edit_profile<R: Repository>(
    vm: Vm<R>,
    b: &Book,
    editing: RwSignal<bool>,
) -> impl IntoView + use<R> {
    let current = b.alias.clone();
    let original = b.weekly_goal;
    let name = RwSignal::new(current.clone());
    let goal = RwSignal::new(original);
    let unchanged = Memo::new(move |_| name.get().trim() == current && goal.get() == original);
    view! {
        <form class="edit-local" hidden=move||!editing.get() on:submit=move|e|{
            e.prevent_default();
            if !unchanged.get_untracked(){vm.run(Action::EditProfile(name.get_untracked(),goal.get_untracked()))}
        }>
            <label>"Nombre del perfil (opcional)"<input id="alias" placeholder="¿Cómo te llamamos?" maxlength="30" autocomplete="nickname"
                prop:value=move||name.get() on:input=move|e|name.set(event_target_value(&e))/></label>
            <label>"Meta semanal"<span class="select">
                <select aria-label="Meta semanal" on:change=move|e|{if let Ok(n)=event_target_value(&e).parse::<u8>(){goal.set(n)}}>
                    {(0u8..=7).map(|n|view!{<option value=n.to_string() selected=n==original>{if n==0{"Sin meta".to_owned()}else{days_text(n as usize)}}</option>}).collect_view()}
                </select>{icon("ChevronDown")}
            </span></label>
            <p>"Cada día con al menos una sesión terminada cuenta una vez, de lunes a domingo. Solo en este dispositivo."</p>
            <button type="submit" class="primary" disabled=move||vm.busy.get()||unchanged.get()>{icon("Check")}"Guardar perfil"</button>
        </form>
    }
}

fn duration_text(seconds: i64) -> String {
    match seconds {
        0..60 => format!("{seconds} s"),
        60..3600 => format!("{} min", seconds / 60),
        _ => format!("{} h {:02} min", seconds / 3600, seconds % 3600 / 60),
    }
}
fn days_text(n: usize) -> String {
    if n == 1 {
        "1 día".into()
    } else {
        format!("{n} días")
    }
}

fn intensity(sets: usize) -> u8 {
    match sets {
        0 => 0,
        1..=4 => 1,
        5..=9 => 2,
        10..=14 => 3,
        _ => 4,
    }
}

const SPAN: i64 = 70;
fn calendar<R: Repository>(vm: Vm<R>, stats: Activity, today: i64) -> impl IntoView + use<R> {
    let first = monday(today) - SPAN + 7;
    let earliest = stats.days.keys().next().copied().unwrap_or(today);
    let last_active = stats.days.keys().next_back().copied().unwrap_or(today);
    let stats = StoredValue::new(stats);
    let start = RwSignal::new(first);
    let selected = RwSignal::new(if last_active < first {
        today
    } else {
        last_active
    });
    let change = move |amount: i64| {
        let next = start.get_untracked() + amount;
        let end = today.min(next + SPAN - 1);
        selected.set(stats.with_value(|a| {
            a.days
                .range(next..=end)
                .next_back()
                .map_or(end, |(day, _)| *day)
        }));
        start.set(next);
    };
    let period = move || {
        let from = start.get();
        let until = (from + SPAN - 1).min(today);
        let active = stats.with_value(|a| a.days.range(from..=until).count());
        let begin = date(local_midnight(from));
        format!(
            "{} – {} · {}",
            begin.rsplit_once(' ').map_or(begin.as_str(), |(s, _)| s),
            date(local_midnight(until)),
            if active == 1 {
                "1 día activo".to_owned()
            } else {
                format!("{active} días activos")
            }
        )
    };
    let cells = move || {
        let from = start.get();
        (0..SPAN)
            .map(move |i| {
                let day = from + i;
                if day > today {
                    return view! {<span></span>}.into_any();
                }
                let sets = stats.with_value(|a| a.days.get(&day).map_or(0, |d| d.sets));
                let label = format!(
                    "{} · {sets} {}",
                    date(local_midnight(day)),
                    if sets == 1 { "serie" } else { "series" }
                );
                view!{
                <button type="button" id=format!("day-{day}") title=label.clone() aria-label=label
                    data-level=intensity(sets) aria-current=if day==today{"date"}else{"false"}
                    aria-pressed=move||(day==selected.get()).to_string()
                    tabindex=move||if selected.get()==day{0}else{-1}
                    on:click=move |_|selected.set(day)
                    on:keydown=move |e|{
                        let target=match e.key().as_str(){
                            "ArrowUp"=>day-1, "ArrowDown"=>day+1,
                            "ArrowLeft"=>day-7, "ArrowRight"=>day+7,
                            "Home"=>from,"End"=>today.min(from+SPAN-1),_=>return,
                        };
                        e.prevent_default();
                        if let Some(el)=document().get_element_by_id(&format!("day-{target}"))
                          && let Ok(el)=el.dyn_into::<web_sys::HtmlElement>(){
                            selected.set(target);
                            let _=el.focus();
                        }
                    }></button>
            }.into_any()
            })
            .collect_view()
    };
    let detail = move || {
        let day = selected.get();
        stats.with_value(|a|{
            let record=a.days.get(&day);
            let summary=record.map_or_else(||"Sin entrenamiento".to_owned(),|d|format!("{} {} · {}",d.sets,if d.sets==1{"serie"}else{"series"},duration_text(d.seconds)));
            let items=record.map(|d|vm.book.with_untracked(|b|
                d.sessions.iter().rev().filter_map(|&i|b.sessions.get(i))
                    .map(|s|entry(s,b.pounds)).collect_view()
            ));
            view!{
                <div class="day-info" aria-live="polite"><b>{date(local_midnight(day))}</b><small>{summary}</small></div>
                {items}
            }
        })
    };
    view! {
        <article class="activity">
            <div class="line period">
                <h2>"Actividad"</h2>
                <div class="tools">
                    <button aria-label="Diez semanas anteriores" disabled=move||{start.get()<=earliest} on:click=move |_|change(-SPAN)>{icon("ChevronRight")}</button>
                    <button aria-label="Diez semanas siguientes" disabled=move||{start.get()>=first} on:click=move |_|change(SPAN)>{icon("ChevronRight")}</button>
                </div>
            </div>
            <small class="period-label">{period}</small>
            <div class="heatmap" role="group" aria-label="Series por día. Usa las flechas para recorrer el calendario.">
                <div class="weekdays" aria-hidden="true">{DAYS.map(|d|view!{<span>{d}</span>})}</div>
                <div class="cells">{cells}</div>
            </div>
            <div class="key"><span>"Series por día"</span>
                {["0","1–4","5–9","10–14","15+"].into_iter().enumerate().map(|(level,text)|view!{<span data-level=level>{text}</span>}).collect_view()}
            </div>
            {detail}
        </article>
    }
}

pub(super) fn profile<R: Repository>(vm: Vm<R>, b: &Book) -> impl IntoView + use<R> {
    let today = local_day(Date::now() as i64);
    let stats = Activity::from_book(b, today, local_day);
    let connected = b.destination.is_some();
    let name = if b.alias.is_empty() {
        if connected {
            "Mi perfil"
        } else {
            "Perfil local"
        }
    } else {
        &b.alias
    }
    .to_owned();
    let initials = b
        .alias
        .split_whitespace()
        .take(2)
        .filter_map(|w| w.chars().next())
        .collect::<String>()
        .to_uppercase();
    let volume = stats.volume as f64 / if b.pounds { 453.59237 } else { 1000. };
    let summary = [
        (stats.sessions.to_string(), "Sesiones"),
        (stats.days.len().to_string(), "Días activos"),
        (duration_text(stats.seconds), "Tiempo activo"),
    ];
    let totals = [
        ("Flame", "Racha actual", days_text(stats.current)),
        ("Trophy", "Mejor racha", days_text(stats.best)),
        ("Layers", "Series", stats.sets.to_string()),
        ("Activity", "Repeticiones", stats.reps.to_string()),
        (
            "Weight",
            "Volumen",
            format!(
                "{} {}",
                format!("{volume:.1}")
                    .trim_end_matches(".0")
                    .replace('.', ","),
                unit(b.pounds)
            ),
        ),
        ("Target", "Rutinas guardadas", b.plans.len().to_string()),
    ];
    let auto = b.auto;
    let days = stats.days.range(monday(today)..=today).count();
    let goal = usize::from(b.weekly_goal);
    let editing = RwSignal::new(false);
    view! {
        <article class="identity">
            <div class="person">
                <span class="avatar" aria-hidden="true">{if initials.is_empty(){icon("UserRound").into_any()}else{initials.into_any()}}</span>
                <div><h2>{name}</h2>
                    <small>{if b.gym.is_empty(){if connected{"Cuenta conectada".to_owned()}else{"En este dispositivo".to_owned()}}else{b.gym.clone()}}</small>
                </div>
                <button class="link edit-profile" aria-label="Editar perfil" aria-expanded=move||editing.get().to_string() on:click=move |_|editing.update(|open|*open=!*open)>{icon("Pencil")}</button>
            </div>
            {edit_profile(vm,b,editing)}
            <div class="profile-totals">{summary.map(|(value,title)|view!{<div><b>{value}</b><small>{title}</small></div>})}</div>
            {(goal>0).then(||view!{<div class="weekly-goal">
                <div>{icon("Target")}<b>"Meta semanal"</b><span>{format!("{days} de {goal} {}",if goal==1{"día"}else{"días"})}</span></div>
                <progress aria-label="Días activos esta semana" max=goal value=days.min(goal)></progress>
                {(days>=goal).then(||view!{<small>"Meta cumplida esta semana"</small>})}
            </div>})}
        </article>
        {calendar(vm,stats,today)}
        <h2>"Balance total"</h2>
        <article class="balance">{totals.map(|(glyph,label,value)|view!{
            <div>{icon(glyph)}<span><small>{label}</small><b>{value}</b></span></div>
        })}</article>
        <h2>"Cuenta y respaldo"</h2>
        <article class="backup">
          <button class="choice" on:click=move |_|vm.go(Page::Settings)>
            {icon(if connected{"Cloud"}else{"HardDrive"})}
            <span><b>{if connected{"Respaldo en la nube"}else{"Almacenamiento local"}}</b>
            <small>{move||if vm.syncing.get(){"Sincronizando…"}else if !connected{"Historial en este dispositivo"}else if auto{"Respaldo automático activado"}else{"Respaldo manual"}}</small></span>{icon("ChevronRight")}
          </button>
        </article>
    }
}
