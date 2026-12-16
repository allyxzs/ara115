//! grafico.svg determinístico: status dos cenários da demonstração.

use crate::nucleo::{cenarios_demo, requisitar};

pub fn grafico_svg() -> String {
    let mut dois_xx = 0;
    let mut quatro_xx = 0;
    for req in cenarios_demo() {
        match requisitar(&req).status {
            200..=299 => dois_xx += 1,
            400..=499 => quatro_xx += 1,
            _ => {}
        }
    }
    let barras = [
        ("2xx · deu certo", dois_xx, "#22d3ee"),
        ("4xx · pedido com problema", quatro_xx, "#f472b6"),
    ];
    let maior = barras.iter().map(|b| b.1).max().unwrap_or(1).max(1);
    let mut linhas = String::new();
    for (i, (rotulo, valor, cor)) in barras.iter().enumerate() {
        let y = 130 + i * 70;
        let w = (*valor as f64 / maior as f64 * 400.0).round() as i64;
        linhas.push_str(&format!(
            "  <text x=\"48\" y=\"{}\" fill=\"#cbd5e1\" font-size=\"16\" font-family=\"sans-serif\">{}</text>\n",
            y + 22, rotulo
        ));
        linhas.push_str(&format!(
            "  <rect x=\"330\" y=\"{}\" width=\"{}\" height=\"30\" rx=\"15\" fill=\"{}\"/>\n",
            y, w, cor
        ));
        linhas.push_str(&format!(
            "  <text x=\"{}\" y=\"{}\" fill=\"#f8fafc\" font-size=\"18\" font-weight=\"bold\" font-family=\"sans-serif\">{}</text>\n",
            342 + w, y + 22, valor
        ));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"340\" viewBox=\"0 0 820 340\">\n  <rect width=\"820\" height=\"340\" rx=\"24\" fill=\"#050505\"/>\n  <text x=\"48\" y=\"58\" fill=\"#f8fafc\" font-size=\"26\" font-weight=\"bold\" font-family=\"sans-serif\">ARA 115 · APIs Explicadas</text>\n  <text x=\"48\" y=\"86\" fill=\"#67e8f9\" font-size=\"15\" font-family=\"sans-serif\">status dos 4 cenários da demonstração (1 erro de propósito)</text>\n{}</svg>\n",
        linhas
    )
}
