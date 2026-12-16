use ara115::grafico::grafico_svg;
use ara115::json::analisar;
use ara115::nucleo::{requisicao_de_json, requisitar, texto_demo};
use ara115::web::servir;
use std::process::ExitCode;

fn ajuda() {
    println!("ARA 115 · APIs Explicadas — o que é uma API e como consumir a primeira");
    println!();
    println!("Uso:");
    println!("  ara115 demo                          4 requisições simuladas, explicadas");
    println!("  ara115 requisitar <pedido.json>      envia a sua requisição à API fictícia");
    println!("  ara115 grafico <arquivo.svg>         gráfico determinístico");
    println!("  ara115 serve                         página local em http://127.0.0.1:{}", ara115::PORTA);
    println!("  ara115 --version                     versão");
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("ajuda");
    let resultado: Result<(), String> = (|| {
        match comando {
            "demo" => print!("{}", texto_demo()),
            "grafico" => {
                let destino = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
                std::fs::write(destino, grafico_svg()).map_err(|e| e.to_string())?;
                println!("gráfico escrito em {}", destino);
            }
            "requisitar" => {
                let caminho = args
                    .get(1)
                    .ok_or("informe o arquivo: ara115 requisitar exemplo/requisicao-exemplo.json")?;
                let texto = std::fs::read_to_string(caminho).map_err(|e| e.to_string())?;
                let bruto = analisar(&texto)?;
                let req = requisicao_de_json(&bruto)?;
                let r = requisitar(&req);
                println!("→ {} {}", req.metodo, req.caminho);
                println!("← {} {} · {} ms (latência simulada)", r.status, r.status_texto, r.latencia_ms);
                for (k, v) in &r.cabecalhos {
                    println!("  {}: {}", k, v);
                }
                if r.corpo != ara115::json::Json::Nulo {
                    println!("{}", r.corpo.escrever_bonito());
                }
                for e in &r.explicacao {
                    println!("  lição: {}", e);
                }
            }
            "serve" => servir(ara115::PORTA),
            "--version" | "-v" => println!("ara115 1.0.0"),
            _ => ajuda(),
        }
        Ok(())
    })();
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(erro) => {
            eprintln!("erro: {}", erro);
            ExitCode::from(2)
        }
    }
}
