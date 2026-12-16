//! Servidor HTTP local (só std, só 127.0.0.1:1950) e a página
//! protoboard escura com trilhas verde-placa neon.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use crate::json::{analisar, escapar, Json};
use crate::nucleo::{
    analisar_circuito, codificar_cores, formatar_ohm, rodar_demo, ResumoCircuito,
    AVISO_SEGURANCA,
};
use crate::PORTA;

pub fn resumo_json(d: &ResumoCircuito) -> String {
    let quedas: Vec<String> = d.quedas_serie_v.iter().map(|q| format!("{q:.2}")).collect();
    let avisos: Vec<String> = d
        .avisos
        .iter()
        .map(|a| format!("\"{}\"", escapar(a)))
        .collect();
    format!(
        "{{\"fonte_v\":{:.1},\"serie_ohm\":{:.0},\"corrente_serie_ma\":{:.2},\
         \"quedas_serie_v\":[{}],\"paralelo_ohm\":{:.0},\"divisor_v\":{:.2},\
         \"led\":{{\"resistor_calculado_ohm\":{:.0},\"resistor_comercial_ohm\":{:.0},\
         \"corrente_real_ma\":{:.1},\"potencia_resistor_w\":{:.3}}},\
         \"avisos\":[{}],\"seguranca\":\"{}\"}}",
        d.fonte_v,
        d.serie_ohm,
        d.corrente_serie_ma,
        quedas.join(","),
        d.paralelo_ohm,
        d.divisor_v,
        d.led.resistor_calculado_ohm,
        d.led.resistor_comercial_ohm,
        d.led.corrente_real_ma,
        d.led.potencia_resistor_w,
        avisos.join(","),
        escapar(AVISO_SEGURANCA)
    )
}

/// Interpreta o JSON de circuito (arquivo de exemplo ou corpo da API).
pub fn circuito_do_json(dados: &Json) -> Result<ResumoCircuito, String> {
    let fonte = dados
        .get("fonte_v")
        .and_then(|v| v.numero())
        .ok_or("informe fonte_v (tensão da fonte)")?;
    let serie = dados
        .get("resistores_serie_ohm")
        .and_then(|v| v.lista_numeros())
        .ok_or("informe resistores_serie_ohm como lista de números")?;
    let paralelo = dados
        .get("resistores_paralelo_ohm")
        .and_then(|v| v.lista_numeros())
        .unwrap_or_else(|| vec![1000.0, 1000.0]);
    let divisor = dados.get("divisor_ohm").and_then(|v| v.lista_numeros());
    let (r1, r2) = match divisor.as_deref() {
        Some([a, b]) => (*a, *b),
        _ => (10_000.0, 10_000.0),
    };
    let led = dados.get("led");
    let led_fonte = led
        .and_then(|l| l.get("fonte_v"))
        .and_then(|v| v.numero())
        .unwrap_or(5.0);
    let led_vf = led
        .and_then(|l| l.get("vf_v"))
        .and_then(|v| v.numero())
        .unwrap_or(2.0);
    let led_ma = led
        .and_then(|l| l.get("corrente_ma"))
        .and_then(|v| v.numero())
        .unwrap_or(20.0);
    analisar_circuito(fonte, &serie, &paralelo, (r1, r2), led_fonte, led_vf, led_ma)
}

fn responder(fluxo: &mut std::net::TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn atender(mut fluxo: std::net::TcpStream) {
    let mut buffer = vec![0u8; 65536];
    let lidos = fluxo.read(&mut buffer).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buffer[..lidos]).to_string();
    let primeira = pedido.lines().next().unwrap_or("").to_string();
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let rota = partes.next().unwrap_or("/");
    match (metodo, rota) {
        ("GET", "/") => responder(&mut fluxo, "200 OK", "text/html; charset=utf-8", PAGINA_HTML),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara195\",\"porta\":{PORTA}}}"),
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &resumo_json(&rodar_demo()),
        ),
        ("POST", "/api/calcular") => {
            let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("");
            match analisar(corpo).and_then(|j| circuito_do_json(&j)) {
                Ok(resumo) => responder(
                    &mut fluxo,
                    "200 OK",
                    "application/json; charset=utf-8",
                    &resumo_json(&resumo),
                ),
                Err(e) => responder(
                    &mut fluxo,
                    "400 Bad Request",
                    "application/json; charset=utf-8",
                    &format!("{{\"erro\":\"{}\"}}", escapar(&e)),
                ),
            }
        }
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

pub fn servir() -> std::io::Result<()> {
    let ouvinte = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 195 · Eletrônica do Zero em http://127.0.0.1:{PORTA} (só local, Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            thread::spawn(move || atender(fluxo));
        }
    }
    Ok(())
}

