use olk_core::error::{Error, Result};
use sha2::{Digest, Sha256};
use std::thread;
use std::time::Duration;

pub const SOURCE_ID: &str = "jp-egov-laws-api-v2";
const USER_AGENT: &str = "olk/0.1 (+https://github.com/blendfactory/olk)";
const BASE: &str = "https://laws.e-gov.go.jp/api/2/law_data";

#[derive(Clone, Debug)]
pub struct FetchOptions {
    pub as_of: Option<String>,
}

#[derive(Clone, Debug)]
pub struct FetchedLaw {
    pub law_id: String,
    pub request_url: String,
    pub fetched_at: String,
    pub raw_xml: Vec<u8>,
    pub content_sha256: String,
    pub as_of: Option<String>,
}

pub fn fetch_law(law_id: &str, options: &FetchOptions) -> Result<FetchedLaw> {
    let mut url = format!("{BASE}/{law_id}?response_format=xml&law_full_text_format=xml");
    if let Some(as_of) = &options.as_of {
        url.push_str("&asof=");
        url.push_str(as_of);
    }

    let client = reqwest::blocking::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| Error::msg(format!("failed to build HTTP client: {e}")))?;

    let mut last_err = None;
    for attempt in 0..3 {
        if attempt > 0 {
            thread::sleep(Duration::from_millis(400 * attempt as u64));
        }
        match client.get(&url).send() {
            Ok(response) => {
                let status = response.status();
                if !status.is_success() {
                    last_err = Some(format!("e-Gov returned HTTP {status} for {url}"));
                    continue;
                }
                let raw_xml = response
                    .bytes()
                    .map_err(|e| Error::msg(format!("failed to read e-Gov body: {e}")))?
                    .to_vec();
                let content_sha256 = hex_sha256(&raw_xml);
                let fetched_at = chrono::Utc::now().to_rfc3339();
                return Ok(FetchedLaw {
                    law_id: law_id.to_string(),
                    request_url: url,
                    fetched_at,
                    raw_xml,
                    content_sha256,
                    as_of: options.as_of.clone(),
                });
            }
            Err(err) => last_err = Some(err.to_string()),
        }
    }
    Err(Error::msg(last_err.unwrap_or_else(|| {
        format!("failed to fetch {law_id} from e-Gov")
    })))
}

fn hex_sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
