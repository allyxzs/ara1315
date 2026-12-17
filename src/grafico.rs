//! Deterministic SVG: items per decade (demo data).
use crate::nucleo::{curate, demo_items};
pub fn chart_svg() -> String {
    let s = curate(&demo_items(), 5).unwrap();
    let max = s.decades.iter().map(|d| d.1).max().unwrap_or(1) as f64;
    let mut rows = String::new();
    for (i, (decade, count)) in s.decades.iter().enumerate() {
        let y = 70 + i * 38;
        let w = (*count as f64 / max * 420.0).round() as i32;
        rows.push_str(&format!(
            "<text x=\"24\" y=\"{}\" fill=\"#fbcfe8\" font-family=\"sans-serif\" font-size=\"15\">{}s</text><rect x=\"120\" y=\"{}\" width=\"{}\" height=\"21\" rx=\"10\" fill=\"#f472b6\"/><text x=\"{}\" y=\"{}\" fill=\"#fdf2f8\" font-family=\"sans-serif\" font-size=\"15\" font-weight=\"700\">{}</text>\n",
            y + 17, decade, y, w, 132 + w, y + 17, count));
    }
    let h = 96 + s.decades.len() * 38;
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 720 {}\" role=\"img\" aria-label=\"Items per decade\">\n<rect width=\"720\" height=\"{}\" rx=\"24\" fill=\"#170a12\"/>\n<text x=\"24\" y=\"42\" fill=\"#fdf2f8\" font-family=\"sans-serif\" font-size=\"22\" font-weight=\"800\">ARA 1315 · Items per decade (demo)</text>\n{}</svg>\n", h, h, rows)
}
