//! CLI do ARA 258 — Torcedores Conectados.
use ara258::grafico::grafico_svg;
use ara258::nucleo::{analisar, demo, formatar, PORTA, VERSAO};
use ara258::web::servir;
use std::process::ExitCode;

const AJUDA: &str = "ARA 258 · Torcedores Conectados\nUso:\n  ara258 demo                          demo fictícia offline\n  ara258 analisar exemplo/torcida.jsonl  classifica o mural do seu JSONL\n  ara258 grafico [caminho.svg]         gráfico da demo (determinístico)\n  ara258 serve [--port N]              página em http://127.0.0.1:2580\n  ara258 --version\n";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    match cmd {
        "" | "-h" | "--help" | "ajuda" => { print!("{AJUDA}"); ExitCode::SUCCESS }
        "--version" => { println!("ara258 {VERSAO}"); ExitCode::SUCCESS }
        "demo" => { print!("{}", formatar(&demo())); ExitCode::SUCCESS }
        "analisar" => {
            let Some(caminho) = args.get(1) else {
                eprintln!("uso: ara258 analisar <arquivo.jsonl>");
                return ExitCode::from(2);
            };
            match std::fs::read_to_string(caminho).map_err(|e| e.to_string())
                .and_then(|conteudo| analisar(&conteudo)) {
                Ok(a) => { print!("{}", formatar(&a)); ExitCode::SUCCESS }
                Err(e) => { eprintln!("erro: {e}"); ExitCode::FAILURE }
            }
        }
        "grafico" => {
            let destino = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(destino, grafico_svg(None)) {
                Ok(()) => { println!("gráfico escrito em {destino}"); ExitCode::SUCCESS }
                Err(e) => { eprintln!("erro: {e}"); ExitCode::FAILURE }
            }
        }
        "serve" => {
            let porta = args.iter().position(|a| a == "--port")
                .and_then(|i| args.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(PORTA);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => { eprintln!("erro: {e}"); ExitCode::FAILURE }
            }
        }
        outro => { eprintln!("comando desconhecido: {outro}\n{AJUDA}"); ExitCode::from(2) }
    }
}
