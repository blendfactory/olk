use crate::fetch::{FetchedLaw, SOURCE_ID};
use olk_core::error::{Error, Result};
use olk_core::model::{IngestBatch, LawRevision, ProvisionRecord, SourceDocument};
use olk_core::path::ProvisionPath;
use roxmltree::{Document, Node};

pub const PARSER_VERSION: &str = "olk-source-egov/0.1.0";
const REUSE_POLICY: &str = "PDL-1.0";
const JURISDICTION: &str = "JP";

pub fn parse_law_xml(fetched: &FetchedLaw) -> Result<IngestBatch> {
    let xml = std::str::from_utf8(&fetched.raw_xml)
        .map_err(|e| Error::msg(format!("e-Gov XML is not UTF-8: {e}")))?;
    let doc = Document::parse(xml).map_err(|e| Error::msg(format!("invalid XML: {e}")))?;
    let root = doc.root_element();

    let meta = read_metadata(root, &fetched.law_id)?;
    let law_node = find_law_node(root).ok_or_else(|| Error::msg("Law element not found"))?;
    let provisions = extract_provisions(law_node, &meta.law_id, &meta.revision_id)?;
    let references = crate::refs::extract_references(&provisions);

    Ok(IngestBatch {
        source: SourceDocument {
            source_id: SOURCE_ID.to_string(),
            request_url: fetched.request_url.clone(),
            fetched_at: fetched.fetched_at.clone(),
            source_updated_at: meta.updated.clone(),
            content_sha256: fetched.content_sha256.clone(),
            media_type: "application/xml".to_string(),
            raw_xml: fetched.raw_xml.clone(),
            parser_version: PARSER_VERSION.to_string(),
            jurisdiction: JURISDICTION.to_string(),
            reuse_policy: REUSE_POLICY.to_string(),
        },
        revision: LawRevision {
            law_id: meta.law_id,
            law_revision_id: meta.revision_id,
            law_title: meta.law_title,
            law_num: meta.law_num,
            promulgation_date: meta.promulgation_date,
            amendment_enforcement_date: meta.enforcement,
            source_updated_at: meta.updated,
            as_of: fetched.as_of.clone(),
        },
        provisions,
        references,
    })
}

struct LawMetadata {
    law_id: String,
    law_title: String,
    law_num: Option<String>,
    promulgation_date: Option<String>,
    revision_id: String,
    updated: Option<String>,
    enforcement: Option<String>,
}

fn read_metadata(root: Node<'_, '_>, fallback_law_id: &str) -> Result<LawMetadata> {
    if root.has_tag_name("law_data_response") {
        let law_id =
            child_text(root, "law_info", "law_id").unwrap_or_else(|| fallback_law_id.to_string());
        let law_num = child_text(root, "law_info", "law_num");
        let promulgation_date = child_text(root, "law_info", "promulgation_date");
        let law_title = child_text(root, "revision_info", "law_title")
            .or_else(|| find_law_node(root).and_then(law_title_from_law))
            .unwrap_or_else(|| law_id.clone());
        let revision_id = child_text(root, "revision_info", "law_revision_id")
            .unwrap_or_else(|| format!("{law_id}_unknown"));
        let updated = child_text(root, "revision_info", "updated");
        let enforcement = child_text(root, "revision_info", "amendment_enforcement_date");
        return Ok(LawMetadata {
            law_id,
            law_title,
            law_num,
            promulgation_date,
            revision_id,
            updated,
            enforcement,
        });
    }

    let law = find_law_node(root).ok_or_else(|| Error::msg("Law element not found"))?;
    let law_title = law_title_from_law(law).unwrap_or_else(|| fallback_law_id.to_string());
    let law_num = law
        .children()
        .find(|n| n.has_tag_name("LawNum"))
        .and_then(|n| n.text())
        .map(str::to_string);
    Ok(LawMetadata {
        law_id: fallback_law_id.to_string(),
        law_title,
        law_num,
        promulgation_date: None,
        revision_id: format!("{fallback_law_id}_local"),
        updated: None,
        enforcement: None,
    })
}

fn find_law_node<'a>(root: Node<'a, 'a>) -> Option<Node<'a, 'a>> {
    if root.has_tag_name("Law") {
        return Some(root);
    }
    root.descendants().find(|n| n.has_tag_name("Law"))
}

fn law_title_from_law(law: Node<'_, '_>) -> Option<String> {
    law.descendants()
        .find(|n| n.has_tag_name("LawTitle"))
        .map(collect_text)
        .filter(|s| !s.is_empty())
}

