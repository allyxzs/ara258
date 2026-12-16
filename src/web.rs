//! Página + API JSON do ARA 258, só em 127.0.0.1 (TcpListener da stdlib).
//! UI: preto com vermelho/branco pontual (sem escudo real), mural da
//! torcida em cartões e o código de respeito em destaque.

use crate::nucleo::{analisar, demo, para_json, AGENTE, PORTA};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

pub const PAGINA: &str = r##"<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 258 · Torcedores Conectados</title>
<style>
:root{--bg:#070707;--vermelho:#e11d2e;--texto:#f7f7f7;--muted:#b8b8b8}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;color:var(--texto);
background:radial-gradient(800px 420px at 15% -10%,#5c0a12 0,transparent 55%),var(--bg);padding:28px}
.faixa{height:10px;border-radius:999px;background:repeating-linear-gradient(90deg,var(--vermelho) 0 90px,#fff 90px 180px,#111 180px 270px);margin-bottom:22px}
header{display:flex;justify-content:space-between;gap:16px;flex-wrap:wrap;align-items:center}
h1{margin:0;font-size:34px}h1 span{color:var(--vermelho)}
.pilulas{display:flex;gap:8px}.pilulas a{color:var(--texto);text-decoration:none;padding:8px 16px;
border:1px solid #3a3a3a;border-radius:999px;background:rgba(255,255,255,.06);backdrop-filter:blur(8px)}
.pilulas a.ativo{background:var(--vermelho);font-weight:700;border-color:var(--vermelho)}
.numeros{display:grid;grid-template-columns:repeat(3,1fr);gap:14px;margin:22px 0}
@media(max-width:760px){.numeros{grid-template-columns:1fr}.grade{grid-template-columns:1fr!important}}
.cartao{background:rgba(255,255,255,.05);border:1px solid #2c2c2c;border-radius:24px;padding:22px;
backdrop-filter:blur(10px);box-shadow:0 18px 40px rgba(0,0,0,.45)}
.numero b{font-size:46px;color:#fff;display:block}.numero b em{color:var(--vermelho);font-style:normal}
.numero small{color:var(--muted)}
.grade{display:grid;grid-template-columns:1.3fr 1fr;gap:20px}
.mural{display:grid;grid-template-columns:1fr 1fr;gap:14px}
@media(max-width:900px){.mural{grid-template-columns:1fr}}
.recado{background:linear-gradient(160deg,rgba(255,255,255,.09),rgba(255,255,255,.02));
border:1px solid #333;border-top:5px solid #fff;border-radius:18px;padding:16px}
.recado.festa{border-top-color:var(--vermelho)}.recado.atencao{border-top-color:#ffb020;opacity:.75}
.recado .meta{color:var(--muted);font-size:13px;margin-top:10px}
.selo{display:inline-block;padding:2px 10px;border-radius:999px;background:#fff;color:#111;
font-size:12px;font-weight:800;text-transform:uppercase}
.recado.festa .selo{background:var(--vermelho);color:#fff}
.codigo{border-color:var(--vermelho)}.codigo li{margin:10px 0;line-height:1.45}
textarea{width:100%;min-height:130px;border-radius:14px;border:1px solid #3a3a3a;
background:#0d0d0d;color:var(--texto);padding:12px}
button{background:var(--vermelho);color:#fff;border:0;border-radius:999px;padding:11px 22px;
font-weight:800;cursor:pointer}pre{white-space:pre-wrap;color:#ffb3ba}
footer{color:var(--muted);margin-top:20px;font-size:13px}
</style></head><body>
<div class="faixa" aria-hidden="true"></div>
<header><div><h1>ARA 258 · <span>Torcedores Conectados</span></h1>
<p id="comunidade">Comunidades de fãs com respeito e festa.</p></div>
<nav class="pilulas"><a class="ativo" href="#mural">Mural</a><a href="#codigo">Código de respeito</a>
<a href="#agenda">Agenda</a><a href="#analisar">Analisar</a></nav></header>
<section class="numeros">
<div class="cartao numero"><b id="n-indice">–</b><small>índice de respeito do mural</small></div>
<div class="cartao numero"><b id="n-msgs">–</b><small>recados no mural</small></div>
<div class="cartao numero"><b id="n-eventos">–</b><small>eventos na agenda da festa</small></div>
</section>
<div class="grade">
<section class="cartao" id="mural"><h2>Mural da torcida</h2><div class="mural" id="recados"></div>
<div id="alertas"></div></section>
<div>
<section class="cartao codigo" id="codigo"><h2>Código de respeito</h2><ol id="regras"></ol></section>
<section class="cartao" id="agenda" style="margin-top:20px"><h2>Agenda da festa</h2><ul id="eventos"></ul>
<h3>Quem anima com respeito</h3><ol id="ranking"></ol></section>
</div></div>
<section class="cartao" id="analisar" style="margin-top:20px"><h2>Analisar meu mural (JSONL)</h2>
<p>Uma linha por recado/evento, como em <code>exemplo/torcida.jsonl</code>. Nada sai desta máquina.</p>
<textarea id="entrada" aria-label="Mural em JSONL"></textarea>
<p><button id="botao">Classificar o mural</button></p><pre id="saida"></pre></section>
<footer>ARA 258 · roda só em 127.0.0.1:2580 · sem escudo real, dados da demo fictícios</footer>
<script>
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
function mostrar(r){
 document.getElementById('comunidade').textContent=r.comunidade;
 document.getElementById('n-indice').innerHTML=r.indice_respeito+'<em>%</em>';
 document.getElementById('n-msgs').textContent=r.mensagens.length;
 document.getElementById('n-eventos').textContent=r.eventos.length;
 document.getElementById('recados').innerHTML=r.mensagens.map(m=>
  '<article class="recado '+m.categoria+'"><span class="selo">'+m.categoria+'</span><p>'+
  esc(m.texto)+'</p><div class="meta">'+esc(m.autor)+' · '+m.curtidas+' curtidas</div></article>').join('');
 document.getElementById('regras').innerHTML=r.codigo_de_respeito.map(c=>'<li>'+esc(c)+'</li>').join('');
 document.getElementById('eventos').innerHTML=r.eventos.map(e=>
  '<li>'+esc(e.data)+' — '+esc(e.titulo)+' ('+esc(e.local)+')</li>').join('');
 document.getElementById('ranking').innerHTML=r.ranking.map(x=>
  '<li>'+esc(x.autor)+': '+x.pontos+' pontos</li>').join('');
 document.getElementById('alertas').innerHTML=r.alertas.length?
  '<h3>Alertas</h3><ul>'+r.alertas.map(a=>'<li>'+esc(a)+'</li>').join('')+'</ul>':'';
}
fetch('/api/demo').then(r=>r.json()).then(mostrar);
document.getElementById('botao').onclick=async()=>{
 const resp=await fetch('/api/analisar',{method:'POST',
  body:document.getElementById('entrada').value});
 const d=await resp.json();
 document.getElementById('saida').textContent=d.erro?('Erro: '+d.erro):
  'Índice de respeito: '+d.indice_respeito+'% · '+d.mensagens.length+' recados';
 if(!d.erro)mostrar(d);};
</script></body></html>
"##;

fn responder(stream: &mut TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = match codigo {
        200 => "200 OK",
        400 => "400 Bad Request",
        _ => "404 Not Found",
    };
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn atender(mut stream: TcpStream) {
    let mut buffer = Vec::new();
    let mut pedaco = [0u8; 4096];
    let mut cabecalho_fim = None;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buffer.extend_from_slice(&pedaco[..n]);
                if cabecalho_fim.is_none() {
                    cabecalho_fim = buffer
                        .windows(4)
                        .position(|j| j == b"\r\n\r\n")
                        .map(|p| p + 4);
                }
                if let Some(fim) = cabecalho_fim {
                    let cabecalho = String::from_utf8_lossy(&buffer[..fim]).to_lowercase();
                    let tamanho: usize = cabecalho
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length:"))
                        .and_then(|v| v.trim().parse().ok())
                        .unwrap_or(0);
                    if buffer.len() >= fim + tamanho {
                        break;
                    }
                }
            }
            Err(_) => return,
        }
    }
    let texto_req = String::from_utf8_lossy(&buffer).to_string();
    let mut partes = texto_req.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.lines().next().unwrap_or("").split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let rota = linha.next().unwrap_or("");
    match (metodo, rota) {
        ("GET", "/") => responder(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream,
            200,
            "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"{AGENTE}\",\"porta\":{PORTA}}}"),
        ),
        ("GET", "/api/demo") => responder(
            &mut stream,
            200,
            "application/json; charset=utf-8",
            &para_json(&demo()),
        ),
        ("POST", "/api/analisar") => match analisar(corpo) {
            Ok(a) => responder(
                &mut stream,
                200,
                "application/json; charset=utf-8",
                &para_json(&a),
            ),
            Err(e) => responder(
                &mut stream,
                400,
                "application/json; charset=utf-8",
                &format!("{{\"erro\":{}}}", crate::json::texto(&e)),
            ),
        },
        _ => responder(
            &mut stream,
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

/// Serve no listener dado (testes usam porta efêmera).
pub fn servir_em(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            std::thread::spawn(move || atender(stream));
        }
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 258 em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    servir_em(listener);
    Ok(())
}