/// Linha de cores do resistor comercial do LED, para a página/README.
pub fn cores_do_led() -> String {
    let d = rodar_demo();
    match codificar_cores(d.led.resistor_comercial_ohm) {
        Ok(faixas) => format!("{} ({})", formatar_ohm(d.led.resistor_comercial_ohm), faixas.join(" · ")),
        Err(_) => formatar_ohm(d.led.resistor_comercial_ohm),
    }
}

pub const PAGINA_HTML: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 195 · Eletrônica do Zero</title>
<style>
:root{--fundo:#04150a;--vidro:rgba(6,40,22,.6);--borda:rgba(74,222,128,.32);
--texto:#ecfdf5;--muted:#86efac;--verde:#22c55e;--lima:#a3e635;--ambar:#facc15;--vermelho:#f87171}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;color:var(--texto);
background:radial-gradient(860px 480px at 88% -10%,#14532d 0,transparent 60%),
radial-gradient(640px 420px at -10% 112%,#052e16 0,transparent 55%),var(--fundo);min-height:100vh}
main{max-width:1120px;margin:0 auto;padding:28px 20px 48px}
nav{display:flex;gap:8px;flex-wrap:wrap;margin-bottom:20px}
.pilula{padding:7px 16px;border-radius:999px;border:1px solid var(--borda);
background:var(--vidro);color:var(--muted);font-size:14px}
.pilula.ativa{background:linear-gradient(135deg,#16a34a,#4ade80);color:#04150a;font-weight:700;border-color:transparent}
h1{font-size:40px;margin:0 0 4px}h1 .n{color:var(--verde)}
.sub{color:var(--muted);margin:0 0 24px;font-size:17px}
.grade{display:grid;grid-template-columns:1fr 340px;gap:22px}
@media(max-width:880px){.grade{grid-template-columns:1fr}}
.cartao{background:var(--vidro);border:1px solid var(--borda);border-radius:24px;
padding:20px;backdrop-filter:blur(14px);box-shadow:0 18px 50px rgba(0,0,0,.45)}
.protoboard{position:relative;border-radius:18px;border:1px solid var(--borda);
background:
 radial-gradient(circle,rgba(74,222,128,.5) 2.2px,transparent 2.6px) 0 0/26px 26px,
 linear-gradient(rgba(20,83,45,.35),rgba(5,46,22,.6));
min-height:300px;padding:22px;overflow:hidden}
.trilha{position:absolute;height:5px;border-radius:3px;background:linear-gradient(90deg,var(--verde),var(--lima));
box-shadow:0 0 12px rgba(74,222,128,.7)}
.componente{position:absolute;background:rgba(4,21,10,.88);border:1.5px solid var(--verde);
border-radius:14px;padding:10px 14px;font-weight:700;text-align:center}
.componente small{display:block;color:var(--muted);font-weight:400}
.faixas{display:flex;gap:4px;justify-content:center;margin-top:6px}
.faixa{width:9px;height:22px;border-radius:3px}
.numeros{display:grid;grid-template-columns:repeat(3,1fr);gap:14px;margin-bottom:14px}
.num{background:rgba(4,21,10,.65);border:1px solid var(--borda);border-radius:18px;padding:14px}
.num b{display:block;font-size:30px;line-height:1.05;color:var(--verde)}
.num span{color:var(--muted);font-size:13px}
label{display:block;color:var(--muted);font-size:14px;margin:14px 0 6px}
input[type=range]{width:100%;accent-color:var(--verde)}
.valor{color:var(--texto);font-weight:700}
button{padding:11px 20px;border-radius:999px;border:1px solid var(--borda);cursor:pointer;
background:rgba(6,40,22,.85);color:var(--texto);font-size:15px;font-weight:700;margin-top:16px}
button.primario{background:linear-gradient(135deg,#16a34a,#4ade80);color:#04150a;border-color:transparent;
box-shadow:0 8px 26px rgba(34,197,94,.4)}
#mensagem{color:var(--muted);min-height:22px}
.aviso{border:1px solid rgba(250,204,21,.5);background:rgba(66,48,4,.45);border-radius:16px;
padding:14px 16px;color:#fef9c3;font-size:14px;margin-top:18px}
h2{margin:0 0 6px;font-size:19px}
</style></head><body><main>
<nav><span class="pilula ativa">Protoboard</span><span class="pilula">Lei de Ohm</span>
<span class="pilula">LED</span><span class="pilula">127.0.0.1:1950 · só local</span></nav>
<h1>ARA <span class="n">195</span> · Eletrônica do Zero</h1>
<p class="sub">Componentes, circuitos e prototipagem — calcule antes de espetar na protoboard.</p>
<div class="grade">
<section>
<div class="numeros">
<div class="num"><b id="corrente">–</b><span>corrente da série</span></div>
<div class="num"><b id="divisor">–</b><span>saída do divisor</span></div>
<div class="num"><b id="led">–</b><span>resistor do LED</span></div></div>
<div class="cartao"><div class="protoboard" id="placa">
<div class="trilha" style="left:6%;right:6%;top:64px"></div>
<div class="trilha" style="left:6%;right:6%;top:196px"></div>
<div class="componente" style="left:5%;top:34px">9 V<small>fonte</small></div>
<div class="componente" style="left:30%;top:34px">220 Ω<small id="queda1">queda –</small>
<div class="faixas"><span class="faixa" style="background:#dc2626"></span><span class="faixa" style="background:#dc2626"></span><span class="faixa" style="background:#92400e"></span><span class="faixa" style="background:#eab308"></span></div></div>
<div class="componente" style="left:58%;top:34px">330 Ω<small id="queda2">queda –</small>
<div class="faixas"><span class="faixa" style="background:#f97316"></span><span class="faixa" style="background:#f97316"></span><span class="faixa" style="background:#92400e"></span><span class="faixa" style="background:#eab308"></span></div></div>
<div class="componente" style="left:30%;top:166px">1 kΩ ∥ 1 kΩ<small id="paralelo">equivale a –</small></div>
<div class="componente" style="left:62%;top:166px">LED<small id="led-info">Vf 2 V · 20 mA</small></div>
</div>
<p id="mensagem">Carregando a demonstração…</p></div>
<div class="aviso"><strong>⚠ Segurança elétrica:</strong> trabalhe só com baixa tensão
(pilhas, bateria, USB até 12 V). Nunca ligue protótipos direto na tomada (127/220 V):
risco de choque, incêndio e dano. Confira polaridade e corrente antes de energizar;
se algo esquentar, desligue.</div>
</section>
<aside><section class="cartao"><h2>Seu circuito</h2>
<label>Tensão da fonte (V) <span class="valor" id="v-fonte">9</span>
<input type="range" id="fonte" min="3" max="12" step="0.5" value="9"></label>
<label>Resistor 1 da série (Ω) <span class="valor" id="v-r1">220</span>
<input type="range" id="r1" min="47" max="1000" step="1" value="220"></label>
<label>Resistor 2 da série (Ω) <span class="valor" id="v-r2">330</span>
<input type="range" id="r2" min="47" max="1000" step="1" value="330"></label>
<label>Corrente do LED (mA) <span class="valor" id="v-ma">20</span>
<input type="range" id="ma" min="2" max="30" step="1" value="20"></label>
<button class="primario" id="calcular">Calcular</button>
<button id="demo">Voltar à demo</button>
<p style="color:var(--muted);font-size:14px">O resistor do LED sai na série comercial E12,
sempre arredondado para cima: proteger o LED vem antes da conta exata.</p>
</section></aside></div>
<script>
const $=id=>document.getElementById(id);
for(const[id,rotulo]of[['fonte','v-fonte'],['r1','v-r1'],['r2','v-r2'],['ma','v-ma']])
  $(id).addEventListener('input',e=>{$(rotulo).textContent=e.target.value});
function mostrar(d){
$('corrente').textContent=d.corrente_serie_ma.toFixed(1)+' mA';
$('divisor').textContent=d.divisor_v.toFixed(2)+' V';
$('led').textContent=d.led.resistor_comercial_ohm.toFixed(0)+' Ω';
$('queda1').textContent='queda '+d.quedas_serie_v[0].toFixed(1)+' V';
$('queda2').textContent='queda '+d.quedas_serie_v[1].toFixed(1)+' V';
$('paralelo').textContent='equivale a '+d.paralelo_ohm.toFixed(0)+' Ω';
$('led-info').textContent='corrente real '+d.led.corrente_real_ma.toFixed(1)+' mA';
$('mensagem').textContent='Série de '+d.serie_ohm.toFixed(0)+' Ω · '+d.avisos.join(' ')}
async function carregarDemo(){mostrar(await (await fetch('/api/demo')).json())}
$('demo').onclick=carregarDemo;
$('calcular').onclick=async()=>{
const r=await fetch('/api/calcular',{method:'POST',headers:{'Content-Type':'application/json'},
body:JSON.stringify({fonte_v:Number($('fonte').value),
resistores_serie_ohm:[Number($('r1').value),Number($('r2').value)],
resistores_paralelo_ohm:[1000,1000],divisor_ohm:[10000,10000],
led:{fonte_v:5,vf_v:2,corrente_ma:Number($('ma').value)}})});
const d=await r.json();
if(d.erro){$('mensagem').textContent=d.erro;return}
mostrar(d)};
carregarDemo();
</script></main></body></html>
"##;
