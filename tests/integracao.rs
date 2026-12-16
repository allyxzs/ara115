use ara115::grafico::grafico_svg;
use ara115::json::{analisar, Json};
use ara115::nucleo::{requisicao_de_json, requisitar, texto_demo, Requisicao};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn req(metodo: &str, caminho: &str) -> Requisicao {
    Requisicao { metodo: metodo.into(), caminho: caminho.into(), corpo: None }
}

#[test]
fn get_usuario_existente_200() {
    let r = requisitar(&req("GET", "/usuarios/2"));
    assert_eq!(r.status, 200);
    assert_eq!(r.corpo.get("nome").and_then(|v| v.texto()), Some("Bruno Sales"));
}

#[test]
fn get_usuario_inexistente_404_explicado() {
    let r = requisitar(&req("GET", "/usuarios/99"));
    assert_eq!(r.status, 404);
    assert!(r.corpo.get("dica").is_some());
}

#[test]
fn filtro_por_consulta_na_url() {
    let r = requisitar(&req("GET", "/produtos?categoria=arte"));
    assert_eq!(r.status, 200);
    match r.corpo.get("produtos") {
        Some(Json::Lista(itens)) => assert_eq!(itens.len(), 2),
        outro => panic!("esperava lista de produtos, veio {:?}", outro),
    }
    assert!(r.explicacao.iter().any(|e| e.contains("consulta")));
}

#[test]
fn post_pedido_cria_201_com_total_e_location() {
    let mut pedido = req("POST", "/pedidos");
    pedido.corpo = Some(Json::obj(vec![
        ("produto_id", Json::Num(2.0)),
        ("quantidade", Json::Num(3.0)),
    ]));
    let r = requisitar(&pedido);
    assert_eq!(r.status, 201);
    assert_eq!(r.corpo.get("total").and_then(|v| v.numero()), Some(83.70));
    assert!(r.cabecalhos.iter().any(|(k, v)| k == "Location" && v == "/pedidos/101"));
}

#[test]
fn post_sem_corpo_400() {
    let r = requisitar(&req("POST", "/pedidos"));
    assert_eq!(r.status, 400);
}

#[test]
fn delete_204_sem_corpo() {
    let r = requisitar(&req("DELETE", "/usuarios/1"));
    assert_eq!(r.status, 204);
    assert_eq!(r.corpo, Json::Nulo);
}

#[test]
fn metodo_errado_405_com_allow() {
    let r = requisitar(&req("DELETE", "/produtos"));
    assert_eq!(r.status, 405);
    assert!(r.cabecalhos.iter().any(|(k, _)| k == "Allow"));
}

#[test]
fn rota_desconhecida_404_com_cardapio() {
    let r = requisitar(&req("GET", "/relatorios"));
    assert_eq!(r.status, 404);
    let dica = r.corpo.get("dica").and_then(|v| v.texto()).unwrap_or("");
    assert!(dica.contains("/usuarios"));
}

#[test]
fn json_ida_e_volta() {
    let original = analisar("{\"a\": [1, 2.5, true, null], \"b\": \"olá\\n\" }").unwrap();
    let texto = original.escrever();
    assert_eq!(analisar(&texto).unwrap(), original);
    assert!(analisar("{quebrado").is_err());
}

#[test]
fn requisicao_de_json_valida_campos() {
    assert!(requisicao_de_json(&analisar("{\"metodo\": \"GET\"}").unwrap()).is_err());
    assert!(requisicao_de_json(
        &analisar("{\"metodo\": \"GET\", \"caminho\": \"usuarios\"}").unwrap()
    )
    .is_err());
    let ok = requisicao_de_json(
        &analisar("{\"metodo\": \"GET\", \"caminho\": \"/usuarios\"}").unwrap(),
    )
    .unwrap();
    assert_eq!(ok.caminho, "/usuarios");
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(texto_demo(), texto_demo());
    assert!(texto_demo().contains("201 Created"));
    assert!(texto_demo().contains("404 Not Found"));
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().starts_with("<svg "));
}

fn http(porta: u16, pedido: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    stream.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    stream.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || ara115::web::servir_em(listener));

    let health = http(porta, "GET /api/health HTTP/1.1\r\nHost: local\r\n\r\n");
    assert!(health.contains("200 OK"));
    assert!(health.contains("\"agente\":\"ara115\""));
    assert!(health.contains("\"porta\":1150"));

    let demo = http(porta, "GET /api/demo HTTP/1.1\r\nHost: local\r\n\r\n");
    assert!(demo.contains("cenarios"));

    let corpo = "{\"metodo\":\"GET\",\"caminho\":\"/usuarios/1\"}";
    let post = http(
        porta,
        &format!(
            "POST /api/requisitar HTTP/1.1\r\nHost: local\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            corpo.len(),
            corpo
        ),
    );
    assert!(post.contains("Ana Ribeiro"));

    let pagina = http(porta, "GET / HTTP/1.1\r\nHost: local\r\n\r\n");
    assert!(pagina.contains("APIs Explicadas"));
    assert!(pagina.contains("Enviar requisição simulada"));
}