fn child_text(root: Node<'_, '_>, parent: &str, child: &str) -> Option<String> {
    root.children()
        .find(|n| n.has_tag_name(parent))
        .and_then(|n| n.children().find(|c| c.has_tag_name(child)))
        .and_then(|n| n.text())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn extract_provisions(
    law: Node<'_, '_>,
    law_id: &str,
    revision_id: &str,
) -> Result<Vec<ProvisionRecord>> {
    let body = law
        .children()
        .find(|n| n.has_tag_name("LawBody"))
        .ok_or_else(|| Error::msg("LawBody not found"))?;
    let main = body
        .children()
        .find(|n| n.has_tag_name("MainProvision"))
        .ok_or_else(|| Error::msg("MainProvision not found"))?;

    let mut out = Vec::new();
    for article in main.descendants().filter(|n| n.has_tag_name("Article")) {
        let article_num = article.attribute("Num").unwrap_or("").trim();
        if article_num.is_empty() {
            continue;
        }
        let caption = article
            .children()
            .find(|n| n.has_tag_name("ArticleCaption"))
            .map(collect_text)
            .filter(|s| !s.is_empty());
        let paragraphs: Vec<Node<'_, '_>> = article
            .children()
            .filter(|n| n.has_tag_name("Paragraph"))
            .collect();
        if paragraphs.is_empty() {
            let path = ProvisionPath::from_parts(article_num, Some("1"), None)?;
            out.push(ProvisionRecord {
                law_id: law_id.to_string(),
                law_revision_id: revision_id.to_string(),
                path: path.as_str().to_string(),
                level: "paragraph".to_string(),
                caption: caption.clone(),
                text: collect_text(article),
            });
            continue;
        }
        for paragraph in paragraphs {
            let para_num = paragraph.attribute("Num").unwrap_or("1");
            let para_path = ProvisionPath::from_parts(article_num, Some(para_num), None)?;
            out.push(ProvisionRecord {
                law_id: law_id.to_string(),
                law_revision_id: revision_id.to_string(),
                path: para_path.as_str().to_string(),
                level: "paragraph".to_string(),
                caption: caption.clone(),
                text: collect_text(paragraph),
            });
            for item in paragraph.children().filter(|n| n.has_tag_name("Item")) {
                let item_num = item.attribute("Num").unwrap_or("").trim();
                if item_num.is_empty() {
                    continue;
                }
                let item_path =
                    ProvisionPath::from_parts(article_num, Some(para_num), Some(item_num))?;
                out.push(ProvisionRecord {
                    law_id: law_id.to_string(),
                    law_revision_id: revision_id.to_string(),
                    path: item_path.as_str().to_string(),
                    level: "item".to_string(),
                    caption: caption.clone(),
                    text: collect_text(item),
                });
            }
        }
    }
    Ok(out)
}

fn collect_text(node: Node<'_, '_>) -> String {
    let mut parts = Vec::new();
    collect_text_inner(node, &mut parts);
    parts.join("")
}

fn collect_text_inner(node: Node<'_, '_>, out: &mut Vec<String>) {
    if node.is_text() {
        if let Some(text) = node.text() {
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                out.push(trimmed.to_string());
            }
        }
        return;
    }
    // Skip structural titles that only repeat the article or item number.
    if matches!(
        node.tag_name().name(),
        "ArticleTitle" | "ParagraphNum" | "ItemTitle" | "Subitem1Title" | "Subitem2Title"
    ) {
        return;
    }
    for child in node.children() {
        collect_text_inner(child, out);
    }
}

#[cfg(test)]
mod tests {
    use super::parse_law_xml;
    use crate::fetch::FetchedLaw;

    const FIXTURE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<law_data_response>
  <law_info>
    <law_id>337AC0000000134</law_id>
    <law_num>昭和三十七年法律第百三十四号</law_num>
    <promulgation_date>1962-05-15</promulgation_date>
  </law_info>
  <revision_info>
    <law_revision_id>337AC0000000134_20260521_504AC0000000048</law_revision_id>
    <law_title>不当景品類及び不当表示防止法</law_title>
    <updated>2025-12-19T17:48:32+09:00</updated>
    <amendment_enforcement_date>2026-05-21</amendment_enforcement_date>
  </revision_info>
  <law_full_text>
    <Law>
      <LawBody>
        <LawTitle>不当景品類及び不当表示防止法</LawTitle>
        <MainProvision>
          <Article Num="5">
            <ArticleCaption>（不当な表示の禁止）</ArticleCaption>
            <ArticleTitle>第五条</ArticleTitle>
            <Paragraph Num="1">
              <ParagraphNum/>
              <ParagraphSentence>
                <Sentence>事業者は、次の各号のいずれかに該当する表示をしてはならない。</Sentence>
              </ParagraphSentence>
              <Item Num="1">
                <ItemTitle>一</ItemTitle>
                <ItemSentence>
                  <Sentence>商品又は役務の品質について実際よりも著しく優良であると示す表示</Sentence>
                </ItemSentence>
              </Item>
            </Paragraph>
          </Article>
          <Article Num="12_6">
            <ArticleTitle>第十二条の六</ArticleTitle>
            <Paragraph Num="1">
              <ParagraphSentence>
                <Sentence>通信販売の申込み段階における表示義務</Sentence>
              </ParagraphSentence>
            </Paragraph>
          </Article>
          <Article Num="3">
            <ArticleTitle>第三条</ArticleTitle>
            <Paragraph>
              <ParagraphSentence>
                <Sentence>項番号のない条</Sentence>
              </ParagraphSentence>
            </Paragraph>
          </Article>
        </MainProvision>
        <SupplProvision>
          <Article Num="5">
            <ArticleTitle>第五条</ArticleTitle>
            <Paragraph Num="1">
              <ParagraphSentence>
                <Sentence>附則の第五条は索引しない</Sentence>
              </ParagraphSentence>
            </Paragraph>
          </Article>
        </SupplProvision>
      </LawBody>
    </Law>
  </law_full_text>
</law_data_response>
"#;

    fn fetched() -> FetchedLaw {
        FetchedLaw {
            law_id: "337AC0000000134".into(),
            request_url: "https://example.test/law".into(),
            fetched_at: "2027-01-01T00:00:00Z".into(),
            raw_xml: FIXTURE.as_bytes().to_vec(),
            content_sha256: "unused".into(),
            as_of: None,
        }
    }

    #[test]
    fn generates_article_paragraph_and_item_paths() {
        let batch = parse_law_xml(&fetched()).unwrap();
        let paths: Vec<_> = batch.provisions.iter().map(|p| p.path.as_str()).collect();
        assert!(paths.contains(&"art5/para1"));
        assert!(paths.contains(&"art5/para1/item1"));
        assert!(paths.contains(&"art12_6/para1"));
        assert!(paths.contains(&"art3/para1"));
        assert!(!batch
            .provisions
            .iter()
            .any(|p| p.text.contains("附則の第五条")));
    }
}
