use ara1315::grafico::chart_svg;
use ara1315::json::parse_archive;
use ara1315::nucleo::{curate, demo_items, score, summary_json, urgency};
use ara1315::web::{i18n, page};

#[test]
fn demo_selection_and_flags() {
    let s = curate(&demo_items(), 5).unwrap();
    assert_eq!(s.count, 8);
    assert_eq!(s.selected.len(), 5);
    assert_eq!(s.reserve.len(), 3);
    assert_eq!(s.selected[0].item.id, "cartas-lina");
    assert!(s.review_count >= 4);
    assert!(s.selected.iter().all(|p| p.score >= s.reserve[0].score));
}
#[test]
fn score_and_urgency_rules() {
    let items = demo_items();
    let cartas = &items[0];
    assert!(score(cartas) >= 75);
    let fita = items.iter().find(|i| i.id == "fita-festa").unwrap();
    assert_eq!(urgency(fita), "stabilize");
    let ingresso = items.iter().find(|i| i.id == "ingresso-cinema").unwrap();
    assert_eq!(urgency(ingresso), "stable");
}
#[test]
fn parse_archive_json_with_tags_and_select() {
    let raw = std::fs::read_to_string("exemplo/acervo.json").unwrap();
    let (items, sel) = parse_archive(&raw).unwrap();
    assert_eq!(items.len(), 8);
    assert_eq!(sel, 5);
    assert_eq!(items[0].tags, vec!["family".to_string(), "migration".to_string()]);
    assert!(parse_archive("{}").is_err());
}
#[test]
fn validation_rejects_duplicates_and_bad_sensitivity() {
    let mut items = demo_items();
    items.push(items[0].clone());
    assert!(curate(&items, 5).is_err());
    let mut items = demo_items();
    items[0].sensitivity = "secret".into();
    assert!(curate(&items, 5).is_err());
}
#[test]
fn summary_json_and_chart_deterministic() {
    let s = curate(&demo_items(), 5).unwrap();
    let j = summary_json(&s);
    assert!(j.contains("\"selected\""));
    assert!(j.contains("cartas-lina"));
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("1950s"));
}
#[test]
fn three_dictionaries_same_keys_and_page_selector() {
    let keys = |lang: &str| { let mut k: Vec<&str> = i18n(lang).iter().map(|p| p.0).collect(); k.sort(); k };
    assert_eq!(keys("pt"), keys("en"));
    assert_eq!(keys("es"), keys("en"));
    for lang in ["en", "pt", "es"] {
        for (_, v) in i18n(lang) { assert!(!v.is_empty()); }
    }
    let p = page();
    for needle in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "ara1315-lang", "localStorage", "lang=\"en\""] {
        assert!(p.contains(needle), "{}", needle);
    }
}
#[test]
fn three_readmes_link_each_other() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(txt.contains(link), "{} -> {}", f, link);
        }
    }
}
