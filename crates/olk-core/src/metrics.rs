use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct RecallCounts {
    pub must_found: usize,
    pub must_total: usize,
    pub should_found: usize,
    pub should_total: usize,
}

impl RecallCounts {
    pub fn must_recall(&self) -> Option<f32> {
        ratio(self.must_found, self.must_total)
    }

    pub fn should_recall(&self) -> Option<f32> {
        ratio(self.should_found, self.should_total)
    }

    pub fn add(&mut self, other: &RecallCounts) {
        self.must_found += other.must_found;
        self.must_total += other.must_total;
        self.should_found += other.should_found;
        self.should_total += other.should_total;
    }
}

pub fn ratio(found: usize, total: usize) -> Option<f32> {
    if total == 0 {
        None
    } else {
        Some(found as f32 / total as f32)
    }
}

/// Count gold provisions whose `(law_id, path)` appears in `retrieved`.
pub fn case_recall(
    gold: &[(String, String, String)],
    retrieved: &[(String, String)],
) -> RecallCounts {
    let retrieved: std::collections::HashSet<(&str, &str)> = retrieved
        .iter()
        .map(|(law_id, path)| (law_id.as_str(), path.as_str()))
        .collect();
    let mut counts = RecallCounts::default();
    for (law_id, path, level) in gold {
        let hit = retrieved.contains(&(law_id.as_str(), path.as_str()));
        match level.as_str() {
            "must" => {
                counts.must_total += 1;
                if hit {
                    counts.must_found += 1;
                }
            }
            "should" => {
                counts.should_total += 1;
                if hit {
                    counts.should_found += 1;
                }
            }
            _ => {}
        }
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::{case_recall, RecallCounts};

    #[test]
    fn must_recall_counts_exact_path_hits() {
        let gold = vec![
            ("L1".into(), "art5/para1/item1".into(), "must".into()),
            ("L1".into(), "art5/para1/item2".into(), "must".into()),
            ("L1".into(), "art7/para2".into(), "should".into()),
        ];
        let retrieved = vec![
            ("L1".into(), "art5/para1/item1".into()),
            ("L1".into(), "art7/para2".into()),
        ];
        let counts = case_recall(&gold, &retrieved);
        assert_eq!(
            counts,
            RecallCounts {
                must_found: 1,
                must_total: 2,
                should_found: 1,
                should_total: 1,
            }
        );
        assert_eq!(counts.must_recall(), Some(0.5));
        assert_eq!(counts.should_recall(), Some(1.0));
    }

    #[test]
    fn empty_should_set_has_no_should_recall() {
        let gold = vec![("L1".into(), "art1/para1".into(), "must".into())];
        let counts = case_recall(&gold, &[]);
        assert_eq!(counts.must_recall(), Some(0.0));
        assert_eq!(counts.should_recall(), None);
    }
}
