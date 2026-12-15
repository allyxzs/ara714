use std::process::ExitCode;

use ara714::demo::demo_texto;
use ara714::grafico::grafico_svg;
use ara714::nucleo::{analisar_csv, estatisticas, relatorio};
use ara714::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 714 · Monitor de Uptime — a torre de vigia dos seus serviços
Uso:
  ara714 demo                          turno de demonstração 24h (offline, fixo)
  ara714 analisar <checks.csv> [--meta 99.0] [--intervalo-min 5]
  ara714 grafico [arquivo]             SVG de uptime/p95 da demo
  ara714 serve [porta]                 torre em http://127.0.0.1:7140/
  ara714 --version | --help
CSV: timestamp,alvo,ok,latencia_ms,status";

fn opcao(args: &[String], nome: &str, padrao: f64) -> f64 {
    args.windows(2)
        .find(|w| w[0] == nome)
        .and_then(|w| w[1].replace(',', ".").parse().ok())
        .unwrap_or(padrao)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resultado: Result<(), String> = (|| {
        match comando {
            "demo" => print!("{}", demo_texto()),
            "--version" | "version" => println!("ara714 1.0.0"),
            "--help" | "help" => println!("{AJUDA}"),
            "grafico" => {
                let svg = grafico_svg();
                match args.get(1) {
                    Some(caminho) => std::fs::write(caminho, svg).map_err(|e| e.to_string())?,
                    None => print!("{svg}"),
                }
            }
            "analisar" => {
                let caminho = args.get(1).ok_or("uso: ara714 analisar <checks.csv>")?;
                let texto = std::fs::read_to_string(caminho).map_err(|e| e.to_string())?;
                let checks = analisar_csv(&texto)?;
                let stats = estatisticas(&checks, opcao(&args, "--intervalo-min", 5.0));
                print!("{}", relatorio(&stats, opcao(&args, "--meta", 99.0)));
            }
            "serve" => {
                let porta = args.get(1).and_then(|p| p.parse().ok()).unwrap_or(PORTA_PADRAO);
                servir(porta).map_err(|e| e.to_string())?;
            }
            outro => return Err(format!("comando desconhecido: {outro}\n{AJUDA}")),
        }
        Ok(())
    })();
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
