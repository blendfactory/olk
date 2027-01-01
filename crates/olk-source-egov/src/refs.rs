//! Same-law citation extraction for Japanese statute text.
//!
//! This parser understands kanji article numbers, branch numbers, paragraphs,
//! items, and relative citations such as 前項 and 同条. It is an e-Gov adapter
//! concern, not a core schema rule.

use olk_core::model::{ProvisionRecord, ReferenceEdge};
use std::collections::HashSet;

#[derive(Clone, Debug)]
struct CiteContext {
    articles: Vec<String>,
    article: String,
    paragraph: String,
    item: Option<String>,
}

pub fn extract_references(provisions: &[ProvisionRecord]) -> Vec<ReferenceEdge> {
    let mut articles = Vec::new();
    for provision in provisions {
        if let Some(article) = article_token(&provision.path) {
            if articles.last() != Some(&article) {
                articles.push(article);
            }
        }
    }
    let known: HashSet<String> = provisions.iter().map(|p| p.path.clone()).collect();
    let mut edges = Vec::new();
    let mut seen = HashSet::new();
    for provision in provisions {
        let Some((article, paragraph, item)) = split_path(&provision.path) else {
            continue;
        };
        let ctx = CiteContext {
            articles: articles.clone(),
            article,
            paragraph,
            item,
        };
        for (to_path, kind) in citations_in(&provision.text, &ctx) {
            if !target_exists(&to_path, &known) {
                continue;
            }
            let key = (provision.path.clone(), to_path.clone(), kind.to_string());
            if seen.insert(key) {
                edges.push(ReferenceEdge {
                    law_id: provision.law_id.clone(),
                    law_revision_id: provision.law_revision_id.clone(),
                    from_path: provision.path.clone(),
                    to_path,
                    kind: kind.to_string(),
                });
            }
        }
    }
    edges
}

fn citations_in(text: &str, ctx: &CiteContext) -> Vec<(String, &'static str)> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    let mut last: Option<String> = None;
    while i < chars.len() {
        if starts_with(&chars[i..], "から")
            || starts_with(&chars[i..], "又は")
            || starts_with(&chars[i..], "若しくは")
            || starts_with(&chars[i..], "及び")
            || starts_with(&chars[i..], "並びに")
        {
            let skip = if starts_with(&chars[i..], "若しくは") || starts_with(&chars[i..], "並びに")
            {
                3
            } else {
                2
            };
            if let Some(prev) = last.clone() {
                if let Some((consumed, path)) = continued_citation(&chars[i + skip..], &prev) {
                    out.push((path.clone(), "explicit"));
                    last = Some(path);
                    i += skip + consumed;
                    continue;
                }
            }
        }
        if i > 0 && (is_other_law_marker(chars[i - 1]) || chars[i - 1] == '号') {
            if let Some((consumed, _, _)) = match_citation(&chars[i..], ctx) {
                i += consumed.max(1);
            } else {
                i += 1;
            }
            continue;
        }
        if let Some((consumed, path, kind)) = match_citation(&chars[i..], ctx) {
            let kind = if followed_by_mutatis(&chars[i + consumed..]) {
                "mutatis_mutandis"
            } else {
                kind
            };
            last = Some(path.clone());
            out.push((path, kind));
            i += consumed.max(1);
            continue;
        }
        i += 1;
    }
    out
}

