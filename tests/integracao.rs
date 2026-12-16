use ara195::grafico::gerar_grafico_svg;
use ara195::json::{analisar, Json};
use ara195::nucleo::{
    codificar_cores, corrente_a, decodificar_cores, divisor_v, paralelo_ohm,
    resistor_para_led, rodar_demo, serie_ohm, valor_comercial_e12,
};
use ara195::web::{circuito_do_json, resumo_json, PAGINA_HTML};

fn perto(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn lei_de_ohm_serie_e_paralelo() {
    assert!(perto(corrente_a(9.0, 550.0).unwrap(), 9.0 / 550.0));
    assert!(perto(serie_ohm(&[220.0, 330.0]).unwrap(), 550.0));
    assert!(perto(paralelo_ohm(&[1000.0, 1000.0]).unwrap(), 500.0));
    assert!(perto(paralelo_ohm(&[100.0, 100.0, 100.0]).unwrap(), 100.0 / 3.0));
    assert!(serie_ohm(&[]).is_err());
    assert!(paralelo_ohm(&[0.0]).is_err());
    assert!(corrente_a(9.0, -10.0).is_err());
}

#[test]
fn divisor_de_tensao() {
    assert!(perto(divisor_v(9.0, 10_000.0, 10_000.0).unwrap(), 4.5));
    assert!(perto(divisor_v(5.0, 1_000.0, 2_000.0).unwrap(), 5.0 * 2.0 / 3.0));
    assert!(divisor_v(9.0, 0.0, 10.0).is_err());
}

#[test]
fn resistor_do_led_arredonda_para_cima() {
    let led = resistor_para_led(5.0, 2.0, 20.0).unwrap();
    assert!(perto(led.resistor_calculado_ohm, 150.0));
    assert!(perto(led.resistor_comercial_ohm, 150.0));
    assert!(perto(led.corrente_real_ma, 20.0));
    // 160 Ω calculados viram 180 Ω comerciais, nunca 150 (protegeria menos).
    assert!(perto(valor_comercial_e12(160.0), 180.0));
    assert!(perto(valor_comercial_e12(151.0), 180.0));
    assert!(perto(valor_comercial_e12(9_900.0), 10_000.0));
    assert!(resistor_para_led(3.0, 3.3, 20.0).is_err());
}

#[test]
fn codigo_de_cores_ida_e_volta() {
    let (ohm, tol) = decodificar_cores(&["vermelho", "vermelho", "marrom", "dourado"]).unwrap();
    assert!(perto(ohm, 220.0));
    assert!(perto(tol, 5.0));
    let (ohm, _) = decodificar_cores(&["amarelo", "violeta", "vermelho", "prateado"]).unwrap();
    assert!(perto(ohm, 4700.0));
    assert_eq!(
        codificar_cores(220.0).unwrap(),
        ["vermelho", "vermelho", "marrom", "dourado"]
    );
    assert!(decodificar_cores(&["rosa", "rosa", "rosa", "rosa"]).is_err());
    assert!(decodificar_cores(&["vermelho"]).is_err());
}

#[test]
fn demo_deterministica_e_coerente() {
    let d1 = rodar_demo();
    let d2 = rodar_demo();
    assert_eq!(d1, d2);
    assert!(perto(d1.serie_ohm, 550.0));
    // As quedas somam a tensão da fonte (lei de Kirchhoff).
    let soma: f64 = d1.quedas_serie_v.iter().sum();
    assert!((soma - 9.0).abs() < 1e-9);
    assert!(perto(d1.divisor_v, 4.5));
    assert_eq!(gerar_grafico_svg(), gerar_grafico_svg());
}

#[test]
fn json_do_circuito_e_resumo() {
    let dados = analisar(
        r#"{"fonte_v":9,"resistores_serie_ohm":[220,330],
            "resistores_paralelo_ohm":[1000,1000],"divisor_ohm":[10000,10000],
            "led":{"fonte_v":5,"vf_v":2,"corrente_ma":20}}"#,
    )
    .unwrap();
    let resumo = circuito_do_json(&dados).unwrap();
    assert_eq!(resumo, rodar_demo());
    let json = resumo_json(&resumo);
    let relido = analisar(&json).unwrap();
    assert!(matches!(relido.get("serie_ohm"), Some(Json::Numero(n)) if perto(*n, 550.0)));
    assert!(relido.get("seguranca").and_then(|v| v.texto()).is_some());
    assert!(analisar("{quebrado").is_err());
    assert!(circuito_do_json(&analisar("{}").unwrap()).is_err());
}

#[test]
fn pagina_traz_protoboard_e_seguranca() {
    assert!(PAGINA_HTML.contains("Eletrônica do Zero"));
    assert!(PAGINA_HTML.contains("protoboard"));
    assert!(PAGINA_HTML.contains("Segurança elétrica"));
    assert!(PAGINA_HTML.contains("127.0.0.1:1950"));
}

#[test]
fn servidor_responde_health_demo_e_post() {
    use std::io::{Read, Write};
    std::thread::spawn(|| {
        let _ = ara195::web::servir();
    });
    // Espera o servidor subir (porta fixa 1950, só local).
    let mut pronto = false;
    for _ in 0..50 {
        if std::net::TcpStream::connect(("127.0.0.1", ara195::PORTA)).is_ok() {
            pronto = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(pronto, "servidor não subiu");

    let pedir = |pedido: &str| -> String {
        let mut fluxo = std::net::TcpStream::connect(("127.0.0.1", ara195::PORTA)).unwrap();
        fluxo.write_all(pedido.as_bytes()).unwrap();
        let mut resposta = String::new();
        fluxo.read_to_string(&mut resposta).unwrap();
        resposta
    };
    let health = pedir("GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara195\""), "{health}");
    let demo = pedir("GET /api/demo HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(demo.contains("\"serie_ohm\":550"), "{demo}");
    let corpo = r#"{"fonte_v":9,"resistores_serie_ohm":[220,330]}"#;
    let post = pedir(&format!(
        "POST /api/calcular HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{corpo}",
        corpo.len()
    ));
    assert!(post.contains("200 OK"), "{post}");
    let pagina = pedir("GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(pagina.contains("Eletrônica do Zero"));
}
