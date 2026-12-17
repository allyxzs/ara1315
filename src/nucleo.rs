//! ARA 1315 core: select and contextualize a personal archive. Pure, offline.
use std::collections::BTreeMap;

pub const REFERENCE_YEAR: i32 = 2026;

#[derive(Clone, Debug)]
pub struct Item {
    pub id: String, pub title: String, pub year: i32, pub kind: String,
    pub condition: f64, pub significance: f64, pub tags: Vec<String>, pub sensitivity: String,
}
#[derive(Clone, Debug)]
pub struct Scored {
    pub item: Item, pub score: i32, pub urgency: String, pub review: bool, pub decade: i32,
}
#[derive(Clone, Debug)]
pub struct Summary {
    pub count: usize, pub selected: Vec<Scored>, pub reserve: Vec<Scored>,
    pub decades: Vec<(i32, usize)>, pub kinds: Vec<(String, usize)>,
    pub tags: Vec<(String, usize)>, pub urgent: usize, pub review_count: usize,
}

pub fn demo_items() -> Vec<Item> {
    vec![
        Item { id: "cartas-lina".into(), title: "Cartas da avó Lina".into(), year: 1958, kind: "letters".into(), condition: 5.0, significance: 10.0, tags: vec!["family".into(), "migration".into()], sensitivity: "family".into() },
        Item { id: "foto-quintal".into(), title: "Foto do quintal, 1962".into(), year: 1962, kind: "photo".into(), condition: 4.0, significance: 9.0, tags: vec!["family".into(), "house".into()], sensitivity: "family".into() },
        Item { id: "diario-viagem".into(), title: "Diário de viagem".into(), year: 1987, kind: "diary".into(), condition: 8.0, significance: 8.0, tags: vec!["travel".into(), "youth".into()], sensitivity: "private".into() },
        Item { id: "receitas-mae".into(), title: "Caderno de receitas da mãe".into(), year: 1974, kind: "notebook".into(), condition: 6.0, significance: 9.0, tags: vec!["food".into(), "family".into()], sensitivity: "public".into() },
        Item { id: "ingresso-cinema".into(), title: "Ingresso de cinema".into(), year: 1995, kind: "ephemera".into(), condition: 9.0, significance: 4.0, tags: vec!["youth".into(), "city".into()], sensitivity: "public".into() },
        Item { id: "mapa-sitio".into(), title: "Mapa desenhado do sítio".into(), year: 1970, kind: "drawing".into(), condition: 5.0, significance: 7.0, tags: vec!["house".into(), "land".into()], sensitivity: "family".into() },
        Item { id: "fita-festa".into(), title: "Fita da festa de 80 anos".into(), year: 2003, kind: "audio".into(), condition: 3.0, significance: 8.0, tags: vec!["family".into(), "celebration".into()], sensitivity: "family".into() },
        Item { id: "certificado".into(), title: "Certificado de datilografia".into(), year: 1981, kind: "document".into(), condition: 9.0, significance: 5.0, tags: vec!["work".into(), "youth".into()], sensitivity: "public".into() }
    ]
}

