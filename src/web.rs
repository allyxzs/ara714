//! Torre de vigia costeira + servidor HTTP só em 127.0.0.1:7140 (stdlib).
use std::io::{Read, Write};
use std::net::TcpListener;

use crate::demo::{demo_texto, stats_demo};
use crate::json::{campo_string, stats_json};
use crate::nucleo::{analisar_csv, estatisticas, fmt1, fmt2};

pub const PORTA_PADRAO: u16 = 7140;

pub fn pagina_html() -> String {
    let stats = stats_demo();
    let sinos: String = stats.iter().map(|e| format!(
        "<div class=\"sino {}\"><b>{}</b><span>{}% no ar</span><span>p95 {} ms · {} incidente(s)</span></div>",
        if e.uptime_pct >= 99.0 { "verde" } else { "vermelho" },
        e.alvo, fmt2(e.uptime_pct), fmt1(e.latencia_p95), e.incidentes)).collect();
    format!(r#"<!doctype html><html lang="pt-BR"><head><meta charset="utf-8">
<title>ARA 714 · Monitor de Uptime</title><style>
*{{box-sizing:border-box}}body{{margin:0;background:linear-gradient(#0b1220,#16263c 55%,#0e2a33);color:#e8e4d8;font-family:Georgia,serif;min-height:100vh}}
.costa{{max-width:1060px;margin:0 auto;padding:26px 22px 48px;position:relative}}
.feixe{{position:absolute;top:70px;left:50%;width:520px;height:90px;background:linear-gradient(90deg,#ffe9a855,transparent);clip-path:polygon(0 42%,100% 0,100% 100%,0 58%);transform-origin:left center;animation:varre 9s ease-in-out infinite alternate;pointer-events:none}}
@keyframes varre{{from{{transform:rotate(-14deg)}}to{{transform:rotate(16deg)}}}}
.torre{{text-align:center}}.torre .lampada{{font-size:44px}}.torre h1{{margin:4px 0;font-size:46px;letter-spacing:.04em}}
.torre small{{letter-spacing:.35em;color:#d9a441;text-transform:uppercase}}
.turnos{{display:flex;justify-content:space-between;border-top:1px solid #d9a441;border-bottom:1px solid #d9a441;padding:8px 4px;margin:20px 0;font-family:ui-monospace,monospace;font-size:14px}}
.sinos{{display:grid;grid-template-columns:1fr 1fr;gap:18px}}
.sino{{background:#101a28cc;border:2px solid #d9a441;border-radius:70px 70px 10px 10px;padding:26px;text-align:center;display:flex;flex-direction:column;gap:6px}}
.sino b{{font-size:30px}}.sino.verde{{border-color:#5fae6e}}.sino.vermelho{{border-color:#c0453a}}
textarea{{width:100%;height:130px;background:#0b1220;color:#e8e4d8;border:1px solid #d9a441;font-family:ui-monospace,monospace;padding:10px}}
button{{background:#d9a441;color:#141c28;border:0;padding:10px 22px;font-family:inherit;font-size:16px;font-weight:bold;cursor:pointer}}
pre{{background:#0b1220;border-left:5px solid #d9a441;padding:16px;white-space:pre-wrap;min-height:90px}}
@media(max-width:700px){{.sinos{{grid-template-columns:1fr}}}}
</style></head><body><main class="costa"><div class="feixe"></div>
<header class="torre"><div class="lampada">🗼</div><small>Turno local · 127.0.0.1:7140</small>
<h1>Monitor de Uptime</h1><div>disponibilidade e latência, sino a sino, 24h</div></header>
<div class="turnos"><span>turno 00–08</span><span>turno 08–16</span><span>turno 16–24</span><span>check a cada 5 min</span></div>
<section class="sinos">{sinos}</section>
<h2>Registrar checks do seu turno</h2>
<p>CSV: <code>timestamp,alvo,ok,latencia_ms,status</code></p>
<textarea id="csv">timestamp,alvo,ok,latencia_ms,status
2026-12-14T00:00:00,api,1,120,200
2026-12-14T00:05:00,api,0,0,503
2026-12-14T00:10:00,api,1,98,200</textarea>
<p><button id="tocar">Tocar o sino (analisar)</button></p><pre id="saida">Aguardando o primeiro toque…</pre>
</main><script>
document.getElementById('tocar').onclick=async()=>{{
 const r=await fetch('/api/analisar',{{method:'POST',headers:{{'content-type':'application/json'}},
 body:JSON.stringify({{csv:document.getElementById('csv').value}})}});
 const d=await r.json();
 document.getElementById('saida').textContent=d.alvos?d.alvos.map(a=>a.alvo+': '+a.uptime_pct+'% · p95 '+a.latencia_p95_ms+' ms · '+a.incidentes+' incidente(s)').join('\n'):('Erro: '+d.erro);
}};
</script></body></html>"#)
}

fn responder(stream: &mut std::net::TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len());
    let _ = stream.write_all(resposta.as_bytes());
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 714 · Monitor de Uptime em http://127.0.0.1:{porta}/");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = vec![0u8; 512 * 1024];
        let n = stream.read(&mut buf).unwrap_or(0);
        let pedido = String::from_utf8_lossy(&buf[..n]).to_string();
        let mut partes = pedido.splitn(2, "\r\n\r\n");
        let cabecalho = partes.next().unwrap_or("");
        let corpo = partes.next().unwrap_or("");
        let linha = cabecalho.lines().next().unwrap_or("");
        let mut it = linha.split_whitespace();
        let metodo = it.next().unwrap_or("");
        let caminho = it.next().unwrap_or("/");
        match (metodo, caminho) {
            ("GET", "/") => responder(&mut stream, "200 OK", "text/html; charset=utf-8", &pagina_html()),
            ("GET", "/api/health") => responder(&mut stream, "200 OK", "application/json; charset=utf-8",
                &format!("{{\"ok\":true,\"agente\":\"ARA 714 Monitor de Uptime\",\"porta\":{PORTA_PADRAO}}}")),
            ("GET", "/api/demo") => responder(&mut stream, "200 OK", "application/json; charset=utf-8",
                &stats_json(&stats_demo(), 99.0)),
            ("POST", "/api/analisar") => {
                let csv = campo_string(corpo, "csv").unwrap_or_default();
                match analisar_csv(&csv) {
                    Ok(checks) => responder(&mut stream, "200 OK", "application/json; charset=utf-8",
                        &stats_json(&estatisticas(&checks, 5.0), 99.0)),
                    Err(e) => responder(&mut stream, "400 Bad Request", "application/json; charset=utf-8",
                        &format!("{{\"ok\":false,\"erro\":\"{}\"}}", crate::json::escapar(&e))),
                }
            }
            _ => responder(&mut stream, "404 Not Found", "application/json; charset=utf-8",
                "{\"ok\":false,\"erro\":\"rota não encontrada\"}"),
        }
        let _ = demo_texto();
    }
    Ok(())
}
