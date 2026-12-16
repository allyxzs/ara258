//! Gráfico SVG determinístico: mensagens do mural por categoria.

use crate::nucleo::{demo, Analise};

fn escapar_xml(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn grafico_svg(analise: Option<&Analise>) -> String {
    let demo_local;
    let a = match analise {
        Some(a) => a,
        None => {
            demo_local = demo();
            &demo_local
        }
    };
    let categorias = [
        ("festa", "Festa", "#e11d2e"),
        ("respeito", "Respeito", "#f5f5f5"),
        ("neutra", "Neutra", "#8a8a8a"),
        ("atencao", "Atenção", "#ffb020"),
    ];
    let maximo = categorias
        .iter()
        .map(|(k, _, _)| a.por_categoria[k])
        .max()
        .unwrap_or(1)
        .max(1);
    let mut s = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"300\" viewBox=\"0 0 720 300\" role=\"img\">\n\
         <rect width=\"720\" height=\"300\" fill=\"#0a0a0a\"/>\n\
         <text x=\"28\" y=\"42\" fill=\"#ffffff\" font-family=\"sans-serif\" font-size=\"22\" font-weight=\"bold\">ARA 258 · Mural da torcida por categoria (demo)</text>\n",
    );
    for (i, (chave, rotulo, cor)) in categorias.iter().enumerate() {
        let y = 72 + i * 52;
        let valor = a.por_categoria[chave];
        let w = 380 * valor / maximo;
        s.push_str(&format!(
            "<text x=\"28\" y=\"{}\" fill=\"#f5f5f5\" font-family=\"sans-serif\" font-size=\"16\">{}</text>\n\
             <rect x=\"180\" y=\"{}\" width=\"{}\" height=\"26\" rx=\"13\" fill=\"{}\"/>\n\
             <text x=\"{}\" y=\"{}\" fill=\"#ffffff\" font-family=\"sans-serif\" font-size=\"16\">{}</text>\n",
            y + 19,
            escapar_xml(rotulo),
            y,
            w,
            cor,
            190 + w,
            y + 19,
            valor
        ));
    }
    s.push_str(&format!(
        "<text x=\"28\" y=\"286\" fill=\"#ffb3ba\" font-family=\"sans-serif\" font-size=\"15\">Índice de respeito: {}%</text>\n</svg>\n",
        a.indice_respeito
    ));
    s
}