fn match_citation(chars: &[char], ctx: &CiteContext) -> Option<(usize, String, &'static str)> {
    if starts_with(chars, "前条") {
        let prev = neighbor_article(ctx, -1)?;
        let (extra, path) = trailing_para_item(chars, 2, &prev, None);
        return Some((2 + extra, path, "relative"));
    }
    if starts_with(chars, "次条") {
        let next = neighbor_article(ctx, 1)?;
        let (extra, path) = trailing_para_item(chars, 2, &next, None);
        return Some((2 + extra, path, "relative"));
    }
    if starts_with(chars, "同条") {
        let (extra, path) = trailing_para_item(chars, 2, &ctx.article, None);
        return Some((2 + extra, path, "relative"));
    }
    if starts_with(chars, "前項") {
        let para = neighbor_paragraph(&ctx.paragraph, -1)?;
        let (extra, path) = trailing_item(chars, 2, &ctx.article, &para);
        return Some((2 + extra, path, "relative"));
    }
    if starts_with(chars, "次項") {
        let para = neighbor_paragraph(&ctx.paragraph, 1)?;
        let (extra, path) = trailing_item(chars, 2, &ctx.article, &para);
        return Some((2 + extra, path, "relative"));
    }
    if starts_with(chars, "同項") {
        let (extra, path) = trailing_item(chars, 2, &ctx.article, &ctx.paragraph);
        return Some((2 + extra, path, "relative"));
    }
    if starts_with(chars, "前号") {
        let item = neighbor_item(ctx.item.as_deref(), -1)?;
        return Some((
            2,
            format!("art{}/para{}/item{item}", ctx.article, ctx.paragraph),
            "relative",
        ));
    }
    if starts_with(chars, "次号") {
        let item = neighbor_item(ctx.item.as_deref(), 1)?;
        return Some((
            2,
            format!("art{}/para{}/item{item}", ctx.article, ctx.paragraph),
            "relative",
        ));
    }
    if starts_with(chars, "同号") {
        let item = ctx.item.clone()?;
        return Some((
            2,
            format!("art{}/para{}/item{item}", ctx.article, ctx.paragraph),
            "relative",
        ));
    }
    if chars.first() == Some(&'第') {
        return match_explicit(chars, ctx);
    }
    None
}

fn match_explicit(chars: &[char], ctx: &CiteContext) -> Option<(usize, String, &'static str)> {
    let (n1, used1) = parse_number(&chars[1..])?;
    let mut idx = 1 + used1;
    if chars.get(idx) == Some(&'条') {
        let mut article = n1.to_string();
        idx += 1;
        while chars.get(idx) == Some(&'の') {
            if let Some((branch, used)) = parse_number(&chars[idx + 1..]) {
                article = format!("{article}_{branch}");
                idx += 1 + used;
            } else {
                break;
            }
        }
        let (extra, path) = trailing_para_item(chars, idx, &article, None);
        return Some((idx + extra, path, "explicit"));
    }
    if chars.get(idx) == Some(&'項') {
        let para = n1.to_string();
        idx += 1;
        let (extra, path) = trailing_item(chars, idx, &ctx.article, &para);
        return Some((idx + extra, path, "explicit"));
    }
    if chars.get(idx) == Some(&'号') {
        return Some((
            idx + 1,
            format!("art{}/para{}/item{n1}", ctx.article, ctx.paragraph),
            "explicit",
        ));
    }
    None
}

fn trailing_para_item(
    chars: &[char],
    start: usize,
    article: &str,
    paragraph: Option<&str>,
) -> (usize, String) {
    let mut idx = start;
    let mut para = paragraph.map(str::to_string);
    if chars.get(idx) == Some(&'第') {
        if let Some((n, used)) = parse_number(&chars[idx + 1..]) {
            if chars.get(idx + 1 + used) == Some(&'項') {
                para = Some(n.to_string());
                idx += 2 + used;
            }
        }
    }
    let paragraph = para.unwrap_or_else(|| "1".to_string());
    let (extra, path) = trailing_item(chars, idx, article, &paragraph);
    if paragraph == "1" && extra == 0 && chars.get(start) != Some(&'第') {
        // Article-only citation stays at the article path.
        if start == idx {
            return (0, format!("art{article}"));
        }
    }
    (idx - start + extra, path)
}

fn trailing_item(chars: &[char], start: usize, article: &str, paragraph: &str) -> (usize, String) {
    if chars.get(start) == Some(&'第') {
        if let Some((n, used)) = parse_number(&chars[start + 1..]) {
            if chars.get(start + 1 + used) == Some(&'号') {
                return (2 + used, format!("art{article}/para{paragraph}/item{n}"));
            }
        }
    }
    (0, format!("art{article}/para{paragraph}"))
}

