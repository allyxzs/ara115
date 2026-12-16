//! Servidor HTTP local (só 127.0.0.1) + página. Biblioteca padrão apenas.

use crate::json::{analisar, Json};
use crate::nucleo::{cenarios_demo, requisicao_de_json, requisitar, resposta_json};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

pub fn pagina_html() -> &'static str {
    include_str!("pagina.html")
}

fn responder(stream: &mut TcpStream, status: u16, tipo: &str, corpo: &str) {
    let texto = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        _ => "Status",
    };
    let resposta = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        texto,
        tipo,
        corpo.len(),
        corpo
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn atender(mut stream: TcpStream) {
    let mut buffer = Vec::new();
    let mut pedaco = [0u8; 4096];
    // lê até o fim dos cabeçalhos e depois o corpo pelo Content-Length
    let mut cabecalho_fim = None;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buffer.extend_from_slice(&pedaco[..n]);
                if cabecalho_fim.is_none() {
                    if let Some(pos) = buffer.windows(4).position(|j| j == b"\r\n\r\n") {
                        cabecalho_fim = Some(pos + 4);
                    }
                }
                if let Some(fim) = cabecalho_fim {
                    let cabecalhos = String::from_utf8_lossy(&buffer[..fim]).to_lowercase();
                    let tamanho: usize = cabecalhos
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length:"))
                        .and_then(|v| v.trim().parse().ok())
                        .unwrap_or(0);
                    if buffer.len() >= fim + tamanho.min(100_000) {
                        break;
                    }
                }
                if buffer.len() > 200_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buffer).to_string();
    let mut linhas = texto.lines();
    let primeira = linhas.next().unwrap_or("");
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let caminho = partes.next().unwrap_or("/");
    let corpo = texto.split("\r\n\r\n").nth(1).unwrap_or("");

    match (metodo, caminho) {
        ("GET", "/") => responder(&mut stream, 200, "text/html; charset=utf-8", pagina_html()),
        ("GET", "/api/health") => responder(
            &mut stream,
            200,
            "application/json; charset=utf-8",
            &Json::obj(vec![
                ("ok", Json::Bool(true)),
                ("agente", Json::txt("ara115")),
                ("porta", Json::Num(crate::PORTA as f64)),
            ])
            .escrever(),
        ),
        ("GET", "/api/demo") => {
            let cenarios: Vec<Json> = cenarios_demo()
                .iter()
                .map(|req| {
                    Json::obj(vec![
                        ("metodo", Json::txt(&req.metodo)),
                        ("caminho", Json::txt(&req.caminho)),
                        ("resposta", resposta_json(&requisitar(req))),
                    ])
                })
                .collect();
            responder(
                &mut stream,
                200,
                "application/json; charset=utf-8",
                &Json::obj(vec![("cenarios", Json::Lista(cenarios))]).escrever(),
            );
        }
        ("POST", "/api/requisitar") => {
            let resultado = analisar(if corpo.trim().is_empty() { "{}" } else { corpo })
                .and_then(|bruto| requisicao_de_json(&bruto));
            match resultado {
                Ok(req) => responder(
                    &mut stream,
                    200,
                    "application/json; charset=utf-8",
                    &resposta_json(&requisitar(&req)).escrever(),
                ),
                Err(erro) => responder(
                    &mut stream,
                    400,
                    "application/json; charset=utf-8",
                    &Json::obj(vec![("ok", Json::Bool(false)), ("erro", Json::txt(&erro))]).escrever(),
                ),
            }
        }
        _ => responder(
            &mut stream,
            404,
            "application/json; charset=utf-8",
            &Json::obj(vec![
                ("ok", Json::Bool(false)),
                ("erro", Json::txt("rota não encontrada")),
            ])
            .escrever(),
        ),
    }
}

pub fn servir_em(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            std::thread::spawn(move || atender(stream));
        }
    }
}

pub fn servir(porta: u16) {
    let listener = TcpListener::bind(("127.0.0.1", porta)).expect("não consegui abrir a porta local");
    println!(
        "ARA 115 · APIs Explicadas em http://127.0.0.1:{} (só local, Ctrl+C para parar)",
        porta
    );
    servir_em(listener);
}
