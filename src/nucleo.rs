//! Núcleo do ARA 258 — Torcedores Conectados.
//! Comunidades de fãs com respeito e festa: mural classificado localmente
//! (festa / respeito / neutra / atenção), índice de respeito, ranking de
//! quem anima sem ofender e agenda da festa. Sem rede, sem crates.

use crate::json::{parse_objeto, texto, Valor};
use std::collections::BTreeMap;

pub const VERSAO: &str = "1.0.0";
pub const AGENTE: &str = "ara258";
pub const PORTA: u16 = 2580;

pub const CODIGO_DE_RESPEITO: [&str; 5] = [
    "Torcer pelo nosso time, nunca contra a pessoa do outro lado",
    "Famílias e crianças são bem-vindas: linguagem limpa no mural",
    "Rivalidade fica no placar; fora dele, respeito",
    "Nada de dados pessoais de ninguém no mural",
    "Festa boa é festa em que todo mundo volta para casa em paz",
];

const TERMOS_ATENCAO: [&str; 10] = [
    "idiota", "burro", "ódio", "odio", "briga", "violência", "violencia",
    "ameaça", "ameaca", "xingamento",
];
const TERMOS_FESTA: [&str; 10] = [
    "festa", "comemora", "vamos", "apoio", "canta", "bandeira", "alegria",
    "juntos", "vitória", "vitoria",
];
const TERMOS_RESPEITO: [&str; 8] = [
    "respeito", "família", "familia", "crianças", "criancas", "paz",
    "bem-vindos", "acolhe",
];

/// Mascara segredos (token=..., Bearer ..., sequências longas) na saída.
pub fn mascarar(entrada: &str) -> String {
    let mut saida: Vec<String> = Vec::new();
    let mut anterior_bearer = false;
    for palavra in entrada.split_whitespace() {
        let minuscula = palavra.to_lowercase();
        if anterior_bearer {
            saida.push("••••".to_string());
            anterior_bearer = false;
            continue;
        }
        if minuscula == "bearer" {
            anterior_bearer = true;
            saida.push(palavra.to_string());
            continue;
        }
        if let Some(pos) = palavra.find('=') {
            let chave = palavra[..pos].to_lowercase();
            if ["token", "senha", "password", "secret", "api_key", "api-key"]
                .iter()
                .any(|k| chave.ends_with(k))
            {
                saida.push(format!("{}=••••", &palavra[..pos]));
                continue;
            }
        }
        let alfanum = palavra.chars().filter(|c| c.is_ascii_alphanumeric()).count();
        if palavra.len() >= 24 && alfanum == palavra.len() {
            saida.push("••••".to_string());
            continue;
        }
        saida.push(palavra.to_string());
    }
    saida.join(" ")
}