fn continued_citation(chars: &[char], previous: &str) -> Option<(usize, String)> {
    if chars.first() != Some(&'第') {
        return None;
    }
    let (n, used) = parse_number(&chars[1..])?;
    let marker = chars.get(1 + used)?;
    let (article, paragraph, _) = split_path(previous)?;
    if *marker == '項' {
        return Some((2 + used, format!("art{article}/para{n}")));
    }
    if *marker == '号' {
        return Some((2 + used, format!("art{article}/para{paragraph}/item{n}")));
    }
    None
}

fn followed_by_mutatis(chars: &[char]) -> bool {
    let window: String = chars.iter().take(16).collect();
    window.contains("準用")
}

fn neighbor_article(ctx: &CiteContext, delta: isize) -> Option<String> {
    let idx = ctx.articles.iter().position(|a| a == &ctx.article)?;
    let next = idx as isize + delta;
    if next < 0 {
        return None;
    }
    ctx.articles.get(next as usize).cloned()
}

fn neighbor_paragraph(paragraph: &str, delta: isize) -> Option<String> {
    let current: isize = paragraph.parse().ok()?;
    let next = current + delta;
    if next < 1 {
        return None;
    }
    Some(next.to_string())
}

fn neighbor_item(item: Option<&str>, delta: isize) -> Option<String> {
    let current: isize = item?.parse().ok()?;
    let next = current + delta;
    if next < 1 {
        return None;
    }
    Some(next.to_string())
}

fn target_exists(path: &str, known: &HashSet<String>) -> bool {
    if known.contains(path) {
        return true;
    }
    let prefix = format!("{path}/");
    known.iter().any(|candidate| {
        candidate.starts_with(&prefix) || path.starts_with(&format!("{candidate}/")) || {
            // Article-only targets resolve if any paragraph of that article exists.
            candidate.starts_with(&format!("{path}/"))
        }
    })
}

fn article_token(path: &str) -> Option<String> {
    path.strip_prefix("art")?
        .split('/')
        .next()
        .map(str::to_string)
}

fn split_path(path: &str) -> Option<(String, String, Option<String>)> {
    let mut parts = path.split('/');
    let article = parts.next()?.strip_prefix("art")?.to_string();
    let paragraph = parts
        .next()
        .and_then(|p| p.strip_prefix("para"))
        .unwrap_or("1")
        .to_string();
    let item = parts
        .next()
        .and_then(|p| p.strip_prefix("item"))
        .map(str::to_string);
    Some((article, paragraph, item))
}

fn is_other_law_marker(c: char) -> bool {
    matches!(c, '法' | '律' | '令' | '則' | ')' | '）')
}

fn starts_with(chars: &[char], prefix: &str) -> bool {
    let prefix: Vec<char> = prefix.chars().collect();
    chars.len() >= prefix.len() && chars[..prefix.len()] == prefix
}

fn parse_number(chars: &[char]) -> Option<(u32, usize)> {
    if chars.first().is_some_and(|c| c.is_ascii_digit()) {
        let mut n = 0u32;
        let mut used = 0;
        while let Some(c) = chars.get(used) {
            if let Some(d) = c.to_digit(10) {
                n = n.saturating_mul(10).saturating_add(d);
                used += 1;
            } else {
                break;
            }
        }
        return (used > 0).then_some((n, used));
    }
    parse_kanji_number(chars)
}

fn parse_kanji_number(chars: &[char]) -> Option<(u32, usize)> {
    let mut total = 0u32;
    let mut current = 0u32;
    let mut used = 0;
    let mut saw = false;
    while let Some(c) = chars.get(used) {
        if let Some(d) = kanji_digit(*c) {
            current = d;
            saw = true;
            used += 1;
            continue;
        }
        let unit = match c {
            '十' => 10,
            '百' => 100,
            '千' => 1000,
            _ => break,
        };
        let base = if current == 0 { 1 } else { current };
        total += base * unit;
        current = 0;
        saw = true;
        used += 1;
    }
    if !saw {
        return None;
    }
    Some((total + current, used))
}

