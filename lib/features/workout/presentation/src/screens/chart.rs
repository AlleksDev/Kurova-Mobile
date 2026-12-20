use super::*;
use crate::state::progress::{Metric, Trend, trends};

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
fn series(trend: &Trend, lb: bool) -> impl IntoView + use<> {
    let points = trend.points.clone();
    let last = points.len() - 1;
    let selected = RwSignal::new(last);
    let metric = RwSignal::new(trend.initial());
    let options = [
        (Metric::Weight, "Peso"),
        (Metric::Reps, "Reps"),
        (Metric::Volume, "Volumen"),
    ];
    view! {
    <div class="segments" role="group" aria-label="Métrica de progreso">{options.map(|(key,label)|view!{
    <button type="button" aria-pressed=move||(metric.get()==key).to_string() on:click=move |_|metric.set(key)>{label}</button>
    })}</div>
    {move||{
    let m=metric.get();
    let values=points.iter().map(|p|p.value(m,lb)).collect::<Vec<_>>();
    let max=values.iter().copied().fold(0.,f64::max);
    let suffix=if m==Metric::Reps{"reps"}else{unit(lb)};
    let description=match m{Metric::Weight=>"Peso máximo",Metric::Reps=>"Repeticiones totales",Metric::Volume=>"Volumen · peso × reps"};
    let step=if max>=20.{(max/20.).ceil()*5.}else if max>=4.||m==Metric::Reps{(max/4.).ceil().max(1.)}else{(max*250.).ceil()/1000.};
    let bars=points.iter().enumerate().map(|(i,point)|{
    let v=values[i];
    let height=if step==0.{0.}else{v*25./step};
    let label=short_date(point.finished);
    let full=format!("Sesión {} · {} · {} {suffix}",i+1,date(point.finished),number(v));
    view!{
    <button class="bar" type="button" aria-label=full aria-pressed=move||(selected.get()==i).to_string() on:click=move |_|selected.set(i)>
    <span class="track"><span class="column" class:zero=(v==0.) style:height=format!("{height}%")></span></span>
    <span>{label}</span>
    </button>}
    }).collect_view();
    let comparison=points.iter().enumerate().map(|(i,p)|{
    let v=values[i];
    let delta=if i==0{if last==3{"Inicio del período"}else{"Primera sesión"}}else{""};
    let change=if i==0{delta.to_owned()}else{
    let d=v-values[i-1];
    if d.abs()<0.0005{"Sin cambios".into()}else{format!("{}{} {suffix} vs. anterior",if d>0.{"+"}else{"−"},number(d.abs()))}
    };
    (date(p.finished),format!("{} {suffix}",number(v)),change)
    }).collect::<Vec<_>>();
    view!{
    <div class="readout" aria-live="polite">{move||{
    let (day,reading,delta)=comparison[selected.get()].clone();
    view!{<small>{format!("{description} · {day}")}</small><div><strong>{reading}</strong><b>{delta}</b></div>}
    }}</div>
    {if max==0.{view!{<p class="unloaded">"Sin carga externa en estas sesiones. Consulta las repeticiones."</p>}.into_any()}else{view!{
    <div class="plot">
    <div class="axis" aria-hidden="true">{(0..=4).rev().map(|i|view!{<span>{number(step*i as f64)}</span>}).collect_view()}</div>
    <div class="bars" role="group" aria-label="Comparar sesiones">{bars}</div>
    </div>}.into_any()}}
    }
    }}
    }
}

pub(super) fn chart(b: &Book, before: i64, only: Option<&str>) -> impl IntoView + use<> {
    let history = trends(b, before, only);
    let index = RwSignal::new(0usize);
    let lb = b.pounds;
    let choose = only.is_none();
    if history.is_empty() {
        return view! {<p class="empty-chart">"Aquí verás tu evolución al terminar una sesión."</p>}
            .into_any();
    }
    let options = history
        .iter()
        .enumerate()
        .map(|(i, t)| view! {<option value=i>{t.name.clone()}</option>})
        .collect_view();
    view!{<div class="chart">
 {choose.then(||view!{<div class="select movement"><select aria-label="Ejercicio de progreso" on:change=move|e|{if let Ok(i)=event_target_value(&e).parse::<usize>(){index.set(i)}}>{options}</select>{icon("ChevronDown")}</div>})}
 {move||series(&history[index.get()],lb)}
 </div>}.into_any()
}
