use olk_core::model::{IngestBatch, LawRevision, ProvisionRecord, SourceDocument, PARSER_VERSION};
use olk_core::store::Store;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[test]
fn mcp_initialize_list_and_call_without_model() {
    let dir = tempfile_dir();
    let db = dir.join("olk.db");
    seed_store(&db);

    let issues = repo_root().join("issues");
    let mut child = Command::new(env!("CARGO_BIN_EXE_olk"))
        .args([
            "--db",
            db.to_str().unwrap(),
            "--issues",
            issues.to_str().unwrap(),
            "--model-cache",
            dir.join("missing-models").to_str().unwrap(),
            "mcp",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start olk mcp");

    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());

    write_msg(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": {"name": "olk-test", "version": "0"}
            }
        }),
    );
    let initialized = read_msg(&mut stdout);
    assert_eq!(initialized["id"], 1);
    let instructions = initialized["result"]["instructions"].as_str().unwrap_or("");
    assert!(
        instructions.contains("does not provide legal advice"),
        "server instructions should say OLK is not legal advice: {initialized}"
    );

    write_msg(
        &mut stdin,
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
    );

    write_msg(
        &mut stdin,
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
    );
    let listed = read_msg(&mut stdout);
    let names: Vec<&str> = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"search"));
    assert!(names.contains(&"show"));
    assert!(names.contains(&"get_issue"));

    write_msg(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "show",
                "arguments": {"law_id": "351AC0000000057", "path": "art12_6/para1"}
            }
        }),
    );
    let shown = tool_json(&read_msg(&mut stdout));
    assert_eq!(shown["law_id"], "351AC0000000057");
    assert!(shown["provisions"][0]["text"]
        .as_str()
        .unwrap()
        .contains("最終確認"));
    assert!(shown["source_url"]
        .as_str()
        .unwrap()
        .contains("laws.e-gov.go.jp"));
    assert_eq!(
        shown["egov_url"],
        "https://laws.e-gov.go.jp/law/351AC0000000057"
    );
    assert!(shown["disclaimer"]
        .as_str()
        .unwrap()
        .contains("does not provide legal advice"));

    write_msg(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": {
                "name": "get_issue",
                "arguments": {"id": "tokusho-mail-final-confirmation"}
            }
        }),
    );
    let issue = tool_json(&read_msg(&mut stdout));
    assert_eq!(issue["issue"]["id"], "tokusho-mail-final-confirmation");
    assert!(!issue["issue"]["sources"].as_array().unwrap().is_empty());
    assert!(issue["issue"]["sources"][0]["url"]
        .as_str()
        .unwrap()
        .starts_with("https://"));

    write_msg(
        &mut stdin,
        json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "tools/call",
            "params": {
                "name": "search",
                "arguments": {
                    "query": "最終確認画面に合計金額を出す",
                    "top_k": 5,
                    "law_ids": ["351AC0000000057"]
                }
            }
        }),
    );
    let searched = tool_json(&read_msg(&mut stdout));
    let hits = searched["hits"].as_array().unwrap();
    assert!(
        !hits.is_empty(),
        "search should return cited hits: {searched}"
    );
    assert_eq!(hits[0]["law_id"], "351AC0000000057");
    assert!(hits[0]["egov_url"]
        .as_str()
        .unwrap()
        .starts_with("https://laws.e-gov.go.jp/law/"));
    assert!(hits[0]["source_url"]
        .as_str()
        .unwrap()
        .starts_with("https://"));

    let _ = child.kill();
    let _ = child.wait();
}

fn seed_store(db: &Path) {
    let raw = b"<law>fixture</law>";
    let mut hasher = Sha256::new();
    hasher.update(raw);
    let hash = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    let mut store = Store::open(db).unwrap();
    store
        .ingest(&IngestBatch {
            source: SourceDocument {
                source_id: "egov".into(),
                request_url: "https://laws.e-gov.go.jp/api/2/law_data/351AC0000000057".into(),
                fetched_at: "2027-01-01T00:00:00Z".into(),
                source_updated_at: None,
                content_sha256: hash,
                media_type: "application/xml".into(),
                raw_xml: raw.to_vec(),
                parser_version: PARSER_VERSION.into(),
                jurisdiction: "JP".into(),
                reuse_policy: "PDL-1.0".into(),
            },
            references: vec![],
            revision: LawRevision {
                law_id: "351AC0000000057".into(),
                law_revision_id: "351AC0000000057_fixture".into(),
                law_title: "特定商取引に関する法律".into(),
                law_num: None,
                promulgation_date: None,
                amendment_enforcement_date: None,
                source_updated_at: None,
                as_of: None,
            },
            provisions: vec![ProvisionRecord {
                law_id: "351AC0000000057".into(),
                law_revision_id: "351AC0000000057_fixture".into(),
                path: "art12_6/para1".into(),
                level: "paragraph".into(),
                caption: Some("最終確認画面".into()),
                text: "最終確認画面に合計金額を表示する。".into(),
            }],
        })
        .unwrap();
}

fn write_msg(stdin: &mut impl Write, value: Value) {
    writeln!(stdin, "{value}").unwrap();
    stdin.flush().unwrap();
}

fn read_msg(stdout: &mut impl BufRead) -> Value {
    let mut line = String::new();
    stdout.read_line(&mut line).unwrap();
    serde_json::from_str(&line).unwrap_or_else(|e| panic!("invalid MCP line {line:?}: {e}"))
}

fn tool_json(message: &Value) -> Value {
    let text = message["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_else(|| panic!("tool result missing text: {message}"));
    serde_json::from_str(text).unwrap()
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn tempfile_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "olk-mcp-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