pub fn classificar(texto_msg: &str) -> &'static str {
    let t = texto_msg.to_lowercase();
    if TERMOS_ATENCAO.iter().any(|termo| t.contains(termo)) {
        "atencao"
    } else if TERMOS_RESPEITO.iter().any(|termo| t.contains(termo)) {
        "respeito"
    } else if TERMOS_FESTA.iter().any(|termo| t.contains(termo)) {
        "festa"
    } else {
        "neutra"
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mensagem {
    pub autor: String,
    pub texto: String,
    pub curtidas: i64,
    pub categoria: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Evento {
    pub titulo: String,
    pub data: String,
    pub local: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Analise {
    pub comunidade: String,
    pub mensagens: Vec<Mensagem>,
    pub eventos: Vec<Evento>,
    pub indice_respeito: i64,
    pub por_categoria: BTreeMap<&'static str, usize>,
    pub ranking: Vec<(String, i64)>,
    pub alertas: Vec<String>,
}

fn campo<'a>(mapa: &'a BTreeMap<String, Valor>, chave: &str) -> &'a str {
    mapa.get(chave).map(|v| v.texto()).unwrap_or("")
}

/// Entrada JSONL: linhas {"tipo":"comunidade"|"mensagem"|"evento", ...}.
pub fn analisar(entrada: &str) -> Result<Analise, String> {
    let mut comunidade = "Torcida sem nome".to_string();
    let mut mensagens = Vec::new();
    let mut eventos = Vec::new();
    for (n, linha) in entrada.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() {
            continue;
        }
        let mapa = parse_objeto(linha).map_err(|e| format!("linha {}: {e}", n + 1))?;
        match campo(&mapa, "tipo") {
            "comunidade" => comunidade = mascarar(campo(&mapa, "nome")),
            "mensagem" => {
                let texto_msg = mascarar(campo(&mapa, "texto"));
                mensagens.push(Mensagem {
                    autor: mascarar(campo(&mapa, "autor")),
                    categoria: classificar(&texto_msg),
                    texto: texto_msg,
                    curtidas: mapa.get("curtidas").map(|v| v.numero() as i64).unwrap_or(0),
                });
            }
            "evento" => eventos.push(Evento {
                titulo: mascarar(campo(&mapa, "titulo")),
                data: campo(&mapa, "data").to_string(),
                local: mascarar(campo(&mapa, "local")),
            }),
            outro => return Err(format!("linha {}: tipo desconhecido {outro:?}", n + 1)),
        }
    }
    eventos.sort_by(|a, b| a.data.cmp(&b.data).then(a.titulo.cmp(&b.titulo)));
    let mut por_categoria: BTreeMap<&'static str, usize> = BTreeMap::new();
    for cat in ["festa", "respeito", "neutra", "atencao"] {
        por_categoria.insert(cat, 0);
    }
    let mut pontos: BTreeMap<String, i64> = BTreeMap::new();
    for m in &mensagens {
        *por_categoria.get_mut(m.categoria).unwrap() += 1;
        let bonus = match m.categoria {
            "festa" | "respeito" => 5,
            "atencao" => -10,
            _ => 0,
        };
        *pontos.entry(m.autor.clone()).or_insert(0) += m.curtidas + bonus;
    }
    let mut ranking: Vec<(String, i64)> = pontos.into_iter().collect();
    ranking.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let total = mensagens.len() as i64;
    let atencao = por_categoria["atencao"] as i64;
    let indice_respeito = if total == 0 {
        100
    } else {
        (100.0 * (total - atencao) as f64 / total as f64).round() as i64
    };
    let mut alertas = Vec::new();
    if atencao > 0 {
        alertas.push(format!(
            "{atencao} mensagem(ns) pedem atenção da moderação (fora do código de respeito)"
        ));
    }
    if eventos.is_empty() {
        alertas.push("nenhum evento de festa na agenda".to_string());
    }
    if mensagens.is_empty() {
        alertas.push("mural vazio: convide a torcida a postar".to_string());
    }
    Ok(Analise {
        comunidade,
        mensagens,
        eventos,
        indice_respeito,
        por_categoria,
        ranking,
        alertas,
    })
}

pub fn demo_entrada() -> &'static str {
    // Dados fictícios fixos (referência 2026-12-16). Nenhum escudo/time real.
    concat!(
        "{\"tipo\":\"comunidade\",\"nome\":\"Torcida do Bairro Unido (fictícia)\"}\n",
        "{\"tipo\":\"mensagem\",\"autor\":\"Marta (fictícia)\",\"texto\":\"Vamos cantar juntos no sábado, bandeira nova na festa!\",\"curtidas\":42}\n",
        "{\"tipo\":\"mensagem\",\"autor\":\"Paulo (fictício)\",\"texto\":\"Famílias e crianças bem-vindos no setor da torcida, com respeito sempre.\",\"curtidas\":35}\n",
        "{\"tipo\":\"mensagem\",\"autor\":\"Lia (fictícia)\",\"texto\":\"Alegria e apoio do primeiro ao último minuto.\",\"curtidas\":28}\n",
        "{\"tipo\":\"mensagem\",\"autor\":\"Rui (fictício)\",\"texto\":\"Que horas abre o portão?\",\"curtidas\":3}\n",
        "{\"tipo\":\"mensagem\",\"autor\":\"Anônimo (fictício)\",\"texto\":\"Texto com xingamento removido pela moderação.\",\"curtidas\":0}\n",
        "{\"tipo\":\"mensagem\",\"autor\":\"Marta (fictícia)\",\"texto\":\"Paz no estádio e festa na rua depois do jogo.\",\"curtidas\":31}\n",
        "{\"tipo\":\"evento\",\"titulo\":\"Esquenta com bateria mirim\",\"data\":\"2026-12-19\",\"local\":\"Praça do bairro (fictícia)\"}\n",
        "{\"tipo\":\"evento\",\"titulo\":\"Mutirão de bandeiras\",\"data\":\"2026-12-17\",\"local\":\"Galpão da torcida (fictício)\"}\n",
        "{\"tipo\":\"evento\",\"titulo\":\"Jogo + festa da família\",\"data\":\"2026-12-20\",\"local\":\"Estádio municipal (fictício)\"}\n",
    )
}

