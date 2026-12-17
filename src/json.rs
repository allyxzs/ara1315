//! Minimal JSON helpers (no external crates): parse archive items, escape strings.
use crate::nucleo::Item;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}
fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    // scan honoring backslash escapes
    let mut out = String::new(); let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => { if let Some(n) = chars.next() { out.push(n); } }
            '"' => return Some(out),
            _ => out.push(c),
        }
    }
    None
}
fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' { end = j + c.len_utf8(); } else { break; }
    }
    rest[..end].parse().ok()
}
fn field_tags(obj: &str) -> Vec<String> {
    let pat = "\"tags\"";
    let Some(i) = obj.find(pat) else { return Vec::new() };
    let rest = &obj[i + pat.len()..];
    let Some(open) = rest.find('[') else { return Vec::new() };
    let Some(close) = rest[open..].find(']') else { return Vec::new() };
    let inner = &rest[open + 1..open + close];
    let mut out = Vec::new(); let mut cur: Option<String> = None;
    for c in inner.chars() {
        match (&mut cur, c) {
            (None, '"') => cur = Some(String::new()),
            (Some(s), '"') => { out.push(std::mem::take(s)); cur = None; }
            (Some(s), _) => s.push(c),
            _ => {}
        }
    }
    out.into_iter().map(|t| t.trim().to_lowercase()).filter(|t| !t.is_empty()).collect()
}
/// Parse {"items":[{...}, ...], "select": N}. Returns (items, select; 0 = auto).
pub fn parse_archive(input: &str) -> Result<(Vec<Item>, usize), String> {
    let select = field_num(input, "select").map(|v| v.max(0.0) as usize).unwrap_or(0);
    let mut out = Vec::new();
    let mut depth = 0i32; let mut start: Option<usize> = None; let mut in_str = false; let mut esc = false;
    for (i, c) in input.char_indices() {
        if in_str {
            if esc { esc = false; } else if c == '\\' { esc = true; } else if c == '"' { in_str = false; }
            continue;
        }
        match c {
            '"' => in_str = true,
            '{' => { if depth == 1 { start = Some(i); } depth += 1; }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(id) = field_str(obj, "id") {
                            out.push(Item {
                                id,
                                title: field_str(obj, "title").ok_or("missing title")?,
                                year: field_num(obj, "year").ok_or("missing year")? as i32,
                                kind: field_str(obj, "type").unwrap_or_else(|| "item".into()),
                                condition: field_num(obj, "condition").ok_or("missing condition")?,
                                significance: field_num(obj, "significance").ok_or("missing significance")?,
                                tags: field_tags(obj),
                                sensitivity: field_str(obj, "sensitivity").unwrap_or_else(|| "public".into()),
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() { return Err("no items found (expected {items:[...]})".into()); }
    Ok((out, select))
}
