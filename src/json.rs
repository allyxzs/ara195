//! JSON mínimo (só std): objetos, listas, textos, números, bool e null.
//! Suficiente para o arquivo de circuito e para a API local.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Json>),
    Objeto(BTreeMap<String, Json>),
}

impl Json {
    pub fn get(&self, chave: &str) -> Option<&Json> {
        match self {
            Json::Objeto(m) => m.get(chave),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Json::Numero(n) => Some(*n),
            _ => None,
        }
    }
    pub fn lista_numeros(&self) -> Option<Vec<f64>> {
        match self {
            Json::Lista(itens) => itens.iter().map(|i| i.numero()).collect(),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Json::Texto(s) => Some(s),
            _ => None,
        }
    }
}

pub fn analisar(entrada: &str) -> Result<Json, String> {
    let bytes: Vec<char> = entrada.chars().collect();
    let mut pos = 0usize;
    let valor = valor(&bytes, &mut pos)?;
    pular_espacos(&bytes, &mut pos);
    if pos != bytes.len() {
        return Err(format!("conteúdo extra após o JSON na posição {pos}"));
    }
    Ok(valor)
}

fn pular_espacos(b: &[char], pos: &mut usize) {
    while *pos < b.len() && b[*pos].is_whitespace() {
        *pos += 1;
    }
}

fn esperar(b: &[char], pos: &mut usize, esperado: char) -> Result<(), String> {
    pular_espacos(b, pos);
    if *pos < b.len() && b[*pos] == esperado {
        *pos += 1;
        Ok(())
    } else {
        Err(format!("esperava '{esperado}' na posição {}", *pos))
    }
}

fn valor(b: &[char], pos: &mut usize) -> Result<Json, String> {
    pular_espacos(b, pos);
    if *pos >= b.len() {
        return Err("fim inesperado do JSON".to_string());
    }
    match b[*pos] {
        '{' => {
            *pos += 1;
            let mut mapa = BTreeMap::new();
            pular_espacos(b, pos);
            if *pos < b.len() && b[*pos] == '}' {
                *pos += 1;
                return Ok(Json::Objeto(mapa));
            }
            loop {
                let chave = match valor(b, pos)? {
                    Json::Texto(s) => s,
                    _ => return Err("chave de objeto precisa ser texto".to_string()),
                };
                esperar(b, pos, ':')?;
                let v = valor(b, pos)?;
                mapa.insert(chave, v);
                pular_espacos(b, pos);
                if *pos < b.len() && b[*pos] == ',' {
                    *pos += 1;
                } else {
                    esperar(b, pos, '}')?;
                    break;
                }
            }
            Ok(Json::Objeto(mapa))
        }
        '[' => {
            *pos += 1;
            let mut itens = Vec::new();
            pular_espacos(b, pos);
            if *pos < b.len() && b[*pos] == ']' {
                *pos += 1;
                return Ok(Json::Lista(itens));
            }
            loop {
                itens.push(valor(b, pos)?);
                pular_espacos(b, pos);
                if *pos < b.len() && b[*pos] == ',' {
                    *pos += 1;
                } else {
                    esperar(b, pos, ']')?;
                    break;
                }
            }
            Ok(Json::Lista(itens))
        }
        '"' => Ok(Json::Texto(texto(b, pos)?)),
        't' => literal(b, pos, "true", Json::Bool(true)),
        'f' => literal(b, pos, "false", Json::Bool(false)),
        'n' => literal(b, pos, "null", Json::Nulo),
        _ => numero(b, pos),
    }
}

fn literal(b: &[char], pos: &mut usize, palavra: &str, valor: Json) -> Result<Json, String> {
    for c in palavra.chars() {
        if *pos >= b.len() || b[*pos] != c {
            return Err(format!("literal inválido, esperava {palavra}"));
        }
        *pos += 1;
    }
    Ok(valor)
}

fn texto(b: &[char], pos: &mut usize) -> Result<String, String> {
    *pos += 1; // aspas iniciais
    let mut s = String::new();
    while *pos < b.len() {
        match b[*pos] {
            '"' => {
                *pos += 1;
                return Ok(s);
            }
            '\\' => {
                *pos += 1;
                if *pos >= b.len() {
                    break;
                }
                match b[*pos] {
                    'n' => s.push('\n'),
                    't' => s.push('\t'),
                    'r' => s.push('\r'),
                    '"' => s.push('"'),
                    '\\' => s.push('\\'),
                    '/' => s.push('/'),
                    'u' => {
                        let hex: String = b.iter().skip(*pos + 1).take(4).collect();
                        let codigo = u32::from_str_radix(&hex, 16)
                            .map_err(|_| "escape \\u inválido".to_string())?;
                        s.push(char::from_u32(codigo).unwrap_or('�'));
                        *pos += 4;
                    }
                    outro => return Err(format!("escape inválido: \\{outro}")),
                }
                *pos += 1;
            }
            c => {
                s.push(c);
                *pos += 1;
            }
        }
    }
    Err("texto sem aspas de fechamento".to_string())
}

fn numero(b: &[char], pos: &mut usize) -> Result<Json, String> {
    let inicio = *pos;
    while *pos < b.len() && matches!(b[*pos], '-' | '+' | '.' | 'e' | 'E' | '0'..='9') {
        *pos += 1;
    }
    let trecho: String = b[inicio..*pos].iter().collect();
    trecho
        .parse::<f64>()
        .map(Json::Numero)
        .map_err(|_| format!("número inválido: {trecho}"))
}

/// Escapa um texto para embutir em JSON de saída.
pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}