pub fn demo() -> Analise {
    analisar(demo_entrada()).expect("demo válida")
}

pub fn para_json(a: &Analise) -> String {
    let mensagens: Vec<String> = a
        .mensagens
        .iter()
        .map(|m| {
            format!(
                "{{\"autor\":{},\"texto\":{},\"curtidas\":{},\"categoria\":{}}}",
                texto(&m.autor),
                texto(&m.texto),
                m.curtidas,
                texto(m.categoria)
            )
        })
        .collect();
    let eventos: Vec<String> = a
        .eventos
        .iter()
        .map(|e| {
            format!(
                "{{\"titulo\":{},\"data\":{},\"local\":{}}}",
                texto(&e.titulo),
                texto(&e.data),
                texto(&e.local)
            )
        })
        .collect();
    let categorias: Vec<String> = a
        .por_categoria
        .iter()
        .map(|(k, v)| format!("{}:{}", texto(k), v))
        .collect();
    let ranking: Vec<String> = a
        .ranking
        .iter()
        .map(|(autor, pts)| format!("{{\"autor\":{},\"pontos\":{}}}", texto(autor), pts))
        .collect();
    let codigo: Vec<String> = CODIGO_DE_RESPEITO.iter().map(|c| texto(c)).collect();
    let alertas: Vec<String> = a.alertas.iter().map(|c| texto(c)).collect();
    format!(
        "{{\"comunidade\":{},\"indice_respeito\":{},\"por_categoria\":{{{}}},\"mensagens\":[{}],\"eventos\":[{}],\"ranking\":[{}],\"codigo_de_respeito\":[{}],\"alertas\":[{}]}}",
        texto(&a.comunidade),
        a.indice_respeito,
        categorias.join(","),
        mensagens.join(","),
        eventos.join(","),
        ranking.join(","),
        codigo.join(","),
        alertas.join(",")
    )
}

pub fn formatar(a: &Analise) -> String {
    let mut s = format!(
        "ARA 258 · Torcedores Conectados — {}\nÍndice de respeito do mural: {}% ({} mensagens: {} de festa, {} de respeito, {} neutras, {} pedem atenção)\n\nMural da torcida:\n",
        a.comunidade,
        a.indice_respeito,
        a.mensagens.len(),
        a.por_categoria["festa"],
        a.por_categoria["respeito"],
        a.por_categoria["neutra"],
        a.por_categoria["atencao"],
    );
    for m in &a.mensagens {
        s.push_str(&format!(
            "  [{}] {}: {} ({} curtidas)\n",
            m.categoria, m.autor, m.texto, m.curtidas
        ));
    }
    s.push_str("\nQuem anima com respeito (ranking):\n");
    for (autor, pts) in &a.ranking {
        s.push_str(&format!("  {autor}: {pts} pontos\n"));
    }
    s.push_str("\nAgenda da festa:\n");
    for e in &a.eventos {
        s.push_str(&format!("  {} — {} ({})\n", e.data, e.titulo, e.local));
    }
    s.push_str("\nCódigo de respeito:\n");
    for regra in CODIGO_DE_RESPEITO {
        s.push_str(&format!("  · {regra}\n"));
    }
    if !a.alertas.is_empty() {
        s.push_str("\nAlertas:\n");
        for alerta in &a.alertas {
            s.push_str(&format!("  ! {alerta}\n"));
        }
    }
    s
}
