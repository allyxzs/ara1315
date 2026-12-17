use ara1315::grafico::chart_svg;
use ara1315::json::parse_archive;
use ara1315::nucleo::{curate, demo_items, summary_json, Summary};
use ara1315::web::page;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1315 — Curador de Arquivos Pessoais (demo, 2026-12-17)",
        "es" => "ARA 1315 — Curador de Archivos Personales (demo, 2026-12-17)",
        _ => "ARA 1315 — Personal Archive Curator (demo, 2026-12-17)",
    };
    println!("{}", title);
    for p in &s.selected {
        println!("- {:<28} {} score {:>3} {:<13}{} [{}]", p.item.title, p.item.year, p.score,
            p.urgency, if p.review { " review" } else { "" }, p.item.tags.join(", "));
    }
    for p in &s.reserve {
        println!("  reserve {:<22} {} score {:>3} {}", p.item.title, p.item.year, p.score, p.urgency);
    }
    let decades: Vec<String> = s.decades.iter().map(|(d, c)| format!("{}s:{}", d, c)).collect();
    println!("{} items · {} selected · {} digitize-now · {} review-before-sharing · decades {}",
        s.count, s.selected.len(), s.urgent, s.review_count, decades.join(" "));
}
fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}
fn serve() {
    let listener = TcpListener::bind("127.0.0.1:13150").expect("bind 127.0.0.1:13150");
    println!("ARA 1315 Personal Archive Curator at http://127.0.0.1:13150");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new(); let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok())).unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1315\",\"porta\":13150}");
        } else if first.starts_with("GET /api/demo") {
            let s = curate(&demo_items(), 5).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/curate") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_archive(body).and_then(|(items, sel)| curate(&items, sel)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", &page());
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang").map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1315 1.0.0"),
        "demo" => show(&curate(&demo_items(), 5).unwrap(), lang),
        "curate" | "curar" => {
            let path = args.get(1).expect("usage: ara1315 curate exemplo/acervo.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let (items, sel) = parse_archive(&raw).expect("parse archive");
            show(&curate(&items, sel).expect("curate"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | curate <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
