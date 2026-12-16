//! JSON mínimo (parse + escrita), suficiente para o agente e sem crates.

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Nulo,
    Bool(bool),
    Num(f64),
    Texto(String),
    Lista(Vec<Json>),
    Objeto(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, chave: &str) -> Option<&Json> {
        match self {
            Json::Objeto(pares) => pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Json::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Json::Num(n) => Some(*n),
            _ => None,
        }
    }
    pub fn obj(pares: Vec<(&str, Json)>) -> Json {
        Json::Objeto(pares.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    }
    pub fn txt(s: &str) -> Json {
        Json::Texto(s.to_string())
    }
    pub fn escrever(&self) -> String {
        let mut saida = String::new();
        self.escrever_em(&mut saida, 0, false);
        saida
    }
    pub fn escrever_bonito(&self) -> String {
        let mut saida = String::new();
        self.escrever_em(&mut saida, 0, true);
        saida
    }
    fn escrever_em(&self, saida: &mut String, nivel: usize, bonito: bool) {
        match self {
            Json::Nulo => saida.push_str("null"),
            Json::Bool(b) => saida.push_str(if *b { "true" } else { "false" }),
            Json::Num(n) => {
                if n.fract() == 0.0 && n.abs() < 1e15 {
                    saida.push_str(&format!("{}", *n as i64));
                } else {
                    saida.push_str(&format!("{:.2}", n).trim_end_matches('0').trim_end_matches('.'));
                }
            }
            Json::Texto(s) => escrever_texto(s, saida),
            Json::Lista(itens) => {
                if itens.is_empty() {
                    saida.push_str("[]");
                    return;
                }
                saida.push('[');
                for (i, item) in itens.iter().enumerate() {
                    if i > 0 {
                        saida.push(',');
                    }
                    if bonito {
                        saida.push('\n');
                        saida.push_str(&"  ".repeat(nivel + 1));
                    }
                    item.escrever_em(saida, nivel + 1, bonito);
                }
                if bonito {
                    saida.push('\n');
                    saida.push_str(&"  ".repeat(nivel));
                }
                saida.push(']');
            }
            Json::Objeto(pares) => {
                if pares.is_empty() {
                    saida.push_str("{}");
                    return;
                }
                saida.push('{');
                for (i, (k, v)) in pares.iter().enumerate() {
                    if i > 0 {
                        saida.push(',');
                    }
                    if bonito {
                        saida.push('\n');
                        saida.push_str(&"  ".repeat(nivel + 1));
                    }
                    escrever_texto(k, saida);
                    saida.push(':');
                    if bonito {
                        saida.push(' ');
                    }
                    v.escrever_em(saida, nivel + 1, bonito);
                }
                if bonito {
                    saida.push('\n');
                    saida.push_str(&"  ".repeat(nivel));
                }
                saida.push('}');
            }
        }
    }
}

