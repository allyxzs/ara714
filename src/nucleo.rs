//! Núcleo do ARA 714: checks -> disponibilidade, latência, incidentes, SLO.
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Check {
    pub timestamp: String,
    pub alvo: String,
    pub ok: bool,
    pub latencia_ms: f64,
    pub status: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Estatisticas {
    pub alvo: String,
    pub total: usize,
    pub ok: usize,
    pub falhas: usize,
    pub uptime_pct: f64,
    pub latencia_media: f64,
    pub latencia_p95: f64,
    pub latencia_max: f64,
    pub incidentes: usize,
    pub maior_incidente: usize,
    pub mttr_min: f64,
}

pub fn analisar_csv(texto: &str) -> Result<Vec<Check>, String> {
    let mut checks = Vec::new();
    for (n, linha) in texto.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with("timestamp,") {
            continue;
        }
        let campos: Vec<&str> = linha.split(',').collect();
        if campos.len() != 5 {
            return Err(format!("linha {}: esperados 5 campos, vieram {}", n + 1, campos.len()));
        }
        let ok = match campos[2].trim() {
            "1" | "true" | "sim" => true,
            "0" | "false" | "nao" | "não" => false,
            outro => return Err(format!("linha {}: ok inválido: {outro}", n + 1)),
        };
        let latencia_ms: f64 = campos[3].trim().replace(',', ".").parse()
            .map_err(|_| format!("linha {}: latência inválida: {}", n + 1, campos[3]))?;
        let status: u32 = campos[4].trim().parse()
            .map_err(|_| format!("linha {}: status inválido: {}", n + 1, campos[4]))?;
        checks.push(Check {
            timestamp: campos[0].trim().to_string(),
            alvo: campos[1].trim().to_string(),
            ok, latencia_ms, status,
        });
    }
    if checks.is_empty() {
        return Err("nenhum check reconhecido".to_string());
    }
    Ok(checks)
}

pub fn percentil(valores: &[f64], p: f64) -> f64 {
    if valores.is_empty() {
        return 0.0;
    }
    let mut ordenados = valores.to_vec();
    ordenados.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let posto = ((p / 100.0) * ordenados.len() as f64).ceil() as usize;
    ordenados[posto.saturating_sub(1).min(ordenados.len() - 1)]
}

pub fn estatisticas(checks: &[Check], intervalo_min: f64) -> Vec<Estatisticas> {
    let mut por_alvo: BTreeMap<&str, Vec<&Check>> = BTreeMap::new();
    for c in checks {
        por_alvo.entry(c.alvo.as_str()).or_default().push(c);
    }
    por_alvo.into_iter().map(|(alvo, lista)| {
        let total = lista.len();
        let ok = lista.iter().filter(|c| c.ok).count();
        let latencias: Vec<f64> = lista.iter().filter(|c| c.ok).map(|c| c.latencia_ms).collect();
        let media = if latencias.is_empty() { 0.0 } else { latencias.iter().sum::<f64>() / latencias.len() as f64 };
        let mut incidentes = 0usize;
        let mut maior = 0usize;
        let mut atual = 0usize;
        let mut duracoes: Vec<usize> = Vec::new();
        for c in &lista {
            if c.ok {
                if atual > 0 { duracoes.push(atual); }
                atual = 0;
            } else {
                if atual == 0 { incidentes += 1; }
                atual += 1;
                maior = maior.max(atual);
            }
        }
        if atual > 0 { duracoes.push(atual); }
        let mttr = if duracoes.is_empty() { 0.0 } else {
            duracoes.iter().sum::<usize>() as f64 / duracoes.len() as f64 * intervalo_min
        };
        Estatisticas {
            alvo: alvo.to_string(), total, ok, falhas: total - ok,
            uptime_pct: ok as f64 / total as f64 * 100.0,
            latencia_media: media,
            latencia_p95: percentil(&latencias, 95.0),
            latencia_max: latencias.iter().cloned().fold(0.0, f64::max),
            incidentes, maior_incidente: maior, mttr_min: mttr,
        }
    }).collect()
}

/// Orçamento de erro: % restante para a meta (negativo = estourado).
pub fn orcamento_erro_pct(e: &Estatisticas, meta_pct: f64) -> f64 {
    let permitidas = e.total as f64 * (100.0 - meta_pct) / 100.0;
    if permitidas <= 0.0 {
        return if e.falhas == 0 { 100.0 } else { -100.0 };
    }
    (permitidas - e.falhas as f64) / permitidas * 100.0
}

pub fn fmt2(v: f64) -> String {
    format!("{v:.2}").replace('.', ",")
}
pub fn fmt1(v: f64) -> String {
    format!("{v:.1}").replace('.', ",")
}

pub fn relatorio(stats: &[Estatisticas], meta_pct: f64) -> String {
    let mut s = String::new();
    for e in stats {
        s.push_str(&format!(
            "{}: {}/{} ok · uptime {}% · latência média {} ms · p95 {} ms · máx {} ms · {} incidente(s), maior {} check(s) · MTTR {} min · orçamento de erro (meta {}%): {}%\n",
            e.alvo, e.ok, e.total, fmt2(e.uptime_pct), fmt1(e.latencia_media),
            fmt1(e.latencia_p95), fmt1(e.latencia_max), e.incidentes,
            e.maior_incidente, fmt1(e.mttr_min), fmt2(meta_pct),
            fmt1(orcamento_erro_pct(e, meta_pct))));
    }
    s
}
