//! Local HTTP server: 127.0.0.1 only, std::net, zero crates.
use crate::nucleo::{demo_input, parse_input, plan_sauce, result_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 19670;

// Trilingual page (EN default, PT/ES selector, localStorage).
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>French Mother Sauces Notebook · ara1967</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 500px at 85% -10%,#facc1533,transparent),#0b0f17;color:#e8edf5;min-height:100vh}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between;padding:22px clamp(16px,4vw,44px) 6px}
h1{font-size:clamp(26px,4.4vw,42px);margin:0;letter-spacing:-.02em}h1 .num{color:#facc15}
.sub{color:#9fb0c7;margin:6px 0 0;font-size:clamp(14px,2vw,17px)}
.langs{display:flex;gap:6px;background:#141d2d;border:1px solid #26344c;border-radius:999px;padding:5px}
.langs button{border:0;background:transparent;color:#9fb0c7;padding:7px 15px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#facc15;color:#0b0f17}
main{padding:18px clamp(16px,4vw,44px) 34px;max-width:1180px;margin:0 auto}
.card{background:linear-gradient(160deg,#16202f,#101826);border:1px solid #26344c;border-radius:22px;padding:22px;box-shadow:0 18px 44px #0008;backdrop-filter:blur(6px)}
.hero{text-align:center}.hero svg{max-width:100%;height:auto}.hero p{color:#facc15;font-weight:700;margin:8px 0 0}
.form{display:grid;grid-template-columns:1fr 1fr;gap:14px;margin-top:4px}
label{display:flex;flex-direction:column;gap:7px;font-size:13px;font-weight:700;color:#9fb0c7;text-transform:uppercase;letter-spacing:.06em}
input,select{background:#0d1420;border:1px solid #2b3c58;color:#e8edf5;border-radius:13px;padding:12px 13px;font-size:16px;width:100%}
.actions{display:flex;flex-wrap:wrap;gap:11px;margin-top:18px}
button.go{background:#facc15;color:#0b0f17;border:0;border-radius:999px;padding:13px 26px;font-size:16px;font-weight:800;cursor:pointer}
button.ghost{background:transparent;color:#facc15;border:1.5px solid #facc15;border-radius:999px;padding:12px 22px;font-size:15px;font-weight:700;cursor:pointer}
.note{margin-top:16px;background:#facc1514;border:1px solid #facc1555;border-radius:14px;padding:12px 15px;color:#d7e1ef;font-size:14px}
h2{margin:0 0 14px;font-size:20px}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(158px,1fr));gap:12px}
.stat{background:#0d1420;border:1px solid #26344c;border-radius:16px;padding:14px}.stat b{display:block;font-size:26px;color:#facc15;word-break:break-word}
.stat span{font-size:12px;color:#9fb0c7;text-transform:uppercase;letter-spacing:.06em;font-weight:700}
.warn{grid-column:1/-1;background:#2a1a12;border:1px solid #b4530955;border-radius:14px;padding:12px 15px;color:#fcd9b8}
footer{padding:0 clamp(16px,4vw,44px) 26px;color:#7286a0;font-size:13px;text-align:center}
.wrap{display:grid;grid-template-columns:1fr;gap:18px}.hero svg{width:min(560px,100%);height:auto}.form{grid-template-columns:repeat(3,1fr)}@media(max-width:640px){.form{grid-template-columns:1fr}}
</style></head><body>
<header><div><h1><span class="num">ara1967</span> <span id="t-title"></span></h1><p class="sub" id="t-subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<main><div class="wrap">
<section class="card hero"><svg viewBox="0 0 320 200" width="320" height="200" role="img" aria-label="hero"><path d="M160 58 V84 M52 84 H268 M52 84 V104 M106 84 V104 M160 84 V104 M214 84 V104 M268 84 V104" fill="none" stroke="#facc15" stroke-width="3" opacity="0.65"/><line x1="160" y1="16" x2="181" y2="-22" stroke="#9fb0c7" stroke-width="5" stroke-linecap="round"/><circle cx="160" cy="40" r="24" fill="#1b2637" stroke="#facc15" stroke-width="3"/><circle cx="160" cy="40" r="18" fill="#facc15" opacity="0.85"/><line x1="52" y1="110" x2="79" y2="62" stroke="#9fb0c7" stroke-width="5" stroke-linecap="round"/><circle cx="52" cy="140" r="30" fill="#1b2637" stroke="#f8fafc" stroke-width="3"/><circle cx="52" cy="140" r="24" fill="#f8fafc" opacity="0.85"/><line x1="106" y1="110" x2="133" y2="62" stroke="#9fb0c7" stroke-width="5" stroke-linecap="round"/><circle cx="106" cy="140" r="30" fill="#1b2637" stroke="#fde68a" stroke-width="3"/><circle cx="106" cy="140" r="24" fill="#fde68a" opacity="0.85"/><line x1="160" y1="110" x2="187" y2="62" stroke="#9fb0c7" stroke-width="5" stroke-linecap="round"/><circle cx="160" cy="140" r="30" fill="#1b2637" stroke="#b45309" stroke-width="3"/><circle cx="160" cy="140" r="24" fill="#b45309" opacity="0.85"/><line x1="214" y1="110" x2="241" y2="62" stroke="#9fb0c7" stroke-width="5" stroke-linecap="round"/><circle cx="214" cy="140" r="30" fill="#1b2637" stroke="#fbbf24" stroke-width="3"/><circle cx="214" cy="140" r="24" fill="#fbbf24" opacity="0.85"/><line x1="268" y1="110" x2="295" y2="62" stroke="#9fb0c7" stroke-width="5" stroke-linecap="round"/><circle cx="268" cy="140" r="30" fill="#1b2637" stroke="#ef4444" stroke-width="3"/><circle cx="268" cy="140" r="24" fill="#ef4444" opacity="0.85"/></svg><p id="t-hero"></p><div class="note" id="t-note"></div></section>
<section class="card"><form class="form" id="form"></form>
<div class="actions"><button class="go" id="run"></button><button class="ghost" id="demo"></button></div></section>
</div>
<section class="card" style="margin-top:22px"><h2 id="t-result"></h2><div class="grid" id="out"></div></section>
</main><footer id="t-footer"></footer>
<script>
var I18N={"en": {"title": "French Mother Sauces Notebook", "subtitle": "The five mother sauces and their derivatives, scaled to your pan", "hero": "The ladle family tree, five mothers below", "run": "Open the notebook", "demo": "Load demo", "result": "Sauce plan", "note": "Whisk the roux, add liquid gradually, and strain for silk.", "footer": "Local and private · 127.0.0.1 only · zero dependencies", "f_sauce": "Mother sauce", "f_volume_ml": "Volume (ml)", "f_richness": "Richness", "opt_light": "Light", "opt_classic": "Classic", "opt_rich": "Rich", "r_sauce": "Sauce", "r_volume_ml": "Volume (ml)", "r_base": "Base", "r_roux": "Roux", "r_ingredients": "Ingredients", "r_simmer_min": "Simmer (min)", "r_derivatives": "Derivatives", "r_warnings": "Warnings", "w_skin": "Press film on the surface or whisk often: this sauce skins over.", "w_skim": "Skim patiently; espagnole rewards the long simmer.", "w_breaks_heat": "Hollandaise breaks above gentle heat: bain-marie only.", "w_acidity": "Taste for acidity; a pinch of sugar rounds the tomato.", "w_serve_warm": "Rich hollandaise must stay warm, never hot, until serving.", "opt_bechamel": "Béchamel", "v_bechamel": "Béchamel", "opt_veloute": "Velouté", "v_veloute": "Velouté", "opt_espagnole": "Espagnole", "v_espagnole": "Espagnole", "opt_hollandaise": "Hollandaise", "v_hollandaise": "Hollandaise", "opt_tomate": "Tomate", "v_tomate": "Tomate", "v_mornay": "Mornay", "v_soubise": "Soubise", "v_nantua": "Nantua", "v_allemande": "Allemande", "v_supreme": "Suprême", "v_poulette": "Poulette", "v_bordelaise": "Bordelaise", "v_chasseur": "Chasseur", "v_diable": "Diable", "v_bearnaise": "Béarnaise", "v_maltaise": "Maltaise", "v_mousseline": "Mousseline", "v_provencale": "Provençale", "v_portugaise": "Portugaise", "v_creole": "Créole", "v_milk": "Milk", "v_white_stock": "White stock", "v_brown_stock": "Brown stock", "v_egg_butter": "Egg & butter", "v_tomato": "Tomato", "v_white": "White", "v_blond": "Blond", "v_brown": "Brown", "v_none": "None"}, "pt": {"title": "French Mother Sauces Notebook", "subtitle": "Os cinco molhos-mãe e seus derivados, escalados para sua panela", "hero": "A árvore de conchas, cinco mães abaixo", "run": "Abrir o caderno", "demo": "Carregar demo", "result": "Plano do molho", "note": "Bata o roux, adicione o líquido aos poucos e coe para seda.", "footer": "Local e privado · só 127.0.0.1 · zero dependências", "f_sauce": "Molho-mãe", "f_volume_ml": "Volume (ml)", "f_richness": "Riqueza", "opt_light": "Leve", "opt_classic": "Clássico", "opt_rich": "Rico", "r_sauce": "Molho", "r_volume_ml": "Volume (ml)", "r_base": "Base", "r_roux": "Roux", "r_ingredients": "Ingredientes", "r_simmer_min": "Ferver brando (min)", "r_derivatives": "Derivados", "r_warnings": "Alertas", "w_skin": "Filme encostado na superfície ou bata sempre: este molho cria pele.", "w_skim": "Escume com paciência; a espagnole recompensa a fervura longa.", "w_breaks_heat": "Holandês talha acima do calor suave: só banho-maria.", "w_acidity": "Prove a acidez; uma pitada de açúcar arredonda o tomate.", "w_serve_warm": "Holandês rico fica morno, nunca quente, até servir.", "opt_bechamel": "Béchamel", "v_bechamel": "Béchamel", "opt_veloute": "Velouté", "v_veloute": "Velouté", "opt_espagnole": "Espagnole", "v_espagnole": "Espagnole", "opt_hollandaise": "Hollandaise", "v_hollandaise": "Hollandaise", "opt_tomate": "Tomate", "v_tomate": "Tomate", "v_mornay": "Mornay", "v_soubise": "Soubise", "v_nantua": "Nantua", "v_allemande": "Allemande", "v_supreme": "Suprême", "v_poulette": "Poulette", "v_bordelaise": "Bordelaise", "v_chasseur": "Chasseur", "v_diable": "Diable", "v_bearnaise": "Béarnaise", "v_maltaise": "Maltaise", "v_mousseline": "Mousseline", "v_provencale": "Provençale", "v_portugaise": "Portugaise", "v_creole": "Créole", "v_milk": "Leite", "v_white_stock": "Caldo claro", "v_brown_stock": "Caldo escuro", "v_egg_butter": "Gema e manteiga", "v_tomato": "Tomate", "v_white": "Branco", "v_blond": "Loiro", "v_brown": "Escuro", "v_none": "Nenhum"}, "es": {"title": "French Mother Sauces Notebook", "subtitle": "Las cinco salsas madre y sus derivadas, escaladas a tu cacerola", "hero": "El árbol de cucharones, cinco madres abajo", "run": "Abrir el cuaderno", "demo": "Cargar demo", "result": "Plan de la salsa", "note": "Bate el roux, añade el líquido poco a poco y cuela para seda.", "footer": "Local y privado · solo 127.0.0.1 · cero dependencias", "f_sauce": "Salsa madre", "f_volume_ml": "Volumen (ml)", "f_richness": "Riqueza", "opt_light": "Ligera", "opt_classic": "Clásica", "opt_rich": "Rica", "r_sauce": "Salsa", "r_volume_ml": "Volumen (ml)", "r_base": "Base", "r_roux": "Roux", "r_ingredients": "Ingredientes", "r_simmer_min": "Hervir suave (min)", "r_derivatives": "Derivadas", "r_warnings": "Avisos", "w_skin": "Film pegado a la superficie o bate seguido: esta salsa hace piel.", "w_skim": "Espuma con paciencia; la espagnole recompensa el hervor largo.", "w_breaks_heat": "La holandesa se corta con calor fuerte: solo baño maría.", "w_acidity": "Prueba la acidez; una pizca de azúcar redondea el tomate.", "w_serve_warm": "La holandesa rica se mantiene tibia, nunca caliente, hasta servir.", "opt_bechamel": "Béchamel", "v_bechamel": "Béchamel", "opt_veloute": "Velouté", "v_veloute": "Velouté", "opt_espagnole": "Espagnole", "v_espagnole": "Espagnole", "opt_hollandaise": "Hollandaise", "v_hollandaise": "Hollandaise", "opt_tomate": "Tomate", "v_tomate": "Tomate", "v_mornay": "Mornay", "v_soubise": "Soubise", "v_nantua": "Nantua", "v_allemande": "Allemande", "v_supreme": "Suprême", "v_poulette": "Poulette", "v_bordelaise": "Bordelaise", "v_chasseur": "Chasseur", "v_diable": "Diable", "v_bearnaise": "Béarnaise", "v_maltaise": "Maltaise", "v_mousseline": "Mousseline", "v_provencale": "Provençale", "v_portugaise": "Portugaise", "v_creole": "Créole", "v_milk": "Leche", "v_white_stock": "Caldo blanco", "v_brown_stock": "Caldo oscuro", "v_egg_butter": "Yema y mantequilla", "v_tomato": "Tomate", "v_white": "Blanco", "v_blond": "Rubio", "v_brown": "Oscuro", "v_none": "Ninguno"}};
var FIELDS=[{"id": "sauce", "type": "select", "options": ["bechamel", "veloute", "espagnole", "hollandaise", "tomate"], "default": "bechamel"}, {"id": "volume_ml", "type": "number", "options": null, "default": 1000}, {"id": "richness", "type": "select", "options": ["light", "classic", "rich"], "default": "classic"}];
var lang=localStorage.getItem("ara1967-lang")||"en";
if(!I18N[lang])lang="en";
function t(k){return I18N[lang][k]||k;}
function buildForm(){
  var f=document.getElementById("form");f.innerHTML="";
  FIELDS.forEach(function(fd){
    var lab=document.createElement("label");lab.textContent=t("f_"+fd.id);
    var inp;
    if(fd.type==="select"){inp=document.createElement("select");
      fd.options.forEach(function(o){var op=document.createElement("option");op.value=o;op.textContent=t("opt_"+o);inp.appendChild(op);});
    }else{inp=document.createElement("input");inp.type="number";inp.step="any";}
    inp.id="in-"+fd.id;inp.value=fd.default;lab.appendChild(inp);f.appendChild(lab);
  });
}
function applyLang(){
  document.documentElement.lang=lang==="pt"?"pt-BR":lang;
  ["title","subtitle","hero","note","result","footer"].forEach(function(k){
    document.getElementById("t-"+k).textContent=t(k);});
  document.getElementById("run").textContent=t("run");
  document.getElementById("demo").textContent=t("demo");
  document.querySelectorAll(".langs button").forEach(function(b){
    b.classList.toggle("on",b.dataset.lang===lang);});
  var vals={};FIELDS.forEach(function(fd){var el=document.getElementById("in-"+fd.id);if(el)vals[fd.id]=el.value;});
  buildForm();
  FIELDS.forEach(function(fd){if(vals[fd.id]!==undefined)document.getElementById("in-"+fd.id).value=vals[fd.id];});
}
function fmt(v){
  if(Array.isArray(v))return v.map(function(x){var a=t("w_"+x);if(a!=="w_"+x)return a;
    var b=t("v_"+x);return b!=="v_"+x?b:x;}).join(" · ");
  if(v&&typeof v==="object")return Object.keys(v).map(function(k){return k.replace(/_/g," ")+": "+v[k];}).join(" · ");
  if(typeof v==="string"){var s=t("v_"+v);return s!=="v_"+v?s:v;}
  return String(v);
}
function render(data){
  var out=document.getElementById("out");out.innerHTML="";
  Object.keys(data).forEach(function(k){
    if(k==="warnings"&&(!data[k]||!data[k].length))return;
    var d=document.createElement("div");
    if(k==="warnings"){d.className="warn";d.textContent=t("r_warnings")+": "+fmt(data[k]);}
    else{d.className="stat";var b=document.createElement("b");b.textContent=fmt(data[k]);
      var s=document.createElement("span");s.textContent=t("r_"+k)!=="r_"+k?t("r_"+k):k.replace(/_/g," ");
      d.appendChild(b);d.appendChild(s);}
    out.appendChild(d);
  });
}
function payload(){
  var p={};FIELDS.forEach(function(fd){var v=document.getElementById("in-"+fd.id).value;
    p[fd.id]=fd.type==="select"?v:Number(v);});return p;
}
document.getElementById("run").addEventListener("click",function(){
  fetch("/api/sauce",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload())})
    .then(function(r){return r.json();}).then(render);
});
document.getElementById("demo").addEventListener("click",function(){
  fetch("/api/demo").then(function(r){return r.json();}).then(render);
});
document.querySelectorAll(".langs button").forEach(function(b){
  b.addEventListener("click",function(){lang=b.dataset.lang;
    localStorage.setItem("ara1967-lang",lang);applyLang();});
});
applyLang();
fetch("/api/demo").then(function(r){return r.json();}).then(render);
</script></body></html>
"##;

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let status = match code { 200 => "OK", 400 => "Bad Request", _ => "Not Found" };
    let _ = write!(
        stream,
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, status, ctype, body.len(), body);
}

fn handle(mut stream: std::net::TcpStream, port: u16) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut body_start = None;
    let mut content_length = 0usize;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(k) => {
                buf.extend_from_slice(&chunk[..k]);
                if body_start.is_none() {
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        body_start = Some(pos + 4);
                        let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for line in head.lines() {
                            if let Some(v) = line.strip_prefix("content-length:") {
                                content_length = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(start) = body_start {
                    if buf.len() >= start + content_length {
                        break;
                    }
                }
            }
            Err(_) => break,
        }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or("");
    let body = parts.next().unwrap_or("");
    let mut line = head.split_whitespace();
    let method = line.next().unwrap_or("");
    let path = line.next().unwrap_or("");
    match (method, path) {
        ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
        ("GET", "/api/health") => respond(&mut stream, 200, "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara1967\",\"porta\":{}}}", port)),
        ("GET", "/api/demo") => {
            let r = plan_sauce(&demo_input()).unwrap();
            respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r));
        }
        ("POST", "/api/sauce") => match parse_input(body).and_then(|i| plan_sauce(&i)) {
            Ok(r) => respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r)),
            Err(e) => respond(&mut stream, 400, "application/json; charset=utf-8",
                &format!("{{\"error\":\"{}\"}}", crate::json::escape(&e))),
        },
        _ => respond(&mut stream, 404, "application/json; charset=utf-8", "{\"error\":\"not found\"}"),
    }
}

pub fn serve() -> std::io::Result<()> {
    let port: u16 = std::env::var("ARA_PORT").ok()
        .and_then(|v| v.parse().ok()).unwrap_or(PORT);
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let actual = listener.local_addr()?.port();
    println!("ara1967 http://127.0.0.1:{}", actual);
    use std::io::Write as _;
    let _ = std::io::stdout().flush();
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || handle(s, actual));
        }
    }
    Ok(())
}
