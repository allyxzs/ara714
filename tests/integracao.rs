use ara714::demo::{checks_demo, stats_demo};
use ara714::grafico::grafico_svg;
use ara714::json::campo_string;
use ara714::nucleo::{analisar_csv, estatisticas, orcamento_erro_pct, percentil};
use ara714::web::pagina_html;

#[test]
fn demo_api_99_31() {
    let stats = stats_demo();
    let api = &stats[0];
    assert_eq!(api.alvo, "api");
    assert_eq!((api.ok, api.total), (286, 288));
    assert!((api.uptime_pct - 99.3056).abs() < 0.01);
    assert_eq!(api.incidentes, 2);
    assert_eq!(api.latencia_p95, 222.0);
}

#[test]
fn demo_site_98_26_e_incidente_longo() {
    let stats = stats_demo();
    let site = &stats[1];
    assert_eq!((site.ok, site.total), (283, 288));
    assert!((site.uptime_pct - 98.2639).abs() < 0.01);
    assert_eq!(site.incidentes, 3);
    assert_eq!(site.maior_incidente, 3);
    assert!((site.mttr_min - 8.333).abs() < 0.01);
    assert_eq!(site.latencia_p95, 369.0);
}

#[test]
fn orcamento_de_erro_meta_99() {
    let stats = stats_demo();
    assert!((orcamento_erro_pct(&stats[0], 99.0) - 30.56).abs() < 0.1);
    assert!(orcamento_erro_pct(&stats[1], 99.0) < 0.0);
}

#[test]
fn csv_parse_e_erros() {
    let checks = analisar_csv("timestamp,alvo,ok,latencia_ms,status\n2026-12-14T00:00:00,api,1,120,200\n").unwrap();
    assert_eq!(checks.len(), 1);
    assert!(analisar_csv("api,1,120").is_err());
    assert!(analisar_csv("").is_err());
}

#[test]
fn percentil_nearest_rank() {
    let v: Vec<f64> = (1..=100).map(|i| i as f64).collect();
    assert_eq!(percentil(&v, 95.0), 95.0);
    assert_eq!(percentil(&[], 95.0), 0.0);
}

#[test]
fn estatisticas_agrupam_por_alvo() {
    let csv = "t,a,1,10,200\nt,a,0,0,503\nt,a,1,30,200\nt,b,1,50,200\n";
    let stats = estatisticas(&analisar_csv(csv).unwrap(), 5.0);
    assert_eq!(stats.len(), 2);
    assert_eq!(stats[0].incidentes, 1);
    assert!((stats[0].uptime_pct - 66.667).abs() < 0.01);
}

#[test]
fn exemplo_confere_com_demo() {
    let texto = std::fs::read_to_string("exemplo/checks.csv").unwrap();
    let stats = estatisticas(&analisar_csv(&texto).unwrap(), 5.0);
    assert_eq!(stats, stats_demo());
    assert_eq!(checks_demo().len(), 576);
}

#[test]
fn grafico_e_pagina_deterministicos() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("99,31%"));
    assert!(pagina_html().contains("Monitor de Uptime"));
}

#[test]
fn json_campo_string_com_escapes() {
    assert_eq!(campo_string(r#"{"csv":"a\nb"}"#, "csv").unwrap(), "a\nb");
}
