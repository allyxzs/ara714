use crate::demo::stats_demo;
use crate::nucleo::fmt2;

pub fn grafico_svg() -> String {
    let stats = stats_demo();
    let max_p95 = stats.iter().map(|e| e.latencia_p95).fold(0.0, f64::max);
    let mut barras = String::new();
    for (i, e) in stats.iter().enumerate() {
        let y = 96 + i * 86;
        let w_up = (e.uptime_pct / 100.0 * 430.0).round() as i64;
        let w_p95 = (e.latencia_p95 / max_p95 * 430.0).round() as i64;
        barras.push_str(&format!(
            "<text x=\"36\" y=\"{}\" font-family=\"monospace\" font-size=\"18\" fill=\"#e8e4d8\">{} · uptime {}%</text>\
             <rect x=\"270\" y=\"{}\" width=\"{w_up}\" height=\"22\" fill=\"#d9a441\"/>\
             <text x=\"36\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#a8b2c0\">p95 {} ms</text>\
             <rect x=\"270\" y=\"{}\" width=\"{w_p95}\" height=\"16\" fill=\"#4d7ea8\"/>\n",
            y + 18, e.alvo, fmt2(e.uptime_pct), y, y + 46, crate::nucleo::fmt1(e.latencia_p95), y + 32));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"300\" viewBox=\"0 0 820 300\">\n\
<rect width=\"820\" height=\"300\" fill=\"#141c28\"/>\n\
<text x=\"36\" y=\"46\" font-family=\"monospace\" font-size=\"29\" font-weight=\"bold\" fill=\"#e8e4d8\">ARA 714 — vigia de 24h</text>\n\
<text x=\"36\" y=\"72\" font-family=\"monospace\" font-size=\"16\" fill=\"#a8b2c0\">288 checks/alvo · api 99,31% · site 98,26% · meta 99,00%</text>\n\
{barras}</svg>\n")
}
