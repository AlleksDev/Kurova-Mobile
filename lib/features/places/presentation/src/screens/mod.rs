use crate::view_models::Search;
use kurova_places_domain::use_cases::Directory;
use leptos::prelude::*;
pub fn picker(source: impl Directory, name: RwSignal<String>) -> AnyView {
    let vm = Search::new(source);
    view!{
 <details class="places"><summary>"Buscar en una zona"</summary>
 <p>"Usa un punto público. Se envían coordenadas redondeadas a dos decimales, sin tu historial."</p>
 <form on:submit=move|e|{e.prevent_default();vm.run()}>
 <div class="fields"><label>"Latitud"<input placeholder="19.43" on:input=move|e|vm.lat.set(event_target_value(&e))/></label>
 <label>"Longitud"<input placeholder="-99.13" on:input=move|e|vm.lon.set(event_target_value(&e))/></label></div>
 <button class="link" disabled=move||vm.busy.get()>"Buscar gimnasios"</button></form>
 <p role="status">{move||vm.status.get()}</p>
 {move||vm.rows.get().into_iter().map(|(value,d)|{let label=value.clone();view!{
 <button class="choice" on:click=move |_|name.set(value.clone())><span>{label}</span>{format!("{d} m")}</button>}}).collect_view()}
 <small>"© OpenStreetMap contributors · openstreetmap.org/copyright"</small></details>
 }.into_any()
}
