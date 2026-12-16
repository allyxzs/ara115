//! Núcleo: uma API fictícia local (usuários/produtos/pedidos) que responde
//! a requisições simuladas e explica cada parte da conversa cliente↔servidor.

use crate::json::Json;

#[derive(Debug, Clone)]
pub struct Requisicao {
    pub metodo: String,
    pub caminho: String, // pode trazer ?consulta
    pub corpo: Option<Json>,
}

#[derive(Debug, Clone)]
pub struct Resposta {
    pub status: u16,
    pub status_texto: String,
    pub cabecalhos: Vec<(String, String)>,
    pub corpo: Json,
    pub latencia_ms: u32,
    pub explicacao: Vec<String>,
}

fn usuarios() -> Vec<Json> {
    vec![
        Json::obj(vec![("id", Json::Num(1.0)), ("nome", Json::txt("Ana Ribeiro")), ("cidade", Json::txt("Curitiba"))]),
        Json::obj(vec![("id", Json::Num(2.0)), ("nome", Json::txt("Bruno Sales")), ("cidade", Json::txt("São Paulo"))]),
        Json::obj(vec![("id", Json::Num(3.0)), ("nome", Json::txt("Clara Nunes")), ("cidade", Json::txt("Recife"))]),
    ]
}

fn produtos() -> Vec<Json> {
    vec![
        Json::obj(vec![("id", Json::Num(1.0)), ("nome", Json::txt("Caderno pautado")), ("categoria", Json::txt("papelaria")), ("preco", Json::Num(24.90))]),
        Json::obj(vec![("id", Json::Num(2.0)), ("nome", Json::txt("Tinta acrílica 250 ml")), ("categoria", Json::txt("arte")), ("preco", Json::Num(27.90))]),
        Json::obj(vec![("id", Json::Num(3.0)), ("nome", Json::txt("Pincel chato nº 12")), ("categoria", Json::txt("arte")), ("preco", Json::Num(12.40))]),
    ]
}

pub fn significado_metodo(metodo: &str) -> &'static str {
    match metodo {
        "GET" => "GET = buscar/ler. Não muda nada no servidor; pode repetir à vontade.",
        "POST" => "POST = criar algo novo, enviando dados no corpo da requisição.",
        "PUT" => "PUT = substituir um recurso inteiro pelo que vai no corpo.",
        "PATCH" => "PATCH = mudar só um pedaço do recurso.",
        "DELETE" => "DELETE = apagar o recurso indicado no caminho.",
        _ => "Método pouco comum — os do dia a dia são GET, POST, PUT, PATCH e DELETE.",
    }
}

pub fn familia_status(status: u16) -> &'static str {
    match status {
        200..=299 => "2xx = deu certo",
        300..=399 => "3xx = redirecionamento (procure em outro endereço)",
        400..=499 => "4xx = o pedido tinha um problema (culpa de quem chamou)",
        _ => "5xx = o servidor tropeçou (culpa de quem responde)",
    }
}

fn texto_status(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Status",
    }
}

fn erro(_status: u16, mensagem: &str, dica: &str) -> Json {
    Json::obj(vec![
        ("erro", Json::txt(mensagem)),
        ("dica", Json::txt(dica)),
    ])
}