pub fn score(it: &Item) -> i32 {
    let age = ((REFERENCE_YEAR - it.year) as f64 / 5.0).min(20.0).max(0.0);
    let v = it.significance * 5.0 + age + it.condition * 2.0 + (it.tags.len() as f64 * 2.5).min(10.0);
    v.round().min(100.0) as i32
}
pub fn urgency(it: &Item) -> &'static str {
    let risk = (10.0 - it.condition) * 6.0 + ((REFERENCE_YEAR - it.year) as f64 / 4.0).min(25.0);
    if risk >= 50.0 { "digitize-now" } else if risk >= 38.0 { "stabilize" }
    else if risk >= 24.0 { "monitor" } else { "stable" }
}
pub fn validate(items: &[Item]) -> Result<(), String> {
    if items.is_empty() { return Err("no items".into()); }
    let mut seen = Vec::new();
    for it in items {
        if it.id.trim().is_empty() || it.title.trim().is_empty() { return Err("item id/title required".into()); }
        if seen.contains(&it.id) { return Err(format!("duplicate id: {}", it.id)); }
        seen.push(it.id.clone());
        if !(1500..=REFERENCE_YEAR).contains(&it.year) { return Err(format!("{}: year out of range", it.id)); }
        if !(0.0..=10.0).contains(&it.condition) || !(0.0..=10.0).contains(&it.significance) {
            return Err(format!("{}: condition/significance must be 0-10", it.id));
        }
        if !["public", "family", "private"].contains(&it.sensitivity.as_str()) {
            return Err(format!("{}: sensitivity must be public|family|private", it.id));
        }
    }
    Ok(())
}
fn counts<'a, I: Iterator<Item = &'a str>>(vals: I) -> Vec<(String, usize)> {
    let mut map: BTreeMap<String, usize> = BTreeMap::new();
    for v in vals { *map.entry(v.to_string()).or_insert(0) += 1; }
    let mut out: Vec<(String, usize)> = map.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    out
}
pub fn curate(items: &[Item], select: usize) -> Result<Summary, String> {
    validate(items)?;
    let mut scored: Vec<Scored> = items.iter().map(|it| Scored {
        score: score(it), urgency: urgency(it).to_string(),
        review: it.sensitivity != "public", decade: it.year / 10 * 10, item: it.clone(),
    }).collect();
    scored.sort_by(|a, b| b.score.cmp(&a.score).then(a.item.title.cmp(&b.item.title)));
    let n = if select == 0 { (scored.len() + 1) / 2 } else { select.min(scored.len()) };
    let reserve = scored.split_off(n);
    let mut dec: BTreeMap<i32, usize> = BTreeMap::new();
    for it in items { *dec.entry(it.year / 10 * 10).or_insert(0) += 1; }
    Ok(Summary {
        count: items.len(),
        urgent: scored.iter().chain(reserve.iter()).filter(|s| s.urgency == "digitize-now").count(),
        review_count: items.iter().filter(|i| i.sensitivity != "public").count(),
        decades: dec.into_iter().collect(),
        kinds: counts(items.iter().map(|i| i.kind.as_str())),
        tags: counts(items.iter().flat_map(|i| i.tags.iter().map(|t| t.as_str()))),
        selected: scored, reserve,
    })
}
fn scored_json(s: &Scored) -> String {
    let tags: Vec<String> = s.item.tags.iter().map(|t| format!("\"{}\"", crate::json::escape(t))).collect();
    format!("{{\"id\":\"{}\",\"title\":\"{}\",\"year\":{},\"type\":\"{}\",\"decade\":{},\"score\":{},\"urgency\":\"{}\",\"review\":{},\"sensitivity\":\"{}\",\"tags\":[{}]}}",
        crate::json::escape(&s.item.id), crate::json::escape(&s.item.title), s.item.year,
        crate::json::escape(&s.item.kind), s.decade, s.score, s.urgency, s.review,
        s.item.sensitivity, tags.join(","))
}
pub fn summary_json(s: &Summary) -> String {
    let sel: Vec<String> = s.selected.iter().map(scored_json).collect();
    let res: Vec<String> = s.reserve.iter().map(scored_json).collect();
    let dec: Vec<String> = s.decades.iter().map(|(d, c)| format!("{{\"decade\":{},\"items\":{}}}", d, c)).collect();
    let kinds: Vec<String> = s.kinds.iter().map(|(k, c)| format!("{{\"type\":\"{}\",\"items\":{}}}", crate::json::escape(k), c)).collect();
    let tags: Vec<String> = s.tags.iter().map(|(k, c)| format!("{{\"tag\":\"{}\",\"items\":{}}}", crate::json::escape(k), c)).collect();
    format!("{{\"count\":{},\"urgent\":{},\"review_count\":{},\"selected\":[{}],\"reserve\":[{}],\"decades\":[{}],\"kinds\":[{}],\"tags\":[{}]}}",
        s.count, s.urgent, s.review_count, sel.join(","), res.join(","), dec.join(","), kinds.join(","), tags.join(","))
}
