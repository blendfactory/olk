use std::collections::BTreeSet;
use unicode_normalization::UnicodeNormalization;

pub fn normalize(input: &str) -> String {
    input
        .nfkc()
        .flat_map(|c| c.to_lowercase())
        .filter(|c| !c.is_whitespace())
        .collect()
}

pub fn trigrams(input: &str) -> BTreeSet<String> {
    let chars: Vec<char> = normalize(input).chars().collect();
    let mut out = BTreeSet::new();
    if chars.len() < 3 {
        if !chars.is_empty() {
            out.insert(chars.iter().collect());
        }
        return out;
    }
    for window in chars.windows(3) {
        out.insert(window.iter().collect());
    }
    out
}

pub fn trigram_coverage(needle: &str, haystack: &str) -> f32 {
    let needle_grams = trigrams(needle);
    if needle_grams.is_empty() {
        return 0.0;
    }
    let haystack_grams = trigrams(haystack);
    let hit = needle_grams.intersection(&haystack_grams).count() as f32;
    hit / needle_grams.len() as f32
}

pub fn longest_common_substring_len(a: &str, b: &str) -> usize {
    let a: Vec<char> = normalize(a).chars().collect();
    let b: Vec<char> = normalize(b).chars().collect();
    if a.is_empty() || b.is_empty() {
        return 0;
    }
    let mut prev = vec![0usize; b.len() + 1];
    let mut best = 0usize;
    for ca in &a {
        let mut cur = vec![0usize; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            if ca == cb {
                cur[j + 1] = prev[j] + 1;
                if cur[j + 1] > best {
                    best = cur[j + 1];
                }
            }
        }
        prev = cur;
    }
    best
}

pub fn snippet(text: &str, max_chars: usize) -> String {
    let trimmed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = trimmed.chars();
    let taken: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{taken}…")
    } else {
        taken
    }
}

pub fn fts_or_query(query: &str, max_terms: usize) -> Option<String> {
    let grams: Vec<String> = trigrams(query).into_iter().collect();
    if grams.is_empty() {
        return None;
    }
    let selected = if grams.len() <= max_terms {
        grams
    } else {
        let step = grams.len() as f32 / max_terms as f32;
        (0..max_terms)
            .map(|i| grams[((i as f32) * step).floor() as usize].clone())
            .collect()
    };
    let terms: Vec<String> = selected
        .into_iter()
        .map(|g| format!("\"{}\"", g.replace('"', "")))
        .collect();
    Some(terms.join(" OR "))
}