/// Executa a requisição contra a API fictícia e explica a conversa inteira.
pub fn requisitar(req: &Requisicao) -> Resposta {
    let metodo = req.metodo.to_uppercase();
    let (rota, consulta) = match req.caminho.split_once('?') {
        Some((r, q)) => (r.to_string(), q.to_string()),
        None => (req.caminho.clone(), String::new()),
    };
    let partes: Vec<&str> = rota.trim_matches('/').split('/').filter(|p| !p.is_empty()).collect();
    let mut explicacao = vec![
        significado_metodo(&metodo).to_string(),
        format!("O caminho {} diz QUAL recurso você quer; a API é o cardápio de caminhos que o servidor aceita.", rota),
    ];
    if !consulta.is_empty() {
        explicacao.push(format!(
            "Depois do ? vem a consulta ({}): filtros e opções, sem mudar o recurso.",
            consulta
        ));
    }
    if req.corpo.is_some() {
        explicacao.push("O corpo (body) carrega os dados em JSON; o cabeçalho Content-Type avisa o formato.".to_string());
    }

    let (status, corpo, extras): (u16, Json, Vec<(String, String)>) = match (metodo.as_str(), partes.as_slice()) {
        ("GET", ["usuarios"]) => (200, Json::obj(vec![("usuarios", Json::Lista(usuarios()))]), vec![]),
        ("GET", ["usuarios", id]) => match id.parse::<f64>() {
            Ok(n) => match usuarios().into_iter().find(|u| u.get("id").and_then(|v| v.numero()) == Some(n)) {
                Some(u) => (200, u, vec![]),
                None => (404, erro(404, "usuário não encontrado", "Confira o id: existem 1, 2 e 3. 404 é o servidor dizendo aqui não tem isso."), vec![]),
            },
            Err(_) => (400, erro(400, "id precisa ser um número", "Exemplo: GET /usuarios/2"), vec![]),
        },
        ("DELETE", ["usuarios", id]) => match id.parse::<f64>() {
            Ok(n) if (1.0..=3.0).contains(&n) => (204, Json::Nulo, vec![]),
            _ => (404, erro(404, "usuário não encontrado", "Nada foi apagado: o id não existe nesta API fictícia."), vec![]),
        },
        ("GET", ["produtos"]) => {
            let categoria = consulta
                .split('&')
                .find_map(|par| par.strip_prefix("categoria="))
                .map(|v| v.to_string());
            let lista: Vec<Json> = produtos()
                .into_iter()
                .filter(|p| match &categoria {
                    None => true,
                    Some(c) => p.get("categoria").and_then(|v| v.texto()) == Some(c.as_str()),
                })
                .collect();
            (200, Json::obj(vec![("produtos", Json::Lista(lista))]), vec![])
        }
        ("POST", ["pedidos"]) => {
            let corpo = req.corpo.clone().unwrap_or(Json::Nulo);
            let produto_id = corpo.get("produto_id").and_then(|v| v.numero());
            let quantidade = corpo.get("quantidade").and_then(|v| v.numero());
            match (produto_id, quantidade) {
                (Some(pid), Some(qtd)) if qtd >= 1.0 => {
                    match produtos().into_iter().find(|p| p.get("id").and_then(|v| v.numero()) == Some(pid)) {
                        Some(p) => {
                            let preco = p.get("preco").and_then(|v| v.numero()).unwrap_or(0.0);
                            let total = (preco * qtd * 100.0).round() / 100.0;
                            (
                                201,
                                Json::obj(vec![
                                    ("pedido_id", Json::Num(101.0)),
                                    ("produto", p.get("nome").cloned().unwrap_or(Json::Nulo)),
                                    ("quantidade", Json::Num(qtd)),
                                    ("total", Json::Num(total)),
                                    ("status", Json::txt("criado")),
                                ]),
                                vec![("Location".to_string(), "/pedidos/101".to_string())],
                            )
                        }
                        None => (404, erro(404, "produto não encontrado", "Confira o produto_id: existem 1, 2 e 3."), vec![]),
                    }
                }
                _ => (400, erro(400, "corpo incompleto", "Envie JSON com produto_id e quantidade (>= 1). Ex.: {\"produto_id\": 2, \"quantidade\": 3}"), vec![]),
            }
        }
        (_, ["usuarios"]) | (_, ["usuarios", _]) | (_, ["produtos"]) | (_, ["pedidos"]) => (
            405,
            erro(405, "método não permitido neste caminho", "O caminho existe, mas não aceita esse método. Veja o cabeçalho Allow."),
            vec![("Allow".to_string(), "GET, POST, DELETE".to_string())],
        ),
        _ => (
            404,
            erro(404, "rota não encontrada", "Rotas desta API: GET /usuarios, GET /usuarios/{id}, DELETE /usuarios/{id}, GET /produtos?categoria=arte, POST /pedidos."),
            vec![],
        ),
    };

    explicacao.push(format!(
        "A resposta volta com status {} {} — {}.",
        status,
        texto_status(status),
        familia_status(status)
    ));
    if status == 201 {
        explicacao.push("201 Created é o GET/POST bem-sucedido de quem criou algo; o cabeçalho Location aponta o novo recurso.".to_string());
    }
    if status == 204 {
        explicacao.push("204 No Content: deu certo e não há corpo para mostrar — típico do DELETE.".to_string());
    }
    explicacao.push("Os cabeçalhos (headers) são metadados da conversa: formato do corpo, onde o recurso novo mora, etc.".to_string());

    // Latência determinística (simulada): depende só do tamanho da rota.
    let latencia_ms = 18 + (rota.len() as u32 * 7) % 60 + if metodo == "POST" { 25 } else { 0 };
    let mut cabecalhos = vec![
        ("Content-Type".to_string(), "application/json; charset=utf-8".to_string()),
        ("X-Agente".to_string(), "ara115 (API fictícia local)".to_string()),
    ];
    cabecalhos.extend(extras);

    Resposta {
        status,
        status_texto: texto_status(status).to_string(),
        cabecalhos,
        corpo,
        latencia_ms,
        explicacao,
    }
}

