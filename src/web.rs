//! Trilingual memory-box page (EN default, PT, ES). Dictionary exposed for tests.
pub fn i18n(lang: &str) -> &'static [(&'static str, &'static str)] {
    match lang {
        "en" => &[("title", "Personal Archive Curator"), ("subtitle", "A memory box with a curator's eye: select what tells the story, contextualize by decade and theme, flag preservation and privacy — private and offline."), ("box", "Memory box — selected"), ("reserve", "Reserve"), ("context", "Context by decade and tag"), ("try", "Curate your archive"), ("tryhint", "Paste JSON like the example ({items:[...], select:5}) and curate locally."), ("run", "Curate"), ("limits", "Honest limits: a local organizer over metadata you provide — it never opens your files. Scores are heuristics, not appraisal; preservation and sharing decisions remain yours and your family's."), ("items", "items"), ("selected", "selected"), ("urgent", "digitize now"), ("review", "review before sharing"), ("score", "score"), ("ok", "Curation updated."), ("err", "Invalid JSON or archive data."), ("digitize-now", "digitize now"), ("stabilize", "stabilize"), ("monitor", "monitor"), ("stable", "stable")],
        "pt" => &[("title", "Curador de Arquivos Pessoais"), ("subtitle", "Uma caixa de memórias com olhar de curador: selecione o que conta a história, contextualize por década e tema, sinalize preservação e privacidade — privado e offline."), ("box", "Caixa de memórias — selecionados"), ("reserve", "Reserva"), ("context", "Contexto por década e etiqueta"), ("try", "Cure seu arquivo"), ("tryhint", "Cole JSON como o exemplo ({items:[...], select:5}) e cure localmente."), ("run", "Curar"), ("limits", "Limites honestos: organizador local sobre metadados que você fornece — nunca abre seus arquivos. As notas são heurísticas, não avaliação arquivística; decisões de preservação e compartilhamento continuam suas e da sua família."), ("items", "itens"), ("selected", "selecionados"), ("urgent", "digitalizar já"), ("review", "revisar antes de compartilhar"), ("score", "pontuação"), ("ok", "Curadoria atualizada."), ("err", "JSON ou dados do arquivo inválidos."), ("digitize-now", "digitalizar já"), ("stabilize", "estabilizar"), ("monitor", "monitorar"), ("stable", "estável")],
        "es" => &[("title", "Curador de Archivos Personales"), ("subtitle", "Una caja de recuerdos con ojo de curador: selecciona lo que cuenta la historia, contextualiza por década y tema, marca preservación y privacidad — privado y sin conexión."), ("box", "Caja de recuerdos — seleccionadas"), ("reserve", "Reserva"), ("context", "Contexto por década y etiqueta"), ("try", "Cura tu archivo"), ("tryhint", "Pega JSON como el ejemplo ({items:[...], select:5}) y cura localmente."), ("run", "Curar"), ("limits", "Límites honestos: organizador local sobre metadatos que aportas — nunca abre tus archivos. Las notas son heurísticas, no valoración archivística; las decisiones de preservación y de compartir siguen siendo tuyas y de tu familia."), ("items", "piezas"), ("selected", "seleccionadas"), ("urgent", "digitalizar ya"), ("review", "revisar antes de compartir"), ("score", "puntuación"), ("ok", "Curaduría actualizada."), ("err", "JSON o datos del archivo no válidos."), ("digitize-now", "digitalizar ya"), ("stabilize", "estabilizar"), ("monitor", "monitorear"), ("stable", "estable")],
        _ => &[],
    }
}
fn i18n_json() -> String {
    let mut parts = Vec::new();
    for lang in ["en", "pt", "es"] {
        let pairs: Vec<String> = i18n(lang).iter()
            .map(|(k, v)| format!("\"{}\":\"{}\"", k, crate::json::escape(v))).collect();
        parts.push(format!("\"{}\":{{{}}}", lang, pairs.join(",")));
    }
    format!("{{{}}}", parts.join(","))
}
pub fn page() -> String {
    TEMPLATE.replace("__I18N__", &i18n_json())
}
const TEMPLATE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1315 — Personal Archive Curator</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 10% -10%,#500724,transparent),radial-gradient(800px 500px at 110% 110%,#4c0519,transparent),#170a12;color:#fdf2f8}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#fce7f3;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#f472b6,#fb7185);color:#500724}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#fbcfe8;max-width:760px;line-height:1.55}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:14px;margin-top:18px}
.stat{background:rgba(255,255,255,.07);border:1px solid rgba(244,114,182,.4);border-radius:24px;padding:18px;backdrop-filter:blur(14px)}
.stat b{font-size:42px;display:block;color:#f9a8d4}.stat span{color:#fbcfe8}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.box{display:flex;flex-wrap:wrap;gap:14px;align-items:flex-end;padding:18px;border:3px solid rgba(244,114,182,.55);border-top:0;border-radius:0 0 26px 26px;background:linear-gradient(180deg,rgba(244,114,182,.10),rgba(251,113,133,.16))}
.card-item{flex:1 1 180px;max-width:240px;background:#fff1f2;color:#500724;border-radius:12px;padding:16px;transform:rotate(-1.5deg);cursor:pointer}
.card-item:nth-child(even){transform:rotate(1.5deg);background:#ffe4e6}
.card-item.sel{outline:4px solid #f472b6}
.card-item b{font-size:36px;display:block;color:#be185d}
.chip{display:inline-block;border:1px solid #f9a8d4;border-radius:999px;padding:2px 10px;margin:3px 3px 0 0;font-size:13px}
.row{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#1f0b16;color:#fdf2f8;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#f472b6,#fb7185);color:#500724;cursor:pointer;margin-top:12px}
.note{color:#f9a8d4;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1315</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="stats" id="stats"></section>
<section class="card"><h2 data-i18n="box"></h2><div class="box" id="box"></div>
<h3 data-i18n="reserve"></h3><div id="reserve"></div></section>
<section class="card"><h2 data-i18n="context"></h2><div id="context"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="run"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N=__I18N__;
let lang=localStorage.getItem("ara1315-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
const esc=s=>String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function line(p,t){return '<div class="row"><strong>'+esc(p.title)+' · '+p.year+'</strong><span>'+t.score+' '+p.score+' · '+t[p.urgency]+(p.review?' · '+t.review:"")+'</span></div>';}
function render(){const t=I18N[lang];
 document.getElementById("stats").innerHTML=[[data.count,t.items],[data.selected.length,t.selected],[data.urgent,t.urgent],[data.review_count,t.review]]
  .map(x=>'<div class="stat"><b>'+esc(x[0])+'</b><span>'+x[1]+'</span></div>').join("");
 document.getElementById("box").innerHTML=data.selected.map((p,i)=>'<article class="card-item'+(i===sel?" sel":"")+'" data-i="'+i+'"><strong>'+esc(p.title)+'</strong><span> · '+p.year+' · '+esc(p.type)+'</span><b>'+p.score+'</b><span>'+t.score+' · '+t[p.urgency]+(p.review?' · '+t.review:"")+'</span><div>'+p.tags.map(x=>'<span class="chip">'+esc(x)+'</span>').join("")+'</div></article>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});
 document.getElementById("reserve").innerHTML=data.reserve.map(p=>line(p,t)).join("");
 document.getElementById("context").innerHTML=data.decades.map(d=>'<div class="row"><strong>'+d.decade+'s</strong><span>'+d.items+' '+t.items+'</span></div>').join("")
  +data.tags.slice(0,6).map(x=>'<div class="row"><strong>#'+esc(x.tag)+'</strong><span>'+x.items+' '+t.items+'</span></div>').join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1315-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/curate",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
document.getElementById("input").value=JSON.stringify({items:[{id:"cartas",title:"Cartas da avó",year:1958,type:"letters",condition:5,significance:10,tags:["family"],sensitivity:"family"}],select:1},null,2);
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();}); apply();
</script></body></html>"#;
