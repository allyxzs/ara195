//! Gráfico SVG determinístico: onde a tensão da fonte "mora"
//! em cada parte do circuito da demonstração.

use crate::nucleo::rodar_demo;

pub fn gerar_grafico_svg() -> String {
    let d = rodar_demo();
    let barras: Vec<(&str, f64, &str)> = vec![
        ("220 Ω (série)", d.quedas_serie_v[0], "#22c55e"),
        ("330 Ω (série)", d.quedas_serie_v[1], "#4ade80"),
        ("divisor 10k/10k", d.divisor_v, "#a3e635"),
        ("LED (Vf)", 2.0, "#facc15"),
        ("resistor do LED", 3.0, "#16a34a"),
    ];
    let max = barras.iter().map(|b| b.1).fold(1.0, f64::max);
    let (larg, alt, margem) = (820, 420, 70);
    let area_a = alt - 140;
    let base = 90 + area_a;
    let passo = (larg - margem - 30) / barras.len() as i32;
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{larg}\" height=\"{alt}\" viewBox=\"0 0 {larg} {alt}\">\n"
    ));
    s.push_str(&format!("<rect width=\"{larg}\" height=\"{alt}\" fill=\"#04150a\"/>\n"));
    s.push_str(&format!(
        "<text x=\"{margem}\" y=\"48\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"bold\" fill=\"#ecfdf5\">Queda de tensão em cada componente</text>\n"
    ));
    s.push_str(&format!(
        "<text x=\"{margem}\" y=\"74\" font-family=\"sans-serif\" font-size=\"14\" fill=\"#86efac\">ARA 195 · Eletrônica do Zero — fonte de {:.0} V, série de {:.0} Ω a {:.1} mA</text>\n",
        d.fonte_v, d.serie_ohm, d.corrente_serie_ma
    ));
    for (i, (rotulo, valor, cor)) in barras.iter().enumerate() {
        let h = ((valor * area_a as f64 / max) as i32).max(4);
        let x = margem + i as i32 * passo + 16;
        let larg_barra = passo - 32;
        s.push_str(&format!(
            "<rect x=\"{x}\" y=\"{}\" width=\"{larg_barra}\" height=\"{h}\" rx=\"10\" fill=\"{cor}\"/>\n",
            base - h
        ));
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"18\" font-weight=\"bold\" fill=\"#ecfdf5\">{valor:.1} V</text>\n",
            x + larg_barra / 2,
            base - h - 10
        ));
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"14\" fill=\"#ecfdf5\">{rotulo}</text>\n",
            x + larg_barra / 2,
            base + 26
        ));
    }
    s.push_str(&format!(
        "<line x1=\"{margem}\" y1=\"{base}\" x2=\"{}\" y2=\"{base}\" stroke=\"#166534\" stroke-width=\"2\"/>\n",
        larg - 30
    ));
    s.push_str("</svg>\n");
    s
}