pub fn requisicao_de_json(bruto: &Json) -> Result<Requisicao, String> {
    let metodo = bruto
        .get("metodo")
        .and_then(|v| v.texto())
        .ok_or("falta o campo metodo (ex.: GET)")?
        .to_string();
    let caminho = bruto
        .get("caminho")
        .and_then(|v| v.texto())
        .ok_or("falta o campo caminho (ex.: /usuarios/2)")?
        .to_string();
    if !caminho.starts_with('/') {
        return Err("o caminho deve começar com / (ex.: /produtos?categoria=arte)".to_string());
    }
    Ok(Requisicao {
        metodo,
        caminho,
        corpo: bruto.get("corpo").cloned(),
    })
}

pub fn resposta_json(r: &Resposta) -> Json {
    Json::obj(vec![
        ("status", Json::Num(r.status as f64)),
        ("status_texto", Json::txt(&r.status_texto)),
        (
            "cabecalhos",
            Json::Objeto(r.cabecalhos.iter().map(|(k, v)| (k.clone(), Json::txt(v))).collect()),
        ),
        ("corpo", r.corpo.clone()),
        ("latencia_ms", Json::Num(r.latencia_ms as f64)),
        (
            "explicacao",
            Json::Lista(r.explicacao.iter().map(|e| Json::txt(e)).collect()),
        ),
    ])
}

/// Cenários fixos da demonstração: ler, filtrar, criar e errar de propósito.
pub fn cenarios_demo() -> Vec<Requisicao> {
    vec![
        Requisicao { metodo: "GET".into(), caminho: "/usuarios/2".into(), corpo: None },
        Requisicao { metodo: "GET".into(), caminho: "/produtos?categoria=arte".into(), corpo: None },
        Requisicao {
            metodo: "POST".into(),
            caminho: "/pedidos".into(),
            corpo: Some(Json::obj(vec![("produto_id", Json::Num(2.0)), ("quantidade", Json::Num(3.0))])),
        },
        Requisicao { metodo: "GET".into(), caminho: "/usuarios/99".into(), corpo: None },
    ]
}

pub fn texto_demo() -> String {
    let mut s = String::new();
    s.push_str("ARA 115 · APIs Explicadas — demonstração (API fictícia local, referência 2026-12-16)\n\n");
    s.push_str("Uma API é um cardápio de pedidos que um programa aceita de outro:\n");
    s.push_str("você manda uma requisição (método + caminho + corpo opcional) e recebe\n");
    s.push_str("uma resposta (status + cabeçalhos + corpo, quase sempre em JSON).\n");
    for req in cenarios_demo() {
        let r = requisitar(&req);
        s.push_str(&format!("\n→ {} {}\n", req.metodo, req.caminho));
        if let Some(corpo) = &req.corpo {
            s.push_str(&format!("  corpo: {}\n", corpo.escrever()));
        }
        s.push_str(&format!("← {} {} · {} ms (latência simulada)\n", r.status, r.status_texto, r.latencia_ms));
        for (k, v) in &r.cabecalhos {
            s.push_str(&format!("  {}: {}\n", k, v));
        }
        if r.corpo != Json::Nulo {
            for linha in r.corpo.escrever_bonito().lines() {
                s.push_str(&format!("  {}\n", linha));
            }
        }
        s.push_str(&format!("  lição: {}\n", r.explicacao.last().cloned().unwrap_or_default()));
    }
    s.push_str("\nResumo de bolso: GET lê, POST cria, DELETE apaga; 2xx deu certo,\n");
    s.push_str("4xx o pedido tinha problema, 5xx o servidor tropeçou.\n");
    s
}
