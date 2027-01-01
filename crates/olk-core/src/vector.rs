use std::collections::HashMap;

pub const RRF_K: f32 = 60.0;

pub fn cosine(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }
    let mut dot = 0.0f32;
    let mut na = 0.0f32;
    let mut nb = 0.0f32;
    for (x, y) in a.iter().zip(b.iter()) {
        dot += x * y;
        na += x * x;
        nb += y * y;
    }
    let denom = na.sqrt() * nb.sqrt();
    if denom == 0.0 {
        0.0
    } else {
        dot / denom
    }
}

pub fn encode_f32(values: &[f32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(values.len() * 4);
    for value in values {
        out.extend_from_slice(&value.to_le_bytes());
    }
    out
}

pub fn decode_f32(bytes: &[u8]) -> Vec<f32> {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|chunk| f32::from_le_bytes(*chunk))
        .collect()
}

/// Reciprocal rank fusion. `rank` is 1-based.
pub fn rrf_fuse<K: Eq + Ord + std::hash::Hash + Clone>(lists: &[Vec<K>], k: f32) -> Vec<(K, f32)> {
    let mut scores: HashMap<K, f32> = HashMap::new();
    for list in lists {
        for (idx, key) in list.iter().enumerate() {
            let rank = (idx + 1) as f32;
            *scores.entry(key.clone()).or_insert(0.0) += 1.0 / (k + rank);
        }
    }
    let mut ranked: Vec<(K, f32)> = scores.into_iter().collect();
    ranked.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0))
    });
    ranked
}

#[cfg(test)]
mod tests {
    use super::{cosine, decode_f32, encode_f32, rrf_fuse};

    #[test]
    fn cosine_identical_vectors_is_one() {
        let v = vec![0.2, 0.4, 0.4];
        assert!((cosine(&v, &v) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn blob_roundtrip_preserves_values() {
        let v = vec![1.0, -2.5, 0.25];
        assert_eq!(decode_f32(&encode_f32(&v)), v);
    }

    #[test]
    fn rrf_prefers_items_that_rank_well_in_multiple_lists() {
        let fused = rrf_fuse(&[vec!["a", "b", "c"], vec!["a", "c", "d"]], 60.0);
        assert_eq!(fused[0].0, "a");
        assert!(fused.iter().position(|(k, _)| *k == "c").unwrap() < 3);
    }
}
