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
    {p.items.first().map(|t|pose(&t.exercise))}<span><b>{p.title()}</b><small>{format!("{} · {n} {}",schedule(p),if n==1{"ejercicio"}else{"ejercicios"})}</small></span>{icon("ChevronRight")}</button>}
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
    view! {
    <h2 class="heading">{p.title()}</h2><p>{schedule(&p)}</p>
    <div class="line"><h2>{format!("Ejercicios · {}",p.items.len())}</h2><small>{format!("{} series",p.items.iter().map(|t|t.series).sum::<u16>())}</small></div>
    <div class="stack">{p.items.iter().enumerate().map(|(i,t)|item(vm,Page::Preview,i,t,b.pounds,None)).collect_view()}</div>
    <button class="link danger" on:click=move |_|if confirm("¿Eliminar la rutina? Las sesiones y el historial se conservarán."){vm.run(Action::DeletePlan(del.clone()))}>{icon("Trash2")}"Eliminar rutina"</button>
    <div class="savebar"><button class="primary" on:click=move |_|if active{vm.go(Page::Session)}else{vm.run(Action::Begin(key.clone()))}>{icon("Play")}{if active{"Volver a sesión activa"}else{"Iniciar rutina"}}</button></div>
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
    view! {
    <label>"Nombre (opcional)"<input maxlength="60" placeholder="Ej. Pierna y glúteos" prop:value=move||d.with(|p|p.name.clone()) on:input=move|e|d.update(|p|p.name=event_target_value(&e))/></label>
    <h2>"Días de entrenamiento"</h2>
    <div class="days">{DAYS.into_iter().enumerate().map(|(i,name)|view!{<button aria-pressed=move||d.with(|p|p.days&(1<<i)!=0).to_string() on:click=move |_|d.update(|p|p.days^=1<<i)>{name}</button>}).collect_view()}</div>
    <p>"Deja los días sin marcar para entrenar cuando quieras."</p>
    <div class="line"><h2>"Ejercicios"</h2><small>{move||d.with(|p|p.items.len())}" / 12"</small></div>
    {move||{let items=d.with(|p|p.items.clone());let n=items.len();
    if n==0{view!{<div class="templates"><p>"Empieza con una plantilla o elige tus ejercicios."</p>
    {[("Cuerpo completo",["Sentadilla","Press de banca","Remo con mancuerna"]),("Sin equipo",["Flexiones","Zancadas","Sentadilla"])].map(|(title,list)|view!{<button class="choice" on:click=move |_|d.update(|p|p.items=vm.book.with_untracked(|b|list.iter().map(|name|b.target(name)).collect()))>{pose(list[0])}<span>{title}</span>{icon("Plus")}</button>})}</div>}.into_any()}
    else{items.iter().enumerate().map(|(i,t)|view!{<div class="sort">{item(vm,Page::Editor,i,t,lb,None)}
    <div class="tools"><button aria-label="Subir" disabled={i==0} on:click=move |_|d.update(|p|p.items.swap(i,i-1))>{icon("ArrowUp")}</button>
    <button aria-label="Bajar" disabled={i+1==n} on:click=move |_|d.update(|p|p.items.swap(i,i+1))>{icon("ArrowDown")}</button>
    <button aria-label="Quitar" on:click=move |_|d.update(|p|{p.items.remove(i);})>{icon("X")}</button></div></div>}).collect_view().into_any()}}}
    <button class="secondary" disabled=move||d.with(|p|p.items.len()==12) on:click=move |_|vm.pick(Page::Editor,None)>{icon("Plus")}"Añadir ejercicio"</button>
    <div class="savebar"><button class="primary" disabled=move||vm.busy.get()||!d.with(Plan::valid) on:click=move |_|vm.run(Action::SavePlan(d.get_untracked()))>{icon("Check")}"Guardar rutina"</button></div>
    }
}
pub(super) fn picker<R: Repository>(vm: Vm<R>) -> impl IntoView + use<R> {
    let from = vm.origin.get_untracked();
    let p = vm.current(from);
    view! {<label>"Buscar ejercicio"<input type="search" placeholder="Nombre, músculo o alias" prop:value=move||vm.search.get() on:input=move|e|vm.search.set(event_target_value(&e))/></label>
    {(from==Page::Session&&vm.slot.get_untracked().is_some()).then(||view!{<p>"Solo cambiará esta sesión. Se conservarán las series registradas."</p>})}
    <div class="stack">{move||{let q=vm.search.get();let names=find(&q).collect::<Vec<_>>();
    if names.is_empty(){return view!{<p>"Sin resultados. Prueba otro nombre."</p>}.into_any()}
    names.into_iter().map(|name|{let used=p.items.iter().any(|t|t.exercise==name);
    view!{<button class="choice" disabled=used on:click=move |_|vm.choose(name)>{pose(name)}<span>{name}</span>{icon(if used{"Check"}else{"Plus"})}</button>}}).collect_view().into_any()}}</div>}
}
