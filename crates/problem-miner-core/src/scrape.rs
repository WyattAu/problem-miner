//! The transport seam and per-class parsers (REQ-6).
//!
//! Fetching sits behind the [`Fetcher`] trait pattern proven in
//! opphub's `opphub-scrape/src/transport.rs`: production wires
//! fetch-kit (retries, breaker, UA), tests wire [`MockFetcher`] with
//! fixture bodies — zero live HTTP in `cargo test` (need-radar AGENTS
//! rule 3 discipline). Parsers are pure functions over body text and
//! produce [`Candidate`] records in opphub's `Opportunity` shape
//! (url/title/org/description analogues).
//!
//! Verbatim discipline: candidate bodies are stored **raw** (no HTML
//! normalization) so the rubric's quotes are verbatim substrings of the
//! fetched payload (REQ-2).

pub use crate::error::Error as CoreError;

use crate::config::SourceFormat;
use serde_json::Value;

/// Errors raised by transports and parsers (opphub `ScrapeError` shape).
#[derive(Debug, thiserror::Error)]
pub enum ScrapeError {
    /// The HTTP client failed (network, timeout, breaker).
    #[error("fetch failed: {0}")]
    Fetch(#[from] fetch_kit::FetchError),
    /// The server answered with a non-success status (401/403 are
    /// "skip and record", never "retry harder" — REQ-5).
    #[error("http status {0}")]
    HttpStatus(u16),
    /// The body was not the JSON the source promised.
    #[error("json: {0}")]
    Json(String),
}

/// Anything that can produce a page body for a URL (REQ-6: one fetch
/// seam; the rate-limit and robots policy sits at this boundary).
#[async_trait::async_trait]
pub trait Fetcher: Send + Sync {
    /// Fetch `url` with `headers` and return the body as text.
    ///
    /// # Errors
    ///
    /// Transport failures and non-success statuses.
    async fn fetch_text(
        &self,
        url: &str,
        headers: &[(String, String)],
    ) -> Result<String, ScrapeError>;
}

/// The miner's User-Agent (REQ-5 names it verbatim).
pub const USER_AGENT: &str = "problem-miner (+https://forgejo.wyattau.com/WyattAu/problem-miner)";

/// Production transport over the dogfooded `fetch-kit` client (ADR-D3:
/// retries and a circuit breaker come for free).
#[derive(Debug, Clone)]
pub struct FetchKitFetcher {
    client: fetch_kit::Client,
}

impl FetchKitFetcher {
    /// A client identifying itself as [`USER_AGENT`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            client: fetch_kit::Client::builder().user_agent(USER_AGENT).build(),
        }
    }
}

impl Default for FetchKitFetcher {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl Fetcher for FetchKitFetcher {
    async fn fetch_text(
        &self,
        url: &str,
        headers: &[(String, String)],
    ) -> Result<String, ScrapeError> {
        let mut request = self.client.get(url);
        for (key, value) in headers {
            request = request.header(key, value);
        }
        let response = request.send().await.map_err(normalize_fetch_error)?;
        let status = response.status();
        if !status.is_success() {
            return Err(ScrapeError::HttpStatus(status.as_u16()));
        }
        Ok(response.text().await.map_err(fetch_kit::FetchError::from)?)
    }
}

/// Re-wrap a transport error: fetch-kit surfaces every non-success
/// status as [`fetch_kit::FetchError::StatusCode`], but the compliance
/// policy branches on the numeric status (404/410 robots = no
/// restrictions; 401/403 = public-data-only skip-and-record), so those
/// become [`ScrapeError::HttpStatus`]. Genuine transport failures (DNS,
/// TLS, timeout, 5xx posture mid-flight) stay [`ScrapeError::Fetch`] —
/// unknown posture, which is exactly what fail-closed means (REQ-5).
fn normalize_fetch_error(err: fetch_kit::FetchError) -> ScrapeError {
    match err {
        fetch_kit::FetchError::StatusCode { status, .. } => ScrapeError::HttpStatus(status),
        other => ScrapeError::Fetch(other),
    }
}

/// In-memory transport for tests: URL → fixture body (REQ-6 oracle). A
/// URL not in the map yields [`ScrapeError::HttpStatus`] 404, the same
/// shape production errors take. Records the headers each URL was last
/// fetched with so tests can assert the plumbing without a network.
#[derive(Debug, Clone, Default)]
pub struct MockFetcher {
    pages: std::collections::BTreeMap<String, String>,
    last_headers:
        std::sync::Arc<std::sync::Mutex<std::collections::BTreeMap<String, Vec<(String, String)>>>>,
}

impl MockFetcher {
    /// A mock serving exactly these bodies.
    #[must_use]
    pub fn new(pages: std::collections::BTreeMap<String, String>) -> Self {
        Self {
            pages,
            last_headers: std::sync::Arc::new(std::sync::Mutex::new(
                std::collections::BTreeMap::new(),
            )),
        }
    }