fn kanji_digit(c: char) -> Option<u32> {
    Some(match c {
        '〇' | '零' => 0,
        '一' => 1,
        '二' => 2,
        '三' => 3,
        '四' => 4,
        '五' => 5,
        '六' => 6,
        '七' => 7,
        '八' => 8,
        '九' => 9,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::extract_references;
    use olk_core::model::ProvisionRecord;

    fn provision(path: &str, text: &str) -> ProvisionRecord {
        ProvisionRecord {
            law_id: "351AC0000000057".into(),
            law_revision_id: "rev".into(),
            path: path.into(),
            level: if path.contains("/item") {
                "item".into()
            } else {
                "paragraph".into()
            },
            caption: None,
            text: text.into(),
        }
    }

    #[test]
    fn extracts_explicit_relative_and_mutatis_citations() {
        let provisions = vec![
            provision("art3/para1", "第三条の本文"),
            provision("art4/para1", "前条の規定により処分する。"),
            provision("art4/para2", "前項の規定は、これを準用する。"),
            provision("art12_6/para1", "第三条第一項第二号に掲げる事項"),
            provision("art12_6/para1/item2", "同項第二号の例による。"),
            provision("art5/para1", "第五条"),
            provision("art5/para1/item2", "第二号"),
        ];
        let edges = extract_references(&provisions);
        assert!(edges
            .iter()
            .any(|e| e.from_path == "art4/para1" && e.to_path == "art3"));
        assert!(edges.iter().any(|e| {
            e.from_path == "art4/para2" && e.to_path == "art4/para1" && e.kind == "mutatis_mutandis"
        }));
        assert!(edges
            .iter()
            .any(|e| { e.from_path == "art12_6/para1" && e.to_path == "art3/para1/item2" }));
        assert!(edges.iter().any(|e| {
            e.from_path == "art12_6/para1/item2" && e.to_path == "art12_6/para1/item2"
                || e.from_path == "art12_6/para1/item2" && e.to_path == "art12_6/para1"
        }));
    }

    #[test]
    fn skips_citations_inside_other_law_names() {
        let provisions = vec![
            provision("art3/para1", "本文"),
            provision("art10/para1", "法律第五十九号第三条の規定"),
            provision(
                "art26/para1/item7",
                "弁護士法（昭和二十四年法律第二百五号）第三条第一項に規定する役務",
            ),
        ];
        let edges = extract_references(&provisions);
        assert!(!edges.iter().any(|e| e.to_path.starts_with("art3")));
        assert!(!edges.iter().any(|e| e.to_path.contains("item59")));
    }

    #[test]
    fn extracts_bare_paragraph_citation() {
        let provisions = vec![
            provision("art54_3/para3", "本文"),
            provision("art54_3/para5/item2", "第三項に規定する記録"),
        ];
        let edges = extract_references(&provisions);
        assert!(edges.iter().any(|e| e.to_path == "art54_3/para3"));
    }

    #[test]
    fn parses_branch_article_numbers() {
        let provisions = vec![
            provision("art12_6/para1", "本文"),
            provision("art13/para1", "第十二条の六の規定により表示する。"),
            provision("art58_13_2/para1", "本文"),
            provision("art70/para1", "第五十八条の十三の二第一項の規定"),
        ];
        let edges = extract_references(&provisions);
        assert!(edges.iter().any(|e| e.to_path == "art12_6"));
        assert!(edges.iter().any(|e| e.to_path == "art58_13_2/para1"));
    }

    #[test]
    fn continues_item_ranges_on_the_cited_paragraph() {
        let provisions = vec![
            provision("art34/para1/item5", "本文"),
            provision(
                "art58_21/para1",
                "第三十四条第一項第二号から第五号までに掲げる事項",
            ),
        ];
        let edges = extract_references(&provisions);
        assert!(edges.iter().any(|e| e.to_path == "art34/para1/item5"));
        assert!(!edges.iter().any(|e| e.to_path == "art58_21/para1/item5"));
    }
}
