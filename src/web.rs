//! Local HTTP server: 127.0.0.1 only, std::net, zero crates.
use crate::nucleo::{demo_input, parse_input, plan_archive, result_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 19870;

// Trilingual page (EN default, PT/ES selector, localStorage).
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Family Recipe Archive · ara1987</title>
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
.wrap{display:grid;grid-template-columns:minmax(280px,6fr) minmax(300px,6fr);gap:22px}@media(max-width:760px){.wrap{grid-template-columns:1fr}}.hero{border-radius:36px}.card{border-radius:28px}.stat{text-align:center}.stat b{font-size:32px}
</style></head><body>
<header><div><h1><span class="num">ara1987</span> <span id="t-title"></span></h1><p class="sub" id="t-subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<main><div class="wrap">
<section class="card hero"><svg viewBox="0 0 320 200" width="320" height="200" role="img" aria-label="hero"><rect x="60" y="14" width="84" height="86" rx="7" fill="#e8edf5"/><line x1="74" y1="34" x2="130" y2="34" stroke="#5a6982" stroke-width="4" stroke-linecap="round"/><line x1="74" y1="49" x2="116" y2="49" stroke="#5a6982" stroke-width="4" stroke-linecap="round"/><line x1="74" y1="64" x2="130" y2="64" stroke="#5a6982" stroke-width="4" stroke-linecap="round"/><line x1="74" y1="79" x2="116" y2="79" stroke="#5a6982" stroke-width="4" stroke-linecap="round"/><rect x="118" y="14" width="84" height="86" rx="7" fill="#e8edf5"/><line x1="132" y1="34" x2="188" y2="34" stroke="#5a6982" stroke-width="4" stroke-linecap="round"/><line x1="132" y1="49" x2="174" y2="49" stroke="#5a6982" stroke-width="4" stroke-linecap="round"/><line x1="132" y1="64" x2="188" y2="64" stroke="#5a6982" stroke-width="4" stroke-linecap="round"/><line x1="132" y1="79" x2="174" y2="79" stroke="#5a6982" stroke-width="4" stroke-linecap="round"/><rect x="176" y="14" width="84" height="86" rx="7" fill="#e8edf5"/><line x1="190" y1="34" x2="246" y2="34" stroke="#5a6982" stroke-width="4" stroke-linecap="round"/><line x1="190" y1="49" x2="232" y2="49" stroke="#5a6982" stroke-width="4" stroke-linecap="round"/><line x1="190" y1="64" x2="246" y2="64" stroke="#5a6982" stroke-width="4" stroke-linecap="round"/><line x1="190" y1="79" x2="232" y2="79" stroke="#5a6982" stroke-width="4" stroke-linecap="round"/><rect x="42" y="96" width="236" height="88" rx="16" fill="#16202f" stroke="#facc15" stroke-width="4"/><rect x="36" y="84" width="248" height="18" rx="8" fill="#facc15"/><ellipse cx="160" cy="142" rx="54" ry="27" fill="none" stroke="#facc15" stroke-width="3"/><text x="160" y="150" text-anchor="middle" font-family="sans-serif" font-size="22" font-weight="bold" fill="#facc15">1926</text></svg><p id="t-hero"></p><div class="note" id="t-note"></div></section>
<section class="card"><form class="form" id="form"></form>
<div class="actions"><button class="go" id="run"></button><button class="ghost" id="demo"></button></div></section>
</div>
<section class="card" style="margin-top:22px"><h2 id="t-result"></h2><div class="grid" id="out"></div></section>
</main><footer id="t-footer"></footer>
<script>
var I18N={"en": {"title": "Family Recipe Archive", "subtitle": "Family recipes with their stories and scans, kept safe", "hero": "The heirloom recipe tin, cards from four generations", "run": "Check the archive", "demo": "Load demo", "result": "Archive report", "note": "A recipe without its story is half saved: who cooked it, when, for whom.", "footer": "Local and private · 127.0.0.1 only · zero dependencies", "f_recipes": "Recipes in the archive", "f_stories": "With the story written", "f_scans": "With a scan / photo", "f_generations": "Generations represented", "f_oldest_year": "Oldest recipe (year)", "r_recipes": "Recipes", "r_story_share_pct": "With story (%)", "r_scan_share_pct": "With scan (%)", "r_missing_stories": "Stories still missing", "r_missing_scans": "Scans still missing", "r_generations": "Generations", "r_oldest_age_years": "Oldest card (years)", "r_archive_score": "Archive score (/100)", "r_warnings": "Warnings", "w_missing_stories": "Stories are missing: interview the oldest cook while you can.", "w_missing_scans": "Scans are missing: paper fades, grease wins — photograph every card.", "w_fragile_oldest": "The oldest card is over 50 years old: handle little, scan first.", "w_single_generation": "Only one generation so far: ask relatives for their cards too."}, "pt": {"title": "Family Recipe Archive", "subtitle": "Receitas de família com histórias e digitalizações, guardadas", "hero": "A lata de receitas de família, fichas de quatro gerações", "run": "Conferir o arquivo", "demo": "Carregar demo", "result": "Relatório do arquivo", "note": "Receita sem a história está meio salva: quem cozinhava, quando, para quem.", "footer": "Local e privado · só 127.0.0.1 · zero dependências", "f_recipes": "Receitas no arquivo", "f_stories": "Com a história escrita", "f_scans": "Com digitalização / foto", "f_generations": "Gerações representadas", "f_oldest_year": "Receita mais antiga (ano)", "r_recipes": "Receitas", "r_story_share_pct": "Com história (%)", "r_scan_share_pct": "Com digitalização (%)", "r_missing_stories": "Histórias faltando", "r_missing_scans": "Digitalizações faltando", "r_generations": "Gerações", "r_oldest_age_years": "Ficha mais antiga (anos)", "r_archive_score": "Pontuação do arquivo (/100)", "r_warnings": "Alertas", "w_missing_stories": "Faltam histórias: entreviste quem cozinha há mais tempo enquanto dá.", "w_missing_scans": "Faltam digitalizações: o papel desbota e a gordura vence — fotografe cada ficha.", "w_fragile_oldest": "A ficha mais antiga tem mais de 50 anos: manuseie pouco, digitalize primeiro.", "w_single_generation": "Só uma geração até agora: peça as fichas dos parentes também."}, "es": {"title": "Family Recipe Archive", "subtitle": "Recetas familiares con sus historias y escaneos, a salvo", "hero": "La lata de recetas familiar, fichas de cuatro generaciones", "run": "Revisar el archivo", "demo": "Cargar demo", "result": "Informe del archivo", "note": "Una receta sin su historia está medio salvada: quién la cocinaba, cuándo, para quién.", "footer": "Local y privado · solo 127.0.0.1 · cero dependencias", "f_recipes": "Recetas en el archivo", "f_stories": "Con la historia escrita", "f_scans": "Con escaneo / foto", "f_generations": "Generaciones representadas", "f_oldest_year": "Receta más antigua (año)", "r_recipes": "Recetas", "r_story_share_pct": "Con historia (%)", "r_scan_share_pct": "Con escaneo (%)", "r_missing_stories": "Historias que faltan", "r_missing_scans": "Escaneos que faltan", "r_generations": "Generaciones", "r_oldest_age_years": "Ficha más antigua (años)", "r_archive_score": "Puntuación del archivo (/100)", "r_warnings": "Avisos", "w_missing_stories": "Faltan historias: entrevista a quien cocina desde hace más tiempo mientras puedas.", "w_missing_scans": "Faltan escaneos: el papel se borra y la grasa gana — fotografía cada ficha.", "w_fragile_oldest": "La ficha más antigua tiene más de 50 años: manipúlala poco, escanéala primero.", "w_single_generation": "Solo una generación hasta ahora: pide también las fichas de los parientes."}};
var FIELDS=[{"id": "recipes", "type": "number", "options": null, "default": 64}, {"id": "stories", "type": "number", "options": null, "default": 41}, {"id": "scans", "type": "number", "options": null, "default": 28}, {"id": "generations", "type": "number", "options": null, "default": 4}, {"id": "oldest_year", "type": "number", "options": null, "default": 1962}];

var lang=localStorage.getItem("ara1987-lang")||"en";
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
function code(x){var v=t("c_"+x);return v!==("c_"+x)?v:t("opt_"+x)!==("opt_"+x)?t("opt_"+x):String(x).replace(/_/g," ");}
function fmt(v){
  if(Array.isArray(v))return v.map(function(x){return t("w_"+x)!==("w_"+x)?t("w_"+x):code(x);}).join(" · ");
  if(v&&typeof v==="object")return Object.keys(v).map(function(k){return code(k)+": "+v[k];}).join(" · ");
  if(typeof v==="string")return code(v);
  return String(v);
}
function render(data){
  var out=document.getElementById("out");out.innerHTML="";
  Object.keys(data).forEach(function(k){
    if(k==="warnings"&&(!data[k]||!data[k].length))return;
    var d=document.createElement("div");
    if(k==="warnings"){d.className="warn";d.textContent=t("r_warnings")+": "+fmt(data[k]);}
    else{d.className="stat";var b=document.createElement("b");b.textContent=fmt(data[k]);
      var s=document.createElement("span");s.textContent=t("r_"+k)!==("r_"+k)?t("r_"+k):k.replace(/_/g," ");
      d.appendChild(b);d.appendChild(s);}
    out.appendChild(d);
  });
}
function payload(){
  var p={};FIELDS.forEach(function(fd){var v=document.getElementById("in-"+fd.id).value;
    p[fd.id]=fd.type==="select"?v:Number(v);});return p;
}
document.getElementById("run").addEventListener("click",function(){
  fetch("/api/archive",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload())})
    .then(function(r){return r.json();}).then(render);
});
document.getElementById("demo").addEventListener("click",function(){
  fetch("/api/demo").then(function(r){return r.json();}).then(render);
});
document.querySelectorAll(".langs button").forEach(function(b){
  b.addEventListener("click",function(){lang=b.dataset.lang;
    localStorage.setItem("ara1987-lang",lang);applyLang();});
});
applyLang();
fetch("/api/demo").then(function(r){return r.json();}).then(render);
</script></body></html>
"##;

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let status = if code == 200 { "200 OK" } else if code == 400 { "400 Bad Request" } else { "404 Not Found" };
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status, ctype, body.len(), body);
}