    /// Headers the last fetch of `url` carried (cloned; mutex-guarded
    /// for `&self` mutation under `async_trait`).
    #[must_use]
    pub fn last_headers(&self, url: &str) -> Option<Vec<(String, String)>> {
        let guard = self.last_headers.lock().ok()?;
        guard.get(url).cloned()
    }
}

#[async_trait::async_trait]
impl Fetcher for MockFetcher {
    async fn fetch_text(
        &self,
        url: &str,
        headers: &[(String, String)],
    ) -> Result<String, ScrapeError> {
        if let Ok(mut guard) = self.last_headers.lock() {
            guard.insert(url.to_string(), headers.to_vec());
        }
        self.pages
            .get(url)
            .cloned()
            .ok_or(ScrapeError::HttpStatus(404))
    }
}

/// One parsed problem-signal candidate — opphub's `Opportunity` shape
/// (REQ-6): `url`↔`url`, `title`↔`title`, `company`↔`org`,
/// `body`↔`description`, `anchor`↔`id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// Canonical URL of the signal (digest pointer).
    pub url: String,
    /// Title as the source states it (anchor display).
    pub title: String,
    /// Machine anchor: issue number, HN object id, or posting title.
    pub anchor: String,
    /// Company the signal is attributed to (source-declared or parsed).
    pub company: String,
    /// Raw quotable body text (comment, issue body, posting text).
    /// Verbatim — never normalized (REQ-2 substring check).
    pub body: String,
    /// Fetch date `YYYY-MM-DD` (digest pointer + ordering).
    pub fetched_on: String,
    /// Source item's own date `YYYY-MM-DD` when the source declares one
    /// (HN `created_at`, GitHub issue `created_at`); None when the
    /// source format does not declare one (Lever epoch — v1 leaves it
    /// unknown and grading applies the conservative unknown-age factor).
    pub source_date: Option<String>,
}

/// Parse one fetched body into candidates (pure; transport-free).
///
/// # Errors
///
/// [`ScrapeError::Json`] when the body is not the JSON the format
/// promised. Structural oddities (missing fields) skip entries, never
/// guess them into shape.
pub fn parse_body(
    format: SourceFormat,
    body: &str,
    company: &str,
    fetched_on: &str,
) -> Result<Vec<Candidate>, ScrapeError> {
    let json: Value = serde_json::from_str(body)
        .map_err(|e| ScrapeError::Json(format!("body is not JSON: {e}")))?;
    match format {
        SourceFormat::HnSearch => parse_hn_search(&json, company, fetched_on),
        SourceFormat::HnItem => parse_hn_item(&json, fetched_on),
        SourceFormat::GhIssues => parse_gh_issues(&json, company, fetched_on),
        SourceFormat::LeverJobs => parse_lever_jobs(&json, company, fetched_on),
    }
}

