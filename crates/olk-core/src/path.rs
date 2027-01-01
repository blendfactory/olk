use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::fmt;

/// OLK provision path: `artN`, `artN/paraN`, or `artN/paraN/itemN`.
///
/// Branch numbers use `artN_M`. Item numbers keep the source `Num` token,
/// including range values such as `1:2`.
#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct ProvisionPath(String);

impl ProvisionPath {
    pub fn parse(raw: &str) -> Result<Self> {
        let raw = raw.trim();
        if raw.is_empty() {
            return Err(Error::msg("provision path is empty"));
        }
        let parts: Vec<&str> = raw.split('/').collect();
        if parts.is_empty() || parts.len() > 3 {
            return Err(Error::msg(format!("invalid provision path: {raw}")));
        }
        if !is_article_token(parts[0]) {
            return Err(Error::msg(format!("invalid article token in path: {raw}")));
        }
        if parts.len() >= 2 && !is_para_token(parts[1]) {
            return Err(Error::msg(format!(
                "invalid paragraph token in path: {raw}"
            )));
        }
        if parts.len() == 3 && !is_item_token(parts[2]) {
            return Err(Error::msg(format!("invalid item token in path: {raw}")));
        }
        Ok(Self(raw.to_string()))
    }

    pub fn from_parts(article: &str, paragraph: Option<&str>, item: Option<&str>) -> Result<Self> {
        let mut path = format!("art{}", normalize_num(article));
        let para = paragraph
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("1");
        path.push_str("/para");
        path.push_str(&normalize_num(para));
        if let Some(item) = item.map(str::trim).filter(|s| !s.is_empty()) {
            path.push_str("/item");
            path.push_str(&normalize_num(item));
        }
        Self::parse(&path)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn article_path(&self) -> &str {
        self.0.split('/').next().unwrap_or(&self.0)
    }
}

impl fmt::Display for ProvisionPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn normalize_num(raw: &str) -> String {
    raw.trim().replace('-', "_")
}

fn is_article_token(token: &str) -> bool {
    token.strip_prefix("art").map(is_num_token).unwrap_or(false)
}

fn is_para_token(token: &str) -> bool {
    token
        .strip_prefix("para")
        .map(is_num_token)
        .unwrap_or(false)
}

fn is_item_token(token: &str) -> bool {
    token
        .strip_prefix("item")
        .map(is_item_num_token)
        .unwrap_or(false)
}

fn is_num_token(token: &str) -> bool {
    if token.is_empty() {
        return false;
    }
    let mut parts = token.split('_');
    parts.all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

fn is_item_num_token(token: &str) -> bool {
    if token.is_empty() {
        return false;
    }
    token
        .chars()
        .all(|c| c.is_ascii_digit() || c == '_' || c == ':')
}

#[cfg(test)]
mod tests {
    use super::ProvisionPath;

    #[test]
    fn builds_paths_with_default_paragraph() {
        let path = ProvisionPath::from_parts("5", None, None).unwrap();
        assert_eq!(path.as_str(), "art5/para1");
    }

    #[test]
    fn builds_branch_and_item_paths() {
        let path = ProvisionPath::from_parts("12_6", Some("2"), Some("1")).unwrap();
        assert_eq!(path.as_str(), "art12_6/para2/item1");
        let ranged = ProvisionPath::from_parts("7", Some("1"), Some("1:2")).unwrap();
        assert_eq!(ranged.as_str(), "art7/para1/item1:2");
    }

    #[test]
    fn rejects_unknown_grammar() {
        assert!(ProvisionPath::parse("article5").is_err());
        assert!(ProvisionPath::parse("art5/para1/item1/extra").is_err());
    }
}
