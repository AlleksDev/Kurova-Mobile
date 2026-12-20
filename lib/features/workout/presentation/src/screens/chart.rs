use super::*;
use crate::state::progress::{Point, relative, trends};

fn number(value: f64) -> String {
    let s = format!("{value:.3}");
    s.trim_end_matches('0')
        .trim_end_matches('.')
        .replace('.', ",")
}
fn short_date(ms: i64) -> String {
    date(ms)
        .split_whitespace()
        .take(2)
        .collect::<Vec<_>>()
        .join(" ")
}
// The SVG has three paths regardless of how many sessions are visible.
// Only the indicator and the text react while the user scrubs.
fn plot(points: &[Point], lb: bool) -> impl IntoView + use<> {
    let last = points.len() - 1;
    let selected = RwSignal::new(last);
    let values = relative(points);
    let traces = (0..3)
        .map(|metric| {
            let path = values
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    let x = i as f64 * 1000. / last.max(1) as f64;
                    format!("{x:.2},{:.2}", 100. - p[metric])
                })
                .collect::<Vec<_>>()
                .join(" ");
            view! {<polyline points=path vector-effect="non-scaling-stroke"/>}
        })
        .collect_view();
    let start = short_date(points[0].finished);
    let end = short_date(points[last].finished);
    let positions = StoredValue::new(values);
    let data = StoredValue::new(points.to_vec());
    let current = move || data.with_value(|p| p[selected.get()]);
    let labels = move || {
        let point = current();
        let (weight, volume) = point.load(lb);
        [
            format!("{} {}", number(weight), unit(lb)),
            point.reps.to_string(),
            point.sets.to_string(),
            format!("{} {}", number(volume), unit(lb)),
        ]
    };
    let date_label = move || date(current().finished);
    let accessible = move || {
        let [weight, reps, sets, volume] = labels();
        format!(
            "Sesión {} de {} · {} · Peso máximo {weight}, {reps} repeticiones, {sets} series, volumen {volume}",
            selected.get() + 1,
            last + 1,
            date_label()
        )
    };
    let readout = move || {
        let texts = labels();
        let prior = data.with_value(|p| selected.get().checked_sub(1).map(|i| p[i]));
        let p = current();
        let diffs = prior.map(|old| {
            [
                p.load(lb).0 - old.load(lb).0,
                f64::from(p.reps) - f64::from(old.reps),
                f64::from(p.sets) - f64::from(old.sets),
            ]
        });
        ["Peso máx.", "Reps", "Series"]
            .into_iter()
            .enumerate()
            .map(|(i, name)| {
                let delta = diffs.map(|ds| {
                    let value = ds[i];
                    let change = if value.abs() < 0.0005 {
                        "=".into()
                    } else if value > 0. {
                        format!("+{}", number(value))
                    } else {
                        number(value)
                    };
                    view! {<small title="Cambio frente a la sesión anterior">{change}</small>}
                });
                view! {<div><span>{name}</span><strong>{texts[i].clone()}</strong>{delta}</div>}
            })
            .collect_view()
    };
    view! {
        <div class="readout">{readout}</div>
        {if last==0 {
            view!{<p class="first-point">"Primera sesión. Entrena de nuevo para ver tu evolución."</p>}.into_any()
        }else{
            view!{
                <div class="plot">
                  <div class="axis" aria-hidden="true"><span>"100%"</span><span>"50%"</span><span>"0%"</span></div>
                  <div class="traces">
                    <svg aria-hidden="true" viewBox="0 0 1000 100" preserveAspectRatio="none">{traces}</svg>
                    <div class="cursor" aria-hidden="true" style:left=move||format!("{}%",selected.get() as f64 * 100./last as f64)>
                     {[0,1,2].map(|i|view!{<span style:bottom=move||positions.with_value(|ps|format!("{}%",ps[selected.get()][i]))></span>})}
                    </div>
                    <input type="range" min="0" max=last step="1" prop:value=move||selected.get().to_string() aria-label="Explorar sesiones" aria-valuetext=accessible on:input=move|e|{if let Ok(i)=event_target_value(&e).parse::<usize>(){selected.set(i.min(last))}}/>
                  </div>
                </div>
                <div class="scale"><span>{start}</span><span>"% del máximo"</span><span>{end}</span></div>
            }.into_any()
        }}
        <div class="inspect">
            {(last>0).then(||view!{<button type="button" aria-label="Sesión anterior" disabled=move||selected.get()==0 on:click=move |_|selected.update(|i|*i=i.saturating_sub(1))>{icon("ChevronRight")}</button>})}
            <div aria-live="polite" aria-atomic="true"><b>{date_label}</b><small>{move||format!("Volumen · {}",labels()[3])}</small></div>
            {(last>0).then(||view!{<button type="button" aria-label="Sesión siguiente" disabled=move||selected.get()==last on:click=move |_|selected.update(|i|*i=(*i+1).min(last))>{icon("ChevronRight")}</button>})}
        </div>
    }
}

pub(super) fn chart(b: &Book, before: i64, only: Option<&str>) -> impl IntoView + use<> {
    let history = trends(b, before, only);
    if history.is_empty() {
        return view! {<p class="empty-chart">"Aquí verás tu evolución al terminar una sesión."</p>}.into_any();
    }
    let lb = b.pounds;
    let index = RwSignal::new(0usize);
    let limit = RwSignal::new(12usize);
    let options = history
        .iter()
        .enumerate()
        .map(|(i, t)| view! {<option value=i>{t.name.clone()}</option>})
        .collect_view();
    let history = StoredValue::new(history);
    let count = move || history.with_value(|h| h[index.get()].points.len());
    view! {
        <div class="chart">
        <div class="chart-head">
        {only.is_none().then(||view!{<div class="select movement">
           <select aria-label="Ejercicio de progreso" on:change=move|e|{if let Ok(i)=event_target_value(&e).parse::<usize>(){index.set(i)}}>{options}</select>{icon("ChevronDown")}
        </div>})}
        {move||if count()>12{view!{<div class="select range">
          <select aria-label="Sesiones visibles" prop:value=move||limit.get().to_string() on:change=move|e|{if let Ok(n)=event_target_value(&e).parse::<usize>(){limit.set(n)}}>
           <option value="12">"Últimas 12"</option><option value="30">"Últimas 30"</option><option value="0">"Todas"</option>
          </select>{icon("ChevronDown")}
        </div>}.into_any()}else{view!{<small>{if count()==1{"1 sesión".into()}else{format!("{} sesiones",count())}}</small>}.into_any()}}
        </div>
        {move||history.with_value(|h|{
            let points=&h[index.get()].points;
            let from=if limit.get()==0{0}else{points.len().saturating_sub(limit.get())};
            plot(&points[from..],lb)
        })}
        </div>
    }.into_any()
}