/// HN Algolia search: story hits (`title`/`story_text`/`url`) and
/// comment hits (`comment_text`/`story_title`); both point at the HN
/// permalink. Entries without quotable text are skipped.
fn parse_hn_search(
    json: &Value,
    company: &str,
    fetched_on: &str,
) -> Result<Vec<Candidate>, ScrapeError> {
    let hits = json
        .get("hits")
        .and_then(Value::as_array)
        .ok_or_else(|| ScrapeError::Json("missing hits[]".into()))?;
    let mut out = Vec::new();
    for hit in hits {
        let id = hit.get("objectID").and_then(Value::as_str).unwrap_or("");
        if id.is_empty() {
            continue;
        }
        let url = format!("https://news.ycombinator.com/item?id={id}");
        let text = hit
            .get("comment_text")
            .and_then(Value::as_str)
            .filter(|t| !t.trim().is_empty())
            .or_else(|| hit.get("story_text").and_then(Value::as_str))
            .unwrap_or("");
        if text.trim().is_empty() {
            continue;
        }
        let title = hit
            .get("story_title")
            .and_then(Value::as_str)
            .filter(|t| !t.trim().is_empty())
            .or_else(|| hit.get("title").and_then(Value::as_str))
            .unwrap_or("");
        let title = if title.trim().is_empty() {
            format!("HN {id}")
        } else {
            title.to_string()
        };
        out.push(Candidate {
            url,
            title,
            anchor: format!("hn {id}"),
            company: company.to_string(),
            body: text.to_string(),
            fetched_on: fetched_on.to_string(),
            source_date: hit
                .get("created_at")
                .and_then(Value::as_str)
                .map(|d| d.get(..10).unwrap_or(d).to_string()),
        });
    }
    Ok(out)
}

/// HN Algolia `items/<id>`: a thread plus its comment tree (used by the
/// `whoishiring` job-posting sources). For postings, the company line
/// convention is the first line before `|` or `(`; postings without a
/// company line are skipped (never guessed).
fn parse_hn_item(json: &Value, fetched_on: &str) -> Result<Vec<Candidate>, ScrapeError> {
    let id = json.get("id").and_then(Value::as_u64).unwrap_or(0);
    let mut out = Vec::new();
    let children = json
        .get("children")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for child in &children {
        let text = child
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if text.is_empty() {
            continue;
        }
        let cid = child.get("id").and_then(Value::as_u64).unwrap_or(0);
        let company = posting_company(&text).unwrap_or_default();
        if company.is_empty() {
            continue;
        }
        let first_line = text.lines().next().unwrap_or("").to_string();
        out.push(Candidate {
            url: format!("https://news.ycombinator.com/item?id={cid}"),
            title: first_line,
            anchor: format!("hn {cid} (thread {id})"),
            company,
            body: text,
            fetched_on: fetched_on.to_string(),
            source_date: json
                .get("created_at")
                .and_then(Value::as_str)
                .map(|d| d.get(..10).unwrap_or(d).to_string()),
        });
    }
    Ok(out)
}

/// Company line of a who-is-hiring posting: text before the first `|`
/// or `(` on the first line, trimmed. `None` when absent.
#[must_use]
pub fn posting_company(text: &str) -> Option<String> {
    let first = text.lines().next()?.trim();
    if first.is_empty() {
        return None;
    }
    let end = first.find(['|', '(']).unwrap_or(first.len());
    let name = first[..end].trim().to_string();
    if name.is_empty() || name.len() > 80 {
        None
    } else {
        Some(name)
    }
}

/// GitHub issues list JSON. Pull requests carry a `pull_request` key and
/// are skipped; entries without an html_url are skipped.
fn parse_gh_issues(
    json: &Value,
    company: &str,
    fetched_on: &str,
) -> Result<Vec<Candidate>, ScrapeError> {
    let issues = json
        .as_array()
        .ok_or_else(|| ScrapeError::Json("expected an issues[] array".into()))?;
    let mut out = Vec::new();
    for issue in issues {
        if issue.get("pull_request").is_some() {
            continue;
        }
        let url = match issue.get("html_url").and_then(Value::as_str) {
            Some(u) if !u.is_empty() => u.to_string(),
            _ => continue,
        };
        let number = issue.get("number").and_then(Value::as_u64).unwrap_or(0);
        let title = issue
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or("untitled");
        let body = issue.get("body").and_then(Value::as_str).unwrap_or("");
        let mut text = title.to_string();
        if !body.trim().is_empty() {
            text.push_str("\n\n");
            text.push_str(body);
        }
        out.push(Candidate {
            url,
            title: title.to_string(),
            anchor: format!("issue #{number} “{title}”"),
            company: company.to_string(),
            body: text,
            fetched_on: fetched_on.to_string(),
            source_date: issue
                .get("created_at")
                .and_then(Value::as_str)
                .map(|d| d.get(..10).unwrap_or(d).to_string()),
        });
    }
    Ok(out)
}

