//! Demo determinística: 24h de checks a cada 5 min (288/alvo), sem relógio.
use crate::nucleo::{estatisticas, relatorio, Check, Estatisticas};

pub fn checks_demo() -> Vec<Check> {
    let mut checks = Vec::new();
    for i in 0..288usize {
        let ts = format!("2026-12-14T{:02}:{:02}:00", i * 5 / 60, i * 5 % 60);
        let falha_api = i == 100 || i == 250;
        checks.push(Check {
            timestamp: ts.clone(), alvo: "api".to_string(), ok: !falha_api,
            latencia_ms: if falha_api { 0.0 } else { (90 + (i * 37) % 140) as f64 },
            status: if falha_api { 503 } else { 200 },
        });
        let falha_site = matches!(i, 60 | 61 | 62 | 180 | 240);
        checks.push(Check {
            timestamp: ts, alvo: "site".to_string(), ok: !falha_site,
            latencia_ms: if falha_site { 0.0 } else { (160 + (i * 53) % 220) as f64 },
            status: if falha_site { 502 } else { 200 },
        });
    }
    checks
}

pub fn stats_demo() -> Vec<Estatisticas> {
    estatisticas(&checks_demo(), 5.0)
}

pub fn demo_texto() -> String {
    format!(
        "ARA 714 · Monitor de Uptime — turno de demonstração (24h, check a cada 5 min)\n{}",
        relatorio(&stats_demo(), 99.0))
}
