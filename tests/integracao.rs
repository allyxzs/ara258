use ara258::grafico::grafico_svg;
use ara258::nucleo::{analisar, classificar, demo, mascarar, para_json};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

#[test]
fn classificacao_do_mural() {
    assert_eq!(classificar("Vamos para a festa!"), "festa");
    assert_eq!(classificar("Respeito e paz para as famílias"), "respeito");
    assert_eq!(classificar("texto com xingamento"), "atencao");
    assert_eq!(classificar("que horas abre?"), "neutra");
    // atenção vence mesmo com palavra de festa junto
    assert_eq!(classificar("festa com briga não"), "atencao");
}

#[test]
fn demo_indice_ranking_e_agenda() {
    let a = demo();
    assert_eq!(a.mensagens.len(), 6);
    assert_eq!(a.indice_respeito, 83); // 5 de 6 fora de atenção
    assert_eq!(a.por_categoria["atencao"], 1);
    assert_eq!(a.ranking[0].0, "Marta (fictícia)");
    assert_eq!(a.eventos[0].data, "2026-12-17"); // agenda ordenada
    assert!(a.alertas.iter().any(|x| x.contains("moderação")));
}

#[test]
fn mascaramento_de_segredo() {
    assert!(!mascarar("token=abc123segredo").contains("abc123segredo"));
    assert!(mascarar("Bearer abcdefghij").contains("••••"));
    assert!(!mascarar("chave abcdefghijklmnopqrstuvwx").contains("abcdefghijklmnopqrstuvwx"));
}

#[test]
fn entrada_invalida_e_mural_vazio() {
    assert!(analisar("{\"tipo\":\"outro\"}").is_err());
    assert!(analisar("não é json").is_err());
    let vazia = analisar("").unwrap();
    assert_eq!(vazia.indice_respeito, 100);
    assert!(vazia.alertas.iter().any(|x| x.contains("mural vazio")));
}

#[test]
fn grafico_e_json_deterministicos() {
    assert_eq!(grafico_svg(None), grafico_svg(None));
    assert!(grafico_svg(None).contains("83%"));
    let j = para_json(&demo());
    assert!(j.contains("\"indice_respeito\":83"));
    assert!(j.contains("codigo_de_respeito"));
}

fn requisicao(porta: u16, pedido: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(pedido.as_bytes()).unwrap();
    let mut resp = String::new();
    s.read_to_string(&mut resp).unwrap();
    resp
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || ara258::web::servir_em(listener));
    let health = requisicao(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara258\"") && health.contains("\"porta\":2580"));
    let demo_resp = requisicao(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo_resp.contains("indice_respeito"));
    let pagina = requisicao(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("Torcedores Conectados") && pagina.contains("Mural da torcida"));
    let corpo = "{\"tipo\":\"mensagem\",\"autor\":\"A\",\"texto\":\"festa e respeito\",\"curtidas\":1}\n";
    let post = requisicao(porta, &format!(
        "POST /api/analisar HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{}",
        corpo.len(), corpo));
    assert!(post.contains("\"indice_respeito\":100"));
}
