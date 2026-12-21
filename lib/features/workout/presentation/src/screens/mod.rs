mod chart;
mod dashboard;
mod history;
mod profile;
use crate::state::activity::elapsed;
use history::entry;
mod detail;
mod plans;
use dashboard::*;
use plans::*;
mod training;
use training::*;
fn icon(name: &'static str) -> impl IntoView {
    view! {<i aria-hidden="true" style=format!("--icon:url(assets/icons/{name}.svg)")></i>}
}
fn art(name: &str) -> String {
    let slug = match name {
        "Press de banca" => "bench-press",
        "Sentadilla" => "back-squat",
        "Peso muerto" => "deadlift",
        "Remo con mancuerna" => "dumbbell-row",
        "Press militar" => "overhead-press",
        "Curl de bíceps" => "bicep-curl",
        "Dominadas" => "pull-up",
        "Flexiones" => "push-up",
        "Hip thrust" => "hip-thrust",
        "Prensa de piernas" => "leg-press",
        "Zancadas" => "forward-lunge",
        "Elevaciones laterales" => "lateral-raise",
        _ => return "assets/Ejercicio.svg".into(),
    };
    format!("assets/exercises/{slug}.svg")
}
fn pose(name: &str) -> impl IntoView + use<> {
    view! {<img class="pose" alt="" loading="lazy" src=art(name)/>}
}
use crate::{state::Page, view_models::Vm};
use js_sys::Date;
use kurova_workout_domain::{
    entities::{Action, Book, Plan, Session, Target},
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
fn settings<R: Repository>(vm: Vm<R>, b: &Book) -> impl IntoView + use<R> {
    let count = b.sessions.iter().filter(|s| s.finished.is_some()).count();
    view! {{profile::alias_setting(vm,b)}<h2>"Apariencia"</h2><div class="units">{[(None,"Sistema","Monitor"),(Some(false),"Claro","Sun"),(Some(true),"Oscuro","Moon")].map(|(mode,label,image)|view!{<button aria-pressed=(b.dark==mode).to_string() on:click=move |_|vm.run(Action::Theme(mode))>{icon(image)}{label}</button>})}</div><h2>"Unidad de peso"</h2><div class="units">{[false,true].map(|lb|view!{<button aria-pressed=(lb==b.pounds).to_string() on:click=move |_|vm.run(Action::Unit(lb))>{if lb{"Libras · lb"}else{"Kilogramos · kg"}}</button>})}</div><p>"Puedes cambiarla sin alterar las cargas guardadas."</p>
        {preferences(vm,b)}<article><h2>{if b.destination.is_some(){"Respaldo en la nube"}else{"Perfil de invitado"}}</h2><p>"Tus series se guardan en este dispositivo. Al desinstalar la app puedes perderlas."</p>
        {(b.login_available&&b.destination.is_none()).then(||view!{<button class="primary" on:click=move |_|vm.run(Action::SignIn)>"Iniciar sesión"</button>})}{(b.login_available&&b.destination.is_some()).then(||view!{<button class="link" on:click=move |_|vm.run(Action::SignOut)>"Cerrar sesión"</button>})}{b.destination.clone().map(|url|view!{<p>{format!("Destino del respaldo · {url}")}</p><label class="auto"><input type="checkbox" checked=b.auto disabled=move||vm.syncing.get() on:change=move|e|vm.run(Action::Auto(event_target_checked(&e)))/>"Sincronizar automáticamente"</label><button class="primary" disabled=move||vm.syncing.get() on:click=move |_|if window().confirm_with_message("¿Vincular este perfil, enviar sus sesiones terminadas y recuperar el historial de la cuenta?").unwrap_or(false){vm.run(Action::Backup)}>{format!("Sincronizar ({count})")}</button>})}</article>
    <details><summary>"Créditos de las ilustraciones"{icon("ChevronDown")}</summary><p>"Open Exercise Art / Alex Mollard · SVG originales sin modificar. Contraste adaptado al tema."</p><a href="https://github.com/AlexMollard/Open-Exercise-Art" target="_blank" rel="noopener">"Open Exercise Art"</a>" · "<a href="https://creativecommons.org/licenses/by-sa/4.0/" target="_blank" rel="noopener">"CC BY-SA 4.0"</a></details>}
}

fn confirm(text: &str) -> bool {
    window().confirm_with_message(text).unwrap_or(false)
}
fn show<R: Repository>(vm: Vm<R>, b: &Book, page: Page) -> AnyView {
    let origin = vm.origin.get_untracked();
    let active = b.active().is_some();
    let creating = vm.draft.with_untracked(|p| p.id.is_empty());
    let (title, back) = match page {
        Page::Home => ("Inicio", None),
        Page::Plans => ("Rutinas", None),
        Page::Profile => ("Perfil", None),
        Page::Settings => ("Ajustes", Some(Page::Profile)),
        Page::History => ("Historial", None),
        Page::Preview => ("Rutina", Some(vm.plan_parent.get_untracked())),
        Page::Editor => (
            if creating {
                "Nueva rutina"
            } else {
                "Editar rutina"
            },
            Some(if creating { Page::Plans } else { Page::Preview }),
        ),
        Page::Session => ("Sesión", None),
        Page::Picker => (
            if vm.slot.get_untracked().is_some() {
                "Cambiar ejercicio"
            } else {
                "Añadir ejercicio"
            },
            Some(origin),
        ),
        Page::Detail => ("Ejercicio", Some(origin)),
    };
    let top = matches!(
        page,
        Page::Home | Page::Plans | Page::History | Page::Profile | Page::Session
    );
    let go_back = move || {
        if page == Page::Editor {
            let old = vm.book.with_untracked(|book| {
                book.plans
                    .iter()
                    .find(|p| p.id == vm.draft.with_untracked(|v| v.id.clone()))
                    .cloned()
                    .unwrap_or_default()
            });
            if old != vm.draft.get_untracked() && !confirm("¿Descartar los cambios de la rutina?")
            {
                return;
            }
            vm.draft.set(old);
        }
        if page == Page::Detail
            && vm.dirty()
            && !confirm("¿Volver sin guardar los cambios del ejercicio?")
        {
            return;
        }
        if let Some(to) = back {
            vm.go(to)
        }
    };
    // A single history entry lets WebView back use the same draft guard as the header.
    if let Ok(history) = window().history() {
        let guarded = history.state().ok().and_then(|s| s.as_bool()) == Some(true);
        if back.is_some() {
            if !guarded {
                let _ = history.push_state(&true.into(), "");
            }
            let handle = window_event_listener(leptos::ev::popstate, move |_| {
                go_back();
                if vm.page.get_untracked() == page
                    && let Ok(h) = window().history()
                {
                    let _ = h.push_state(&true.into(), "");
                }
            });
            on_cleanup(move || handle.remove());
        } else if guarded {
            let _ = history.back();
        }
    }
    let content = match page {
        Page::Home => home(vm, b).into_any(),
        Page::Plans => library(vm, b).into_any(),
        Page::Preview => preview(vm, b).into_any(),
        Page::Editor => editor(vm, b).into_any(),
        Page::Picker => picker(vm).into_any(),
        Page::Detail => detail::exercise(vm, b).into_any(),
        Page::Session if active => session(vm, b).into_any(),
        Page::History => history::history(vm, b).into_any(),
        Page::Profile => profile::profile(vm, b).into_any(),
        Page::Settings => settings(vm, b).into_any(),
        _ => start(vm, b).into_any(),
    };
    view!{
<header>{back.map(|_|view!{<button aria-label="Volver" on:click=move |_|go_back()>{icon("ArrowLeft")}</button>})}<h1>{title}</h1>
{(page==Page::Home).then(||view!{<small>{date(Date::now() as i64)}</small>})}
{(page==Page::Profile).then(||view!{<button class="link" on:click=move |_|vm.go(Page::Settings)>{icon("Settings")}"Ajustes"</button>})}
{(page==Page::Preview).then(||view!{<button class="link" on:click=move |_|vm.go(Page::Editor)>{icon("Pencil")}"Editar"</button>})}
{(page==Page::Session&&active).then(||view!{<button class="link" on:click=move |_|vm.go(Page::Home)>"Minimizar"{icon("ChevronDown")}</button>})}
</header>
<section class="screen">{content}</section>
{top.then(||view!{<nav>{[(Page::Home,"Inicio","House"),(Page::Plans,"Rutinas","ListChecks"),(Page::Session,"Sesión","Dumbbell"),(Page::History,"Historial","ChartNoAxesCombined"),(Page::Profile,"Perfil","UserRound")].map(|(p,name,glyph)|view!{<button aria-current=if page==p{"page"}else{"false"} class:ongoing=(p==Page::Session&&active) on:click=move |_|vm.go(p)>{icon(glyph)}{name}</button>})}</nav>})}
}.into_any()
}
pub fn mount<R: Repository>(repo: R, picker: fn(RwSignal<String>) -> AnyView) {
    leptos::mount::mount_to_body(move || {
        provide_context(picker);
        let vm = Vm::new(repo);
        vm.run(Action::Load);
        Effect::new(move |_| {
            if !vm.message.get().is_empty()
                && let Ok(timer) = set_timeout_with_handle(
                    move || vm.message.set(""),
                    std::time::Duration::from_secs(3),
                )
            {
                on_cleanup(move || timer.clear());
            }
        });
        if let Ok(handle) =
            set_interval_with_handle(move || vm.sync_idle(), std::time::Duration::from_secs(120))
        {
            on_cleanup(move || handle.clear())
        }
        Effect::new(move |_| {
            let dark = vm.book.with(|b| b.dark);
            if let Some(root) = document().document_element() {
                let _ = root.set_attribute(
                    "data-theme",
                    match dark {
                        Some(true) => "dark",
                        Some(false) => "light",
                        None => "system",
                    },
                );
            }
        });
        view! {<main>

        <div id="feedback" role="status" class:alert=move||!vm.error.get().is_empty()>{move||if vm.error.get().is_empty()||!vm.invalid.get().is_empty(){vm.message.get()}else{vm.error.get()}}
        {move||(!vm.error.get().is_empty()&&vm.invalid.get().is_empty()).then(||view!{<button class="link" on:click=move |_|vm.run(Action::Load)>"Recargar"</button>})}</div>
        {move||(vm.busy.get()||vm.syncing.get()).then(||view!{<div class="progress" role="progressbar" aria-label="Procesando"></div>})}
        {move||if vm.ready.get(){vm.book.with(|b|show(vm,b,vm.page.get()))}else{view!{<div class="skeleton"><i></i><i></i><i></i></div>}.into_any()}}
        </main>}
    });
}
