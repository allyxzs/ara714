//! JSON mínimo (escapar strings) — sem crates.
use crate::nucleo::{orcamento_erro_pct, Estatisticas};

pub fn escapar(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn stats_json(stats: &[Estatisticas], meta_pct: f64) -> String {
    let itens: Vec<String> = stats.iter().map(|e| format!(
        "{{\"alvo\":\"{}\",\"total\":{},\"ok\":{},\"falhas\":{},\"uptime_pct\":{:.2},\"latencia_media_ms\":{:.1},\"latencia_p95_ms\":{:.1},\"latencia_max_ms\":{:.1},\"incidentes\":{},\"maior_incidente\":{},\"mttr_min\":{:.1},\"orcamento_erro_pct\":{:.1}}}",
        escapar(&e.alvo), e.total, e.ok, e.falhas, e.uptime_pct, e.latencia_media,
        e.latencia_p95, e.latencia_max, e.incidentes, e.maior_incidente, e.mttr_min,
        orcamento_erro_pct(e, meta_pct))).collect();
    format!("{{\"meta_pct\":{meta_pct},\"alvos\":[{}]}}", itens.join(","))
}

/// Extrai um campo string de um JSON simples {"csv":"..."} (com escapes).
pub fn campo_string(json: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{campo}\"");
    let inicio = json.find(&chave)? + chave.len();
    let resto = &json[inicio..];
    let abre = resto.find('"')? + 1;
    let mut out = String::new();
    let mut chars = resto[abre..].chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                outro => out.push(outro),
            },
            c => out.push(c),
        }
    }
    None
}
