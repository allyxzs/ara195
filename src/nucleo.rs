//! Núcleo do ARA 195 Eletrônica do Zero: lei de Ohm, resistores em
//! série/paralelo, divisor de tensão, resistor para LED (série E12),
//! código de cores e avisos de segurança para prototipagem em baixa
//! tensão. Cálculo educacional — não substitui projeto profissional.

pub const AVISO_SEGURANCA: &str = "Segurança: trabalhe só com baixa tensão (pilhas, bateria, USB até 12 V). \
Nunca ligue protótipos direto na tomada (127/220 V): risco de choque, incêndio e dano. \
Confira polaridade e corrente antes de energizar; se algo esquentar, desligue.";

fn validar_positivo(nome: &str, v: f64) -> Result<f64, String> {
    if v.is_finite() && v > 0.0 {
        Ok(v)
    } else {
        Err(format!("{nome} precisa ser um número positivo"))
    }
}

/// Lei de Ohm: corrente (A) = tensão (V) / resistência (Ω).
pub fn corrente_a(tensao_v: f64, resistencia_ohm: f64) -> Result<f64, String> {
    validar_positivo("resistência", resistencia_ohm)?;
    Ok(tensao_v / resistencia_ohm)
}

/// Potência dissipada (W) = V × I.
pub fn potencia_w(tensao_v: f64, corrente_a: f64) -> f64 {
    tensao_v * corrente_a
}

pub fn serie_ohm(resistores: &[f64]) -> Result<f64, String> {
    if resistores.is_empty() {
        return Err("informe ao menos um resistor".to_string());
    }
    let mut total = 0.0;
    for r in resistores {
        total += validar_positivo("resistor", *r)?;
    }
    Ok(total)
}

pub fn paralelo_ohm(resistores: &[f64]) -> Result<f64, String> {
    if resistores.is_empty() {
        return Err("informe ao menos um resistor".to_string());
    }
    let mut inverso = 0.0;
    for r in resistores {
        inverso += 1.0 / validar_positivo("resistor", *r)?;
    }
    Ok(1.0 / inverso)
}

/// Divisor de tensão: Vout = Vin × R2 / (R1 + R2).
pub fn divisor_v(vin: f64, r1_ohm: f64, r2_ohm: f64) -> Result<f64, String> {
    validar_positivo("R1", r1_ohm)?;
    validar_positivo("R2", r2_ohm)?;
    Ok(vin * r2_ohm / (r1_ohm + r2_ohm))
}

/// Série comercial E12 (valores que você acha na loja).
pub const SERIE_E12: [f64; 12] = [
    1.0, 1.2, 1.5, 1.8, 2.2, 2.7, 3.3, 3.9, 4.7, 5.6, 6.8, 8.2,
];

/// Menor valor E12 maior ou igual ao calculado (nunca abaixo: protege o LED).
pub fn valor_comercial_e12(calculado_ohm: f64) -> f64 {
    let mut decada = 1.0;
    while calculado_ohm > 8.2 * decada {
        decada *= 10.0;
    }
    while calculado_ohm <= decada / 10.0 {
        decada /= 10.0;
    }
    for base in SERIE_E12 {
        if base * decada >= calculado_ohm {
            return base * decada;
        }
    }
    10.0 * decada
}

#[derive(Debug, Clone, PartialEq)]
pub struct CalculoLed {
    pub resistor_calculado_ohm: f64,
    pub resistor_comercial_ohm: f64,
    pub corrente_real_ma: f64,
    pub potencia_resistor_w: f64,
}

/// Resistor em série para acender um LED sem queimá-lo.
pub fn resistor_para_led(
    fonte_v: f64,
    vf_led_v: f64,
    corrente_ma: f64,
) -> Result<CalculoLed, String> {
    validar_positivo("tensão da fonte", fonte_v)?;
    validar_positivo("corrente do LED", corrente_ma)?;
    if vf_led_v < 0.0 || vf_led_v >= fonte_v {
        return Err("a tensão do LED (Vf) precisa ser menor que a da fonte".to_string());
    }
    let calculado = (fonte_v - vf_led_v) / (corrente_ma / 1000.0);
    let comercial = valor_comercial_e12(calculado);
    let corrente_real = (fonte_v - vf_led_v) / comercial;
    Ok(CalculoLed {
        resistor_calculado_ohm: calculado,
        resistor_comercial_ohm: comercial,
        corrente_real_ma: corrente_real * 1000.0,
        potencia_resistor_w: (fonte_v - vf_led_v) * corrente_real,
    })
}

const CORES_DIGITO: [(&str, u32); 10] = [
    ("preto", 0),
    ("marrom", 1),
    ("vermelho", 2),
    ("laranja", 3),
    ("amarelo", 4),
    ("verde", 5),
    ("azul", 6),
    ("violeta", 7),
    ("cinza", 8),
    ("branco", 9),
];

fn digito_da_cor(cor: &str) -> Option<u32> {
    let normalizada = cor.trim().to_lowercase();
    CORES_DIGITO
        .iter()
        .find(|(nome, _)| *nome == normalizada)
        .map(|(_, d)| *d)
}

