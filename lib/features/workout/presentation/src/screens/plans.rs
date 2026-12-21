use super::*;
pub(super) const DAYS: [&str; 7] = ["Lun", "Mar", "Mié", "Jue", "Vie", "Sáb", "Dom"];
pub(super) fn schedule(p: &Plan) -> String {
    if p.days == 0 {
        return "Sin día fijo".into();
    }
    DAYS.iter()
        .enumerate()
        .filter_map(|(i, d)| (p.days & (1 << i) != 0).then_some(*d))
        .collect::<Vec<_>>()
        .join(" · ")
}
pub(super) fn plan_row<R: Repository>(vm: Vm<R>, p: &Plan) -> impl IntoView + use<R> {
    let plan = p.clone();
    let n = p.items.len();
    view! {<button class="plan choice" on:click=move |_|vm.plan(plan.clone(),Page::Preview)>
    {p.items.first().map(|t|pose(&t.exercise))}<span><b>{p.title()}</b>{(!p.goal.is_empty()).then(||view!{<small class="goal">{p.goal.clone()}</small>})}<small>{format!("{} · {n} {}",schedule(p),if n==1{"ejercicio"}else{"ejercicios"})}</small></span>{icon("ChevronRight")}</button>}
}
pub(super) fn library<R: Repository>(vm: Vm<R>, b: &Book) -> impl IntoView + use<R> {
    view! {
    <div class="line"><h2>{format!("Mis rutinas · {}",b.plans.len())}</h2><button class="primary compact" on:click=move |_|vm.plan(Plan::default(),Page::Editor)>{icon("Plus")}"Crear rutina"</button></div>
    {b.plans.is_empty().then(||view!{<article class="empty">{icon("CalendarDays")}<b>"Organiza tu semana"</b><p>"Crea una rutina para uno o varios días. También puedes entrenar sin un plan."</p></article>})}
    <div class="stack">{b.plans.iter().map(|p|plan_row(vm,p)).collect_view()}</div>
    <button class="secondary" on:click=move |_|if b_active(vm){vm.go(Page::Session)}else{vm.run(Action::Start)}>{icon("Dumbbell")}{if b.active().is_some(){"Continuar sesión"}else{"Entrenamiento libre"}}</button>
    }
}
fn b_active<R: Repository>(vm: Vm<R>) -> bool {
    vm.book.with_untracked(|b| b.active().is_some())
}
pub(super) fn start<R: Repository>(vm: Vm<R>, b: &Book) -> impl IntoView + use<R> {
    view! {
    <h2>"Elige cómo entrenar"</h2><button class="primary" on:click=move |_|vm.run(Action::Start)>{icon("Play")}"Empezar sesión libre"</button>
    <div class="line"><h2>"Mis rutinas"</h2><button class="link" on:click=move |_|vm.plan(Plan::default(),Page::Editor)>{icon("Plus")}"Crear rutina"</button></div>
    {b.plans.is_empty().then(||view!{<p>"Crea una rutina para repetir los mismos ejercicios cada semana."</p>})}
    <div class="stack">{b.plans.iter().map(|p|plan_row(vm,p)).collect_view()}</div>
    }
}
pub(super) fn preview<R: Repository>(vm: Vm<R>, b: &Book) -> impl IntoView + use<R> {
    let p = vm.draft.get_untracked();
    let key = p.id.clone();
    let del = key.clone();
    let active = b.active().is_some();
    let copy = p.duplicate();
    let weekly = p.weekly_sets();
    view! {
    <article class="plan-brief">
        <div class="eyebrow">{icon("CalendarDays")}{schedule(&p)}</div>
        <h2 class="heading">{p.title()}</h2>
        {(!p.goal.is_empty()).then(||view!{<b class="goal">{p.goal.clone()}</b>})}
        {(!p.description.is_empty()).then(||view!{<p>{p.description.clone()}</p>})}
        <div class="dose">
            <span><b>{p.items.len()}</b><small>"Ejercicios"</small></span>
            <span><b>{p.sets_per_session()}</b><small>"Series por sesión"</small></span>
            {weekly.map(|n|view!{<span><b>{n}</b><small>"Series por semana"</small></span>})}
        </div>
    </article>
    <h2>"Ejercicios"</h2>
    <div class="stack">{p.items.iter().enumerate().map(|(i,t)|item(vm,Page::Preview,i,t,b.pounds,None)).collect_view()}</div>
    <details class="manage">
        <summary>{icon("SlidersHorizontal")}"Gestionar rutina"{icon("ChevronDown")}</summary>
        {p.created_ms.map(|ms|view!{<small>{format!("Creada el {}",date(ms))}</small>})}
        {p.updated_ms.filter(|ms|Some(*ms)!=p.created_ms).map(|ms|view!{<small>{format!("Última edición · {}",date(ms))}</small>})}
        <button class="link" on:click=move |_|vm.plan(copy.clone(),Page::Editor)>{icon("Copy")}"Duplicar rutina"</button>
        <button class="link danger" on:click=move |_|if confirm("¿Eliminar la rutina? Las sesiones y el historial se conservarán."){vm.run(Action::DeletePlan(del.clone()))}>{icon("Trash2")}"Eliminar rutina"</button>
    </details>
    <div class="savebar"><button class="primary" disabled=move||vm.busy.get() on:click=move |_|if active{vm.go(Page::Session)}else{vm.run(Action::Begin(key.clone()))}>{icon("Play")}{if active{"Volver a sesión activa"}else{"Iniciar rutina"}}</button></div>
    }
}
fn item<R: Repository>(
    vm: Vm<R>,
    from: Page,
    i: usize,
    t: &Target,
    lb: bool,
    session: Option<&Session>,
) -> impl IntoView + use<R> {
    let count = session.map_or(0, |s| t.count(s));
    let done = count >= usize::from(t.series);
    let info = if from == Page::Session {
        format!(
            "{count}/{} series · {} {} × {}",
            t.series,
            display(t.grams, lb),
            unit(lb),
            t.reps
        )
    } else {
        format!(
            "{} × {} reps · {} {} · {} s",
            t.series,
            t.reps,
            display(t.grams, lb),
            unit(lb),
            t.rest
        )
    };
    let name = t.exercise.clone();
    let question = format!(
        "¿Registrar las {} series restantes de {} con {} {} × {} repeticiones?",
        usize::from(t.series).saturating_sub(count),
        name,
        display(t.grams, lb),
        unit(lb),
        t.reps
    );
    view! {<div class="exercise-row" class:done=done><button class="choice" on:click=move |_|vm.open(from,i)>
    {pose(&t.exercise)}<span><b>{t.exercise.clone()}</b><small>{info}</small></span>{icon("ChevronRight")}</button>
    {(from==Page::Session).then(||view!{<button class="mark" aria-label=format!("{} {}",if done{"Completado"}else{"Completar"},name) disabled=move||done||vm.busy.get()||vm.book.with(|b|b.paused>0) on:click=move |_|if confirm(&question){vm.run(Action::Complete(name.clone()))}>{icon(if done{"SquareCheck"}else{"Square"})}</button>})}
    </div>}
}
pub(super) fn session<R: Repository>(vm: Vm<R>, b: &Book) -> impl IntoView + use<R> {
    let s = b.active().unwrap();
    let p = &b.live;
    let done = p
        .items
        .iter()
        .filter(|t| t.count(s) >= t.series as usize)
        .count();
    let total = p.items.len();
    let empty = s.sets.is_empty();
    let partial = done < total;
    let extra = s
        .sets
        .iter()
        .filter(|r| !p.items.iter().any(|t| t.exercise == r.exercise))
        .count();
    view! {
    <h2 class="heading">{p.title()}</h2>{(!b.gym.is_empty()).then(||view!{<p>{b.gym.clone()}</p>})}
    {clocks(vm,s,b,clock_tick())}
    <div class="line"><h2>"Ejercicios"</h2><small>{format!("{done} de {total} completados")}</small></div>
    {(total>0).then(||view!{<progress value=done max=total></progress>})}
    <div class="stack">{p.items.iter().enumerate().map(|(i,t)|item(vm,Page::Session,i,t,b.pounds,Some(s))).collect_view()}</div>
    {(total<12).then(||view!{<button class="secondary" on:click=move |_|vm.pick(Page::Session,None)>{icon("Plus")}"Añadir ejercicio"</button>})}
    {(extra>0).then(||view!{<p>{format!("{extra} series anteriores al cambio se conservan.")}</p>})}
    {(!empty).then(||view!{<details><summary>{format!("Series registradas · {}",s.sets.len())}{icon("ChevronDown")}</summary>{super::history::rows(s,b.pounds)}
    <button class="link" on:click=move |_|if confirm("¿Deshacer la última serie?"){vm.run(Action::Undo)}>{icon("RotateCcw")}"Deshacer última serie"</button></details>})}
    {if empty{view!{<button class="link danger" on:click=move |_|if confirm("¿Cancelar esta sesión sin series?"){vm.run(Action::Cancel)}>"Cancelar sesión"</button>}.into_any()}else{view!{<button class="primary" on:click=move |_|if confirm(if partial{"Quedan ejercicios pendientes. ¿Finalizar solo con las series registradas?"}else{"¿Finalizar y guardar en el historial?"}){vm.run(Action::Finish)}>{icon("Check")}"Finalizar sesión"</button>}.into_any()}}
    }
}
pub(super) fn editor<R: Repository>(vm: Vm<R>, b: &Book) -> impl IntoView + use<R> {
    let d = vm.draft;
    let lb = b.pounds;
    let organize = RwSignal::new(false);
    let movements = Memo::new(move |_| d.with(|p| p.items.clone()));
    let meta = d.with_untracked(|p| !p.goal.is_empty() || !p.description.is_empty());
    view! {
    <label>"Nombre (opcional)"<input maxlength="60" placeholder="Ej. Pierna y glúteos" prop:value=move||d.with(|p|p.name.clone()) on:input=move|e|d.update(|p|p.name=event_target_value(&e))/></label>
    <h2 id="day-label">"Días de entrenamiento"</h2>
    <div class="days" role="group" aria-labelledby="day-label">{DAYS.into_iter().enumerate().map(|(i,name)|view!{<button aria-pressed=move||d.with(|p|p.days&(1<<i)!=0).to_string() on:click=move |_|d.update(|p|p.days^=1<<i)>{name}</button>}).collect_view()}</div>
    <p>{move||d.with(|p| match (p.days.count_ones(),p.weekly_sets()) {
        (0,_)=>"Sin día fijo. Entrena cuando quieras.".into(),
        (n,Some(sets)) if sets>0=>format!("{n} {} · {sets} {} por semana",if n==1{"día"}else{"días"},if sets==1{"serie"}else{"series"}),
        _=>"Puedes marcar más de un día.".into()
    })}</p>
    <details class="plan-options" open=meta>
        <summary>{icon("Target")}<span>"Objetivo y descripción"<small>"Opcional"</small></span>{icon("ChevronDown")}</summary>
        <label>"Objetivo"<span class="select">
        <select on:change=move|e|d.update(|p|p.goal=event_target_value(&e))>
            <option value="">"Sin definir"</option>
            {kurova_workout_domain::entities::GOALS.map(|goal|view!{<option selected=d.with_untracked(|p|p.goal==goal) value=goal>{goal}</option>})}
        </select>{icon("ChevronDown")}</span></label>
        <label>"Descripción"<textarea rows="3" maxlength="240" placeholder="Enfoque o indicaciones para esta rutina" prop:value=move||d.with(|p|p.description.clone()) on:input=move|e|d.update(|p|p.description=event_target_value(&e))></textarea></label>
        <small>{move||d.with(|p|p.description.encode_utf16().count())}" / 240"</small>
    </details>
    <div class="line"><h2>"Ejercicios · "{move||movements.with(Vec::len)}" / 12"</h2>
    {move||(!movements.with(Vec::is_empty)).then(||view!{<button class="link" aria-pressed=move||organize.get().to_string() on:click=move |_|organize.update(|v|*v=!*v)>{move||if organize.get(){"Listo"}else{"Organizar"}}</button>})}</div>
    {move||{let items=movements.get();let n=items.len();
    if n==0{view!{<div class="templates"><p>"Empieza con una plantilla o elige tus ejercicios."</p>
    {[("Cuerpo completo",["Sentadilla","Press de banca","Remo con mancuerna"]),("Sin equipo",["Flexiones","Zancadas","Sentadilla"])].map(|(title,list)|view!{<button class="choice" on:click=move |_|d.update(|p|p.items=vm.book.with_untracked(|b|list.iter().map(|name|b.target(name)).collect()))>{pose(list[0])}<span>{title}</span>{icon("Plus")}</button>})}</div>}.into_any()}
    else{items.iter().enumerate().map(|(i,t)|view!{<div class="sort">{item(vm,Page::Editor,i,t,lb,None)}
    <div class="tools" hidden=move||!organize.get()><button aria-label=format!("Subir {}",t.exercise) disabled={i==0} on:click=move |_|d.update(|p|p.items.swap(i,i-1))>{icon("ArrowUp")}</button>
    <button aria-label=format!("Bajar {}",t.exercise) disabled={i+1==n} on:click=move |_|d.update(|p|p.items.swap(i,i+1))>{icon("ArrowDown")}</button>
    <button aria-label=format!("Quitar {}",t.exercise) on:click=move |_|{d.update(|p|{p.items.remove(i);});if n==1{organize.set(false)}}>{icon("X")}</button></div></div>}).collect_view().into_any()}}}
    <button class="secondary" disabled=move||movements.with(Vec::len)==12 on:click=move |_|vm.pick(Page::Editor,None)>{icon("Plus")}"Añadir ejercicio"</button>
    <div class="savebar">{move||d.with(|p|if p.items.is_empty(){Some("Añade al menos un ejercicio.")}else if p.sets_per_session()>200{Some("Reduce el total a 200 series por sesión.")}else{None}).map(|hint|view!{<small>{hint}</small>})}
    <button class="primary" disabled=move||vm.busy.get()||!d.with(Plan::valid) on:click=move |_|vm.run(Action::SavePlan(d.get_untracked()))>{icon("Check")}"Guardar rutina"</button></div>
    }
}
pub(super) fn picker<R: Repository>(vm: Vm<R>) -> impl IntoView + use<R> {
    let from = vm.origin.get_untracked();
    let p = vm.current(from);
    view! {<label>"Buscar ejercicio"<input type="search" placeholder="Ejercicio, músculo o equipo" prop:value=move||vm.search.get() on:input=move|e|vm.search.set(event_target_value(&e))/></label>
    {(from==Page::Session&&vm.slot.get_untracked().is_some()).then(||view!{<p>"Solo cambiará esta sesión. Se conservarán las series registradas."</p>})}
    <div class="stack">{move||{let q=vm.search.get();let names=find(&q).collect::<Vec<_>>();
    if names.is_empty(){return view!{<p>"Sin resultados. Prueba otro nombre."</p>}.into_any()}
    names.into_iter().map(|name|{let used=p.items.iter().any(|t|t.exercise==name);
    view!{<button class="choice" aria-label=name disabled=used on:click=move |_|vm.choose(name)>{pose(name)}<span><b>{name}</b>{kurova_workout_domain::use_cases::movement(name).map(|m|view!{<small>{format!("{} · {}",m.group,m.equipment)}</small>})}</span>{icon(if used{"Check"}else{"Plus"})}</button>}}).collect_view().into_any()}}</div>}
}