fn escrever_texto(s: &str, saida: &mut String) {
    saida.push('"');
    for c in s.chars() {
        match c {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida.push('"');
}

pub fn analisar(entrada: &str) -> Result<Json, String> {
    let bytes: Vec<char> = entrada.chars().collect();
    let mut pos = 0usize;
    let valor = valor_em(&bytes, &mut pos)?;
    pular_espacos(&bytes, &mut pos);
    if pos != bytes.len() {
        return Err(format!("sobrou texto depois do JSON na posição {}", pos));
    }
    Ok(valor)
}

fn pular_espacos(b: &[char], pos: &mut usize) {
    while *pos < b.len() && b[*pos].is_whitespace() {
        *pos += 1;
    }
}

fn valor_em(b: &[char], pos: &mut usize) -> Result<Json, String> {
    pular_espacos(b, pos);
    match b.get(*pos) {
        None => Err("JSON vazio ou incompleto".to_string()),
        Some('{') => {
            *pos += 1;
            let mut pares = Vec::new();
            pular_espacos(b, pos);
            if b.get(*pos) == Some(&'}') {
                *pos += 1;
                return Ok(Json::Objeto(pares));
            }
            loop {
                pular_espacos(b, pos);
                let chave = match valor_em(b, pos)? {
                    Json::Texto(s) => s,
                    _ => return Err("chave de objeto precisa ser texto".to_string()),
                };
                pular_espacos(b, pos);
                if b.get(*pos) != Some(&':') {
                    return Err("esperava ':' depois da chave".to_string());
                }
                *pos += 1;
                let valor = valor_em(b, pos)?;
                pares.push((chave, valor));
                pular_espacos(b, pos);
                match b.get(*pos) {
                    Some(',') => *pos += 1,
                    Some('}') => {
                        *pos += 1;
                        return Ok(Json::Objeto(pares));
                    }
                    _ => return Err("esperava ',' ou '}' no objeto".to_string()),
                }
            }
        }
        Some('[') => {
            *pos += 1;
            let mut itens = Vec::new();
            pular_espacos(b, pos);
            if b.get(*pos) == Some(&']') {
                *pos += 1;
                return Ok(Json::Lista(itens));
            }
            loop {
                itens.push(valor_em(b, pos)?);
                pular_espacos(b, pos);
                match b.get(*pos) {
                    Some(',') => *pos += 1,
                    Some(']') => {
                        *pos += 1;
                        return Ok(Json::Lista(itens));
                    }
                    _ => return Err("esperava ',' ou ']' na lista".to_string()),
                }
            }
        }
        Some('"') => Ok(Json::Texto(texto_em(b, pos)?)),
        Some('t') => literal(b, pos, "true", Json::Bool(true)),
        Some('f') => literal(b, pos, "false", Json::Bool(false)),
        Some('n') => literal(b, pos, "null", Json::Nulo),
        Some(c) if *c == '-' || c.is_ascii_digit() => {
            let inicio = *pos;
            while *pos < b.len() && (b[*pos].is_ascii_digit() || "-+.eE".contains(b[*pos])) {
                *pos += 1;
            }
            let trecho: String = b[inicio..*pos].iter().collect();
            trecho
                .parse::<f64>()
                .map(Json::Num)
                .map_err(|_| format!("número inválido: {}", trecho))
        }
        Some(c) => Err(format!("caractere inesperado no JSON: {}", c)),
    }
}

fn literal(b: &[char], pos: &mut usize, esperado: &str, valor: Json) -> Result<Json, String> {
    for c in esperado.chars() {
        if b.get(*pos) != Some(&c) {
            return Err(format!("esperava {}", esperado));
        }
        *pos += 1;
    }
    Ok(valor)
}

fn texto_em(b: &[char], pos: &mut usize) -> Result<String, String> {
    *pos += 1; // aspas de abertura
    let mut saida = String::new();
    loop {
        match b.get(*pos) {
            None => return Err("texto sem aspas de fechamento".to_string()),
            Some('"') => {
                *pos += 1;
                return Ok(saida);
            }
            Some('\\') => {
                *pos += 1;
                match b.get(*pos) {
                    Some('"') => saida.push('"'),
                    Some('\\') => saida.push('\\'),
                    Some('/') => saida.push('/'),
                    Some('n') => saida.push('\n'),
                    Some('r') => saida.push('\r'),
                    Some('t') => saida.push('\t'),
                    Some('b') => saida.push('\u{0008}'),
                    Some('f') => saida.push('\u{000C}'),
                    Some('u') => {
                        let hex: String = b.get(*pos + 1..*pos + 5).ok_or("\\u incompleto")?.iter().collect();
                        let codigo = u32::from_str_radix(&hex, 16).map_err(|_| "\\u inválido")?;
                        saida.push(char::from_u32(codigo).unwrap_or('�'));
                        *pos += 4;
                    }
                    _ => return Err("escape inválido em texto JSON".to_string()),
                }
                *pos += 1;
            }
            Some(c) => {
                saida.push(*c);
                *pos += 1;
            }
        }
    }
}