/// Código de cores de 4 faixas: dígito, dígito, multiplicador, tolerância.
pub fn decodificar_cores(faixas: &[&str]) -> Result<(f64, f64), String> {
    if faixas.len() != 4 {
        return Err("informe 4 faixas: ex. vermelho vermelho marrom dourado".to_string());
    }
    let d1 = digito_da_cor(faixas[0]).ok_or_else(|| format!("cor desconhecida: {}", faixas[0]))?;
    let d2 = digito_da_cor(faixas[1]).ok_or_else(|| format!("cor desconhecida: {}", faixas[1]))?;
    let multiplicador = match faixas[2].trim().to_lowercase().as_str() {
        "dourado" => 0.1,
        "prateado" => 0.01,
        outra => 10f64.powi(
            digito_da_cor(outra).ok_or_else(|| format!("cor desconhecida: {outra}"))? as i32,
        ),
    };
    let tolerancia = match faixas[3].trim().to_lowercase().as_str() {
        "dourado" => 5.0,
        "prateado" => 10.0,
        "marrom" => 1.0,
        "vermelho" => 2.0,
        outra => return Err(format!("tolerância desconhecida: {outra}")),
    };
    Ok(((d1 * 10 + d2) as f64 * multiplicador, tolerancia))
}

/// Faixas de cores (4) para um valor comercial, tolerância dourada ±5%.
pub fn codificar_cores(ohm: f64) -> Result<[&'static str; 4], String> {
    validar_positivo("resistência", ohm)?;
    let mut valor = ohm;
    let mut expoente = 0i32;
    while valor >= 100.0 {
        valor /= 10.0;
        expoente += 1;
    }
    while valor < 10.0 {
        valor *= 10.0;
        expoente -= 1;
    }
    let dois_digitos = valor.round() as u32;
    if expoente < 0 || expoente > 9 || dois_digitos > 99 {
        return Err("valor fora da faixa do código de 4 faixas".to_string());
    }
    let nome = |d: u32| CORES_DIGITO[d as usize].0;
    Ok([
        nome(dois_digitos / 10),
        nome(dois_digitos % 10),
        nome(expoente as u32),
        "dourado",
    ])
}

pub fn formatar_ohm(ohm: f64) -> String {
    if ohm >= 1_000_000.0 {
        format!("{:.2} MΩ", ohm / 1_000_000.0)
    } else if ohm >= 1_000.0 {
        format!("{:.2} kΩ", ohm / 1_000.0)
    } else {
        format!("{:.0} Ω", ohm)
    }
}

/// Avisos honestos conforme tensão, corrente e potência do circuito.
pub fn avisos(fonte_v: f64, corrente_total_a: f64, maior_potencia_resistor_w: f64) -> Vec<String> {
    let mut lista = Vec::new();
    if fonte_v > 24.0 {
        lista.push(format!(
            "Fonte de {fonte_v:.0} V já não é 'baixa tensão' de bancada iniciante: redobre o cuidado."
        ));
    }
    if corrente_total_a > 1.0 {
        lista.push(format!(
            "Corrente total de {:.2} A: confira se a fonte e os fios aguentam sem esquentar.",
            corrente_total_a
        ));
    }
    if maior_potencia_resistor_w > 0.25 {
        lista.push(format!(
            "Um resistor dissipa {:.2} W, acima dos 0,25 W do resistor comum: use um de maior potência.",
            maior_potencia_resistor_w
        ));
    }
    if lista.is_empty() {
        lista.push("Dentro do esperado para prototipagem em baixa tensão.".to_string());
    }
    lista
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResumoCircuito {
    pub fonte_v: f64,
    pub serie_ohm: f64,
    pub corrente_serie_ma: f64,
    pub quedas_serie_v: Vec<f64>,
    pub paralelo_ohm: f64,
    pub divisor_v: f64,
    pub led: CalculoLed,
    pub avisos: Vec<String>,
}

/// O circuito da demonstração / do arquivo de exemplo.
pub fn analisar_circuito(
    fonte_v: f64,
    resistores_serie: &[f64],
    resistores_paralelo: &[f64],
    divisor: (f64, f64),
    led_fonte_v: f64,
    led_vf_v: f64,
    led_corrente_ma: f64,
) -> Result<ResumoCircuito, String> {
    validar_positivo("tensão da fonte", fonte_v)?;
    let serie = serie_ohm(resistores_serie)?;
    let corrente = corrente_a(fonte_v, serie)?;
    let quedas: Vec<f64> = resistores_serie.iter().map(|r| corrente * r).collect();
    let maior_potencia = resistores_serie
        .iter()
        .map(|r| corrente * corrente * r)
        .fold(0.0, f64::max);
    Ok(ResumoCircuito {
        fonte_v,
        serie_ohm: serie,
        corrente_serie_ma: corrente * 1000.0,
        quedas_serie_v: quedas,
        paralelo_ohm: paralelo_ohm(resistores_paralelo)?,
        divisor_v: divisor_v(fonte_v, divisor.0, divisor.1)?,
        led: resistor_para_led(led_fonte_v, led_vf_v, led_corrente_ma)?,
        avisos: avisos(fonte_v, corrente, maior_potencia),
    })
}

/// Demonstração determinística (referência 2026-12-16).
pub fn rodar_demo() -> ResumoCircuito {
    analisar_circuito(9.0, &[220.0, 330.0], &[1000.0, 1000.0], (10_000.0, 10_000.0),
                      5.0, 2.0, 20.0)
        .expect("circuito da demo é válido")
}