/// Lever public postings JSON (array of posting objects). Only
/// postings with plain-text descriptions are kept: HTML descriptions
/// would force non-verbatim quotes (REQ-2), so they are skipped.
fn parse_lever_jobs(
    json: &Value,
    company: &str,
    fetched_on: &str,
) -> Result<Vec<Candidate>, ScrapeError> {
    let jobs = json
        .as_array()
        .ok_or_else(|| ScrapeError::Json("expected a postings[] array".into()))?;
    let mut out = Vec::new();
    for job in jobs {
        let text = job
            .get("text")
            .and_then(Value::as_str)
            .filter(|t| !t.trim().is_empty())
            .or_else(|| job.get("descriptionPlain").and_then(Value::as_str))
            .unwrap_or("");
        if text.trim().is_empty() {
            continue;
        }
        let title = job
            .get("text")
            .and_then(Value::as_str)
            .map(|t| t.lines().next().unwrap_or("").to_string())
            .filter(|t| !t.trim().is_empty())
            .or_else(|| {
                job.get("name")
                    .and_then(Value::as_str)
                    .map(std::string::ToString::to_string)
            })
            .unwrap_or_else(|| "untitled posting".into());
        let url = job
            .get("hostedUrl")
            .or_else(|| job.get("applyUrl"))
            .and_then(Value::as_str)
            .unwrap_or("");
        if url.is_empty() {
            continue;
        }
        let anchor = format!("posting “{title}”");
        out.push(Candidate {
            url: url.to_string(),
            title,
            anchor,
            company: company.to_string(),
            body: text.to_string(),
            fetched_on: fetched_on.to_string(),
            // Lever declares createdAt as epoch-ms; left unknown in v1 —
            // grading applies the conservative unknown-age factor.
            source_date: None,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use std::collections::BTreeMap;

    const WHOISHIRING: &str = r#"{
      "id": 40001,
      "title": "Ask HN: Who is hiring? (December 2026)",
      "children": [
        {"id": 40011, "text": "Acme Robotics | Rust platform engineer | Berlin (hybrid)\nWe build our internal tooling from scratch: scalable ETL pipelines replacing a spreadsheet-driven manual process."},
        {"id": 40012, "text": " | no company line"},
        {"id": 40013, "text": "Globex | Data eng | Remote\nMaintaining our ETL stack is painful"}
      ]
    }"#;

    const HN_SEARCH: &str = r#"{"hits": [
      {"objectID": "381001", "story_title": "Ask HN: is there a tool that…",
       "story_text": "we built our entire ops stack in-house and it hurts"},
      {"objectID": "381002", "story_title": "Show HN", "comment_text": null},
      {"objectID": "381003", "story_title": "Launch post", "comment_text": "switched away from <b>Vendor X</b> after 2 years"}
    ]}"#;

    const GH_ISSUES: &str = r#"[
      {"number": 101, "title": "how do I ingest nested JSON?",
       "html_url": "https://github.com/acme/widget/issues/101",
       "body": "Asked three times on the forum with no answer."},
      {"number": 102, "title": "PR: bump deps",
       "html_url": "https://github.com/acme/widget/pull/102",
       "body": "", "pull_request": {"url": "https://api.github.com/repos/acme/widget/pulls/102"}}
    ]"#;

    const LEVER: &str = r#"[
      {"text": "Acme | Internal tools eng\nReplace our spreadsheet-driven QA process with scalable internal tooling",
       "hostedUrl": "https://jobs.lever.co/acme/abc"},
      {"name": "HTML-only posting", "description": "<p>build tools</p>", "hostedUrl": "https://jobs.lever.co/acme/def"}
    ]"#;

    #[test]
    fn job_posting_fixture_parses_into_opportunity_shape() {
        // REQ-6 oracle: job-posting fixtures parse into
        // Opportunity-shaped records; company parsed from the posting
        // line, postings without one skipped.
        let json: Value = serde_json::from_str(WHOISHIRING).unwrap();
        let out = parse_body(
            SourceFormat::HnItem,
            &serde_json::to_string(&json).unwrap(),
            "fallback",
            "2026-12-24",
        )
        .unwrap();
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].company, "Acme Robotics");
        assert_eq!(out[0].url, "https://news.ycombinator.com/item?id=40011");
        assert_eq!(out[0].anchor, "hn 40011 (thread 40001)");
        assert!(out[0].body.contains("internal tooling"));
        assert_eq!(out[1].company, "Globex");
    }

    #[test]
    fn hn_search_parses_stories_and_comments_skipping_empty() {
        let out = parse_body(SourceFormat::HnSearch, HN_SEARCH, "Acme", "2026-12-24").unwrap();
        assert_eq!(out.len(), 2);
        assert_eq!(
            out[0].body,
            "we built our entire ops stack in-house and it hurts"
        );
        assert_eq!(out[1].url, "https://news.ycombinator.com/item?id=381003");
    }

    #[test]
    fn gh_issues_skip_pull_requests() {
        let out = parse_body(SourceFormat::GhIssues, GH_ISSUES, "Acme", "2026-12-24").unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].anchor, "issue #101 “how do I ingest nested JSON?”");
        assert!(out[0].body.contains("no answer"));
    }

    #[test]
    fn lever_keeps_plain_text_only() {
        let out = parse_body(SourceFormat::LeverJobs, LEVER, "Acme", "2026-12-24").unwrap();
        assert_eq!(out.len(), 1);
        assert!(out[0].body.contains("spreadsheet-driven QA process"));
    }

    #[test]
    fn mock_fetcher_serves_fixtures_and_records_headers() {
        let mut pages = BTreeMap::new();
        pages.insert("https://x/api".into(), GH_ISSUES.into());
        let fetcher = MockFetcher::new(pages);
        let body = tokio::runtime::Runtime::new()
            .unwrap()
            .block_on(fetcher.fetch_text(
                "https://x/api",
                &[("Accept".into(), "application/json".into())],
            ))
            .unwrap();
        assert_eq!(body, GH_ISSUES);
        let headers = fetcher.last_headers("https://x/api").unwrap();
        assert_eq!(headers[0].0, "Accept");
        // Unknown URL → the production error shape (HttpStatus 404).
        let missing = tokio::runtime::Runtime::new()
            .unwrap()
            .block_on(fetcher.fetch_text("https://x/other", &[]));
        assert!(matches!(missing, Err(ScrapeError::HttpStatus(404))));
    }

    #[test]
    fn bad_json_is_a_named_error() {
        let err =
            parse_body(SourceFormat::GhIssues, "<html>not json</html>", "c", "d").unwrap_err();
        assert!(matches!(err, ScrapeError::Json(_)));
    }

    #[test]
    fn posting_company_extracts_first_line_token() {
        assert_eq!(
            posting_company("Acme Robotics | Rust | Berlin").as_deref(),
            Some("Acme Robotics")
        );
        assert_eq!(
            posting_company("Acme (remote) eng").as_deref(),
            Some("Acme")
        );
        assert_eq!(posting_company(""), None);
        assert_eq!(posting_company(" | nothing"), None);
    }

    #[test]
    fn fetch_kit_status_errors_normalize_to_http_status() {
        // fetch-kit surfaces every non-success status as
        // FetchError::StatusCode; the compliance policy branches on the
        // numeric status (404/410 robots = no restrictions; 401/403 =
        // public-data-only skip), so it must re-map — production used
        // to lose the status inside a generic Fetch error, which made
        // every 404 look like an unknown posture (the 2026-12-24
        // all-17-skip bug).
        for status in [404u16, 410, 401, 403, 429, 500, 503] {
            let err = normalize_fetch_error(fetch_kit::FetchError::StatusCode {
                status,
                body: "x".into(),
            });
            assert!(
                matches!(err, ScrapeError::HttpStatus(s) if s == status),
                "{status}"
            );
        }
        // Genuine transport failures stay Fetch — unknown posture,
        // which is what fail-closed keys off.
        for err in [
            fetch_kit::FetchError::Network("dns".into()),
            fetch_kit::FetchError::CircuitOpen,
        ] {
            assert!(matches!(normalize_fetch_error(err), ScrapeError::Fetch(_)));
        }
    }
}
