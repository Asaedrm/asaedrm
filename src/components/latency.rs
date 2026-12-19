use leptos::prelude::*;

// Forge Core 0.9, deploy/staging-09/peak.ndjson (19/12/2026).
// P95 de cada minuto en microsegundos, en el orden del evento "ready".
const MEDORA: [u16; 30] = [
    1253, 1170, 1071, 1393, 1612, 1153, 1253, 989, 1054, 1174, 1123, 1094, 1079, 1089, 1113, 1172,
    1095, 1089, 1146, 1104, 1117, 1139, 1139, 1085, 1030, 1070, 1074, 1075, 1195, 1283,
];
const VENTU: [u16; 30] = [
    1303, 1213, 1084, 1419, 1635, 1173, 1271, 993, 1073, 1190, 1158, 1110, 1109, 1119, 1106, 1166,
    1093, 1110, 1188, 1171, 1162, 1174, 1182, 1123, 1091, 1114, 1097, 1121, 1199, 1307,
];

fn position(minute: usize) -> String {
    format!("{}%", (minute - 1) as f32 * 100.0 / 29.0)
}

#[component]
pub fn Latency() -> impl IntoView {
    let (ventu, set_ventu) = signal(false);
    let (minute, set_minute) = signal(5_usize);
    let series = move || if ventu.get() { &VENTU } else { &MEDORA };
    let sample = move || series()[minute.get() - 1];
    let millis = move || format!("{},{:03}", sample() / 1000, sample() % 1000);
    let points = move || {
        series()
            .iter()
            .enumerate()
            .map(|(i, value)| format!("{i},{}", 1700 - value))
            .collect::<Vec<_>>()
            .join(" ")
    };

    view! {
        <figure class="latency" class:latency-ventu=ventu>
            <figcaption>
                <span>"Tiempo de respuesta (p95)"</span>
                <select aria-label="API de la gráfica"
                    on:change=move |ev| set_ventu.set(event_target_value(&ev) == "Ventu")>
                    <option>"Medora"</option>
                    <option>"Ventu"</option>
                </select>
            </figcaption>
            <div class="latency-plot">
                <div aria-hidden="true">
                    {["1,7 ms", "1,5", "1,3", "1,1", "0,9"].into_iter().enumerate().map(|(i, label)| view! {
                        <div class="latency-rule" style:top=format!("{}%", i * 25)>
                            <span>{label}</span>
                        </div>
                    }).collect_view()}
                    <svg viewBox="0 0 29 800" preserveAspectRatio="none" fill="none">
                        <polyline points=points vector-effect="non-scaling-stroke"
                            stroke="currentColor" stroke-width="2.5" stroke-linejoin="round" />
                    </svg>
                    <div class="latency-marker" style:left=move || position(minute.get())
                        style:top=move || format!("{}%", (1700 - sample()) as f32 / 8.0)></div>
                    {[(1, "1"), (10, "10"), (20, "20"), (30, "30 min")].into_iter().map(|(n, label)| view! {
                        <span class="latency-tick" style:left=position(n)>{label}</span>
                    }).collect_view()}
                </div>
                <input type="range" min="1" max="30" prop:value=minute
                    aria-label="Minuto de la prueba"
                    aria-valuetext=move || format!("Minuto {}, p95 de {} milisegundos", minute.get(), millis())
                    on:input=move |ev| {
                        let range = event_target::<web_sys::HtmlInputElement>(&ev);
                        set_minute.set(range.value_as_number() as usize);
                    } />
            </div>
            <p>
                "En el minuto "{minute}", "{move || if ventu.get() { "Ventu" } else { "Medora" }}
                " respondió al 95 % de las solicitudes en "<strong>{millis}" ms"</strong>" o menos."
            </p>
        </figure>
    }
}
