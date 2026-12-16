//! CLI do ARA 195 Eletrônica do Zero.

use std::process::ExitCode;

use ara195::grafico::gerar_grafico_svg;
use ara195::json::analisar;
use ara195::nucleo::{
    decodificar_cores, formatar_ohm, rodar_demo, ResumoCircuito, AVISO_SEGURANCA,
};
use ara195::web::{circuito_do_json, servir};
use ara195::VERSAO;

fn imprimir_resumo(titulo: &str, d: &ResumoCircuito) {
    println!("{titulo}");
    println!(
        "  série: {} · corrente {:.2} mA (lei de Ohm: I = V/R)",
        formatar_ohm(d.serie_ohm),
        d.corrente_serie_ma
    );
    let quedas: Vec<String> = d.quedas_serie_v.iter().map(|q| format!("{q:.1} V")).collect();
    println!("  quedas de tensão na série: {}", quedas.join(" + "));
    println!("  paralelo equivale a {}", formatar_ohm(d.paralelo_ohm));
    println!("  divisor de tensão: saída de {:.2} V", d.divisor_v);
    println!(
        "  LED: resistor calculado {:.0} Ω → comercial E12 {} · corrente real {:.1} mA · dissipa {:.3} W",
        d.led.resistor_calculado_ohm,
        formatar_ohm(d.led.resistor_comercial_ohm),
        d.led.corrente_real_ma,
        d.led.potencia_resistor_w
    );
    for aviso in &d.avisos {
        println!("  aviso: {aviso}");
    }
    println!("  {AVISO_SEGURANCA}");
}

fn uso() {
    println!(
        "ARA 195 — Eletrônica do Zero (componentes, circuitos e prototipagem)\n\n\
         Uso:\n  \
         ara195 demo                      demonstração determinística offline\n  \
         ara195 calcular <arquivo.json>   analisa o circuito do arquivo\n  \
         ara195 cores <4 cores>           decodifica o código de cores (ex.: vermelho vermelho marrom dourado)\n  \
         ara195 grafico [saida.svg]       gráfico de quedas de tensão\n  \
         ara195 serve                     página local em http://127.0.0.1:1950\n  \
         ara195 --version"
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("ajuda");
    let resultado: Result<(), String> = (|| {
        match comando {
            "ajuda" | "--help" => uso(),
            "--version" | "version" => println!("ara195 {VERSAO}"),
            "demo" => imprimir_resumo(
                "ARA 195 · Eletrônica do Zero — demonstração (referência 2026-12-16)",
                &rodar_demo(),
            ),
            "calcular" => {
                let caminho = args.get(1).ok_or("uso: ara195 calcular <arquivo.json>")?;
                let conteudo = std::fs::read_to_string(caminho)
                    .map_err(|e| format!("não consegui ler {caminho}: {e}"))?;
                let dados = analisar(&conteudo)?;
                let resumo = circuito_do_json(&dados)?;
                imprimir_resumo("Circuito do arquivo:", &resumo);
            }
            "cores" => {
                let faixas: Vec<&str> = args.iter().skip(1).map(|s| s.as_str()).collect();
                let (ohm, tolerancia) = decodificar_cores(&faixas)?;
                println!(
                    "{} ±{:.0}% (entre {} e {})",
                    formatar_ohm(ohm),
                    tolerancia,
                    formatar_ohm(ohm * (1.0 - tolerancia / 100.0)),
                    formatar_ohm(ohm * (1.0 + tolerancia / 100.0))
                );
            }
            "grafico" => {
                let saida = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
                std::fs::write(saida, gerar_grafico_svg())
                    .map_err(|e| format!("não consegui escrever {saida}: {e}"))?;
                println!("gráfico escrito em {saida}");
            }
            "serve" => servir().map_err(|e| e.to_string())?,
            outro => {
                uso();
                return Err(format!("comando desconhecido: {outro}"));
            }
        }
        Ok(())
    })();
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