pub fn serve() -> std::io::Result<()> {
    let port: u16 = std::env::var("ARA_PORT").ok()
        .and_then(|v| v.parse().ok()).unwrap_or(PORT);
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let actual = listener.local_addr()?.port();
    println!("ara1987 http://127.0.0.1:{}", actual);
    use std::io::BufRead;
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut reader = std::io::BufReader::new(match stream.try_clone() {
            Ok(s) => s, Err(_) => continue });
        let mut first = String::new();
        if reader.read_line(&mut first).is_err() { continue; }
        let mut parts = first.split_whitespace();
        let method = parts.next().unwrap_or("").to_string();
        let path = parts.next().unwrap_or("").to_string();
        let mut content_length = 0usize;
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).is_err() || line.trim().is_empty() { break; }
            if let Some(v) = line.to_lowercase().strip_prefix("content-length:") {
                content_length = v.trim().parse().unwrap_or(0);
            }
        }
        let mut body = vec![0u8; content_length];
        let _ = reader.read_exact(&mut body);
        let body = String::from_utf8_lossy(&body).to_string();
        match (method.as_str(), path.as_str()) {
            ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
            ("GET", "/api/health") => respond(&mut stream, 200, "application/json; charset=utf-8",
                &format!("{{\"ok\":true,\"agente\":\"ara1987\",\"porta\":{}}}", actual)),
            ("GET", "/api/demo") => {
                let r = plan_archive(&demo_input()).unwrap();
                respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r));
            }
            ("POST", "/api/archive") => match parse_input(&body).and_then(|i| plan_archive(&i)) {
                Ok(r) => respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r)),
                Err(e) => respond(&mut stream, 400, "application/json; charset=utf-8",
                    &format!("{{\"error\":\"{}\"}}", crate::json::escape(&e))),
            },
            _ => respond(&mut stream, 404, "application/json; charset=utf-8", "{\"error\":\"not found\"}"),
        }
    }
    Ok(())
}
