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
    /// The body was not the HTML the source promised.
    #[error("html: {0}")]
    Html(String),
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
    /// Item's own hard close/deadline date `YYYY-MM-DD` when the source
    /// declares one (tender `tenderPeriod.endDate`); None otherwise.
    /// Feeds the expired-skip and the tender time_to_money rule
    /// (2026-12-26). Additive field — old fixtures parse as None.
    pub deadline: Option<String>,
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
    if format == SourceFormat::CompaniesHouseHtml {
        return parse_companies_house_html(body, fetched_on);
    }
    let json: Value = serde_json::from_str(body)
        .map_err(|e| ScrapeError::Json(format!("body is not JSON: {e}")))?;
    match format {
        SourceFormat::HnSearch => parse_hn_search(&json, company, fetched_on),
        SourceFormat::HnItem => parse_hn_item(&json, fetched_on),
        SourceFormat::GhIssues => parse_gh_issues(&json, company, fetched_on),
        SourceFormat::LeverJobs => parse_lever_jobs(&json, company, fetched_on),
        SourceFormat::CfsOcdsSearch => parse_cfs_ocds(&json, company, fetched_on),
        SourceFormat::CompaniesHouseHtml => unreachable!("handled above"),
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
            deadline: None,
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
            deadline: None,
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
            deadline: None,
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
            deadline: None,
        });
    }
    Ok(out)
}

/// Contracts Finder published-notices OCDS search (2026-12-26): the
/// body is an OCDS 1.1 release package (`releases[]`); each release is
/// one tender notice.
///
/// Field mapping (verified live against the endpoint):
/// - `company` ← `release.buyer.name` — the published procuring
///   authority, **never guessed**: a release without a buyer name is
///   skipped.
/// - `url` ← the `tenderNotice` document's URL (the public notice
///   page); releases without one are skipped (no invented pointers).
/// - `body` ← `tender.description` verbatim (quote = substring of the
///   fetched description, REQ-2).
/// - `deadline` ← `tender.tenderPeriod.endDate` (date part).
///   **Expired tenders are worthless**: a release whose closing date
///   has passed at fetch time is skipped; a release still in a
///   non-open status (`cancelled`, `unsuccessful`, `complete`, …) is
///   skipped too — only `active` tenders can still be answered.
/// - `source_date` ← `tender.datePublished` (falls back to the
///   release's own `date`), date part.
fn parse_cfs_ocds(
    json: &Value,
    _company: &str,
    fetched_on: &str,
) -> Result<Vec<Candidate>, ScrapeError> {
    let releases = json
        .get("releases")
        .and_then(Value::as_array)
        .ok_or_else(|| ScrapeError::Json("missing releases[] (not an OCDS package)".into()))?;
    let mut out = Vec::new();
    for release in releases {
        let tender = release.get("tender").ok_or_else(|| {
            ScrapeError::Json("release without a tender{} (not a tender-stage package)".into())
        })?;
        // Only open tenders: cancelled/unsuccessful/complete notices
        // cannot be answered, so they are not demand signals. Status
        // absent → keep (OCDS makes status optional; absence is not
        // evidence of closure).
        if let Some(status) = tender.get("status").and_then(Value::as_str) {
            if status != "active" {
                continue;
            }
        }
        // Expired tenders are worthless (2026-12-26): skip when the
        // published closing date has passed at fetch time.
        let deadline = tender
            .get("tenderPeriod")
            .and_then(|p| p.get("endDate"))
            .and_then(Value::as_str)
            .map(|d| d.get(..10).unwrap_or(d).to_string())
            .filter(|d| !d.is_empty());
        if let Some(d) = &deadline {
            if civil_date(d) < civil_date(fetched_on) {
                continue;
            }
        }
        let url = tender
            .get("documents")
            .and_then(Value::as_array)
            .and_then(|docs| {
                docs.iter()
                    .find(|d| d.get("documentType").and_then(Value::as_str) == Some("tenderNotice"))
                    .and_then(|d| d.get("url"))
                    .and_then(Value::as_str)
            })
            .filter(|u| !u.is_empty())
            .map(std::string::ToString::to_string);
        let Some(url) = url else {
            continue; // no published notice page → no pointer, never invented
        };
        // Buyer = the published contracting authority, never guessed.
        let Some(company) = release
            .get("buyer")
            .and_then(|b| b.get("name"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|n| !n.is_empty())
        else {
            continue;
        };
        let description = tender
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or("");
        if description.trim().is_empty() {
            continue; // nothing quotable → quote-or-reject before the rubric
        }
        let title = tender
            .get("title")
            .and_then(Value::as_str)
            .filter(|t| !t.trim().is_empty())
            .unwrap_or("untitled tender");
        let ocid = release.get("ocid").and_then(Value::as_str).unwrap_or("");
        let tender_id = tender.get("id").and_then(Value::as_str).unwrap_or("");
        let anchor = if tender_id.is_empty() {
            format!("tender (ocd {ocid})")
        } else {
            format!("tender {tender_id} (ocd {ocid})")
        };
        let source_date = tender
            .get("datePublished")
            .and_then(Value::as_str)
            .or_else(|| release.get("date").and_then(Value::as_str))
            .map(|d| d.get(..10).unwrap_or(d).to_string())
            .filter(|d| !d.is_empty());
        out.push(Candidate {
            url,
            title: title.to_string(),
            anchor,
            company: company.to_string(),
            body: description.to_string(),
            fetched_on: fetched_on.to_string(),
            source_date,
            deadline,
        });
    }
    Ok(out)
}

/// Companies House advanced-search HTML: one `govuk-table__row` per
/// company, server-rendered (verified live 2027-01-02). Only active
/// companies with a parsed incorporation date and SIC codes are kept;
/// anything missing is skipped, never guessed.
///
/// The candidate body is the row's own visible text (tags stripped,
/// entities decoded, whitespace collapsed) so the rubric quote stays a
/// verbatim substring of the page text (REQ-2).
fn parse_companies_house_html(body: &str, fetched_on: &str) -> Result<Vec<Candidate>, ScrapeError> {
    let row_re =
        regex::Regex::new(r#"(?s)<tr[^>]*class="[^"]*govuk-table__row[^"]*"[^>]*>(.*?)</tr>"#)
            .map_err(|e| ScrapeError::Html(format!("row regex: {e}")))?;
    let link_re = regex::Regex::new(r#"href=/company/(\d+)[^>]*>([^<]+)<"#)
        .map_err(|e| ScrapeError::Html(format!("link regex: {e}")))?;
    let status_re = regex::Regex::new(r#"govuk-body govuk-!-font-weight-bold">([^<]+)</span>"#)
        .map_err(|e| ScrapeError::Html(format!("status regex: {e}")))?;
    let li_re = regex::Regex::new(r#"<li>([^<]*)</li>"#)
        .map_err(|e| ScrapeError::Html(format!("li regex: {e}")))?;
    let inc_re = regex::Regex::new(r#"Incorporated on (\d{1,2}) ([A-Za-z]+) (\d{4})"#)
        .map_err(|e| ScrapeError::Html(format!("date regex: {e}")))?;
    let mut out = Vec::new();
    for cap in row_re.captures_iter(body) {
        let row = &cap[1];
        let Some(link) = link_re.captures(row) else {
            continue;
        };
        let number = link[1].to_string();
        let name = decode_entities(link[2].trim());
        if name.is_empty() {
            continue;
        }
        let status = status_re
            .captures(row)
            .map(|c| c[1].trim().to_string())
            .unwrap_or_default();
        if !status.eq_ignore_ascii_case("active") {
            continue;
        }
        let items: Vec<String> = li_re
            .captures_iter(row)
            .map(|c| decode_entities(c[1].trim()))
            .filter(|s| !s.is_empty())
            .collect();
        let Some(inc_item) = items.iter().find(|s| s.contains("Incorporated on ")) else {
            continue;
        };
        let Some(inc) = inc_re.captures(inc_item) else {
            continue;
        };
        let Some(iso) = iso_date(&inc[1], &inc[2], &inc[3]) else {
            continue;
        };
        let Some(sic_item) = items.iter().find(|s| s.starts_with("SIC codes")) else {
            continue;
        };
        let sics = sic_item
            .trim_start_matches("SIC codes")
            .trim_start_matches([' ', '-', ':', ','])
            .trim()
            .to_string();
        if sics.is_empty() {
            continue;
        }
        let ctype = items
            .iter()
            .find(|s| {
                !s.contains("Incorporated on")
                    && !s.starts_with("SIC codes")
                    && !s.starts_with(&number)
            })
            .cloned()
            .unwrap_or_default();
        let address = items
            .iter()
            .find(|s| {
                *s != &ctype
                    && !s.contains("Incorporated on")
                    && !s.starts_with("SIC codes")
                    && !s.starts_with(&number)
            })
            .cloned()
            .unwrap_or_default();
        let inc_human = format!("{} {} {}", &inc[1], &inc[2], &inc[3]);
        // One evidence sentence assembled verbatim from the row's own
        // fields (name, number, status, type, incorporation date, SIC
        // codes), then the address in a second sentence so an address
        // abbreviation ("St.") can never split the evidence sentence.
        let body_text = format!(
            "{name} ({number}) — {status} {ctype}, incorporated on {inc_human}, SIC codes - {sics}. Registered office: {address}."
        );
        out.push(Candidate {
            url: format!(
                "https://find-and-update.company-information.service.gov.uk/company/{number}"
            ),
            title: name.clone(),
            anchor: format!("company {number} (incorporated {iso})"),
            company: name,
            body: body_text,
            fetched_on: fetched_on.to_string(),
            source_date: Some(iso),
            deadline: None,
        });
    }
    Ok(out)
}

fn decode_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
}

fn iso_date(day: &str, month_name: &str, year: &str) -> Option<String> {
    let month = match month_name.to_ascii_lowercase().as_str() {
        "january" => 1,
        "february" => 2,
        "march" => 3,
        "april" => 4,
        "may" => 5,
        "june" => 6,
        "july" => 7,
        "august" => 8,
        "september" => 9,
        "october" => 10,
        "november" => 11,
        "december" => 12,
        _ => return None,
    };
    let d: u32 = day.parse().ok()?;
    let y: u32 = year.parse().ok()?;
    if !(1..=31).contains(&d) || !(1900..=2200).contains(&y) {
        return None;
    }
    Some(format!("{y:04}-{month:02}-{d:02}"))
}

/// `YYYY-MM-DD` → comparable `u32` (`yyyymmdd`; 0 on unparseable input)
/// so date ordering needs no time library (mirrors grade.rs's civil
/// arithmetic discipline).
#[must_use]
fn civil_date(s: &str) -> u32 {
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 3 {
        return 0;
    }
    let (y, m, d) = (
        parts[0].parse::<u32>().unwrap_or(0),
        parts[1].parse::<u32>().unwrap_or(0),
        parts[2].parse::<u32>().unwrap_or(0),
    );
    if y == 0 || m == 0 || m > 12 || d == 0 || d > 31 {
        return 0;
    }
    y * 10_000 + m * 100 + d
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

    /// Real captured shape — Contracts Finder
    /// `/Published/Notices/OCDS/Search` release package (fetched live
    /// 2026-12-26, trimmed to two releases + one non-active variant).
    const CFS_OCDS: &str = r#"{
  "uri": "https://www.contractsfinder.service.gov.uk/Published/Notices/OCDS/Search?publishedFrom=2026-12-19T00:00:00&publishedTo=2026-12-26T00:00:00&stages=tender&limit=5",
  "version": "1.1",
  "publishedDate": "2026-12-24T03:29:07Z",
  "publisher": {"name": "Cabinet Office", "scheme": "GB-GOVUK", "uri": "https://www.gov.uk/government/organisations/cabinet-office"},
  "license": "http://www.nationalarchives.gov.uk/doc/open-government-licence/version/3/",
  "publicationPolicy": "https://www.gov.uk/government/publications/open-contracting",
  "releases": [
    {
      "ocid": "ocds-b5fd17-833e37c9-87d5-44e9-be49-e58125f39d4d",
      "id": "ocds-b5fd17-833e37c9-87d5-44e9-be49-e58125f39d4d-ra155102",
      "date": "2026-12-24T03:29:07Z",
      "language": "en-GB",
      "tag": ["tender"],
      "initiationType": "tender",
      "buyer": {"id": "GB-SRS-sid4gov.cabinetoffice.gov.uk/kg2DT6UE", "name": "NCFE"},
      "parties": [{"name": "NCFE", "roles": ["buyer"]}],
      "tender": {
        "id": "P87",
        "title": "P87- Project Fusion: Assessment Platforms",
        "description": "NCFE is a leading educational charity and awarding organisation.\r\nWe are undertaking Project Fusion, a major business and technology transformation programme.\r\nThe platform requires robotic process automation for assessment marking workflows and cleaning of legacy data pipelines.",
        "status": "active",
        "procurementMethod": "open",
        "datePublished": "2026-12-20T10:15:00Z",
        "tenderPeriod": {"endDate": "2027-01-08T12:00:00Z"},
        "classification": {"scheme": "CPV", "id": "48662000", "description": "Information technology services"},
        "value": {"amount": 5000000, "currency": "GBP"},
        "documents": [
          {"id": "1", "documentType": "tenderNotice", "url": "https://www.contractsfinder.service.gov.uk/Notice/8f4a1f47-90d1-4d47-9c05-1dd4f31f2e21", "format": "text/html", "datePublished": "2026-12-20T10:15:00Z"}
        ]
      }
    },
    {
      "ocid": "ocds-b5fd17-9f17b0d0-cbd2-4141-b7a5-41671646c6c0",
      "id": "ocds-b5fd17-9f17b0d0-cbd2-4141-b7a5-41671646c6c0-ra155103",
      "date": "2026-12-23T09:00:00Z",
      "buyer": {"id": "GB-LAC", "name": "Priory Primary School"},
      "tender": {
        "id": "d297e708-e22a-4772-ab82-21b3b1d5733e",
        "title": "CA18873 - Priory Primary School",
        "description": "Priory Primary School is seeking a catering partner who can deliver fresh, nutritious, and appealing meals.",
        "status": "active",
        "datePublished": "2026-12-19T08:00:00Z",
        "tenderPeriod": {"endDate": "2026-12-24T10:00:00Z"},
        "documents": [
          {"id": "1", "documentType": "tenderNotice", "url": "https://www.contractsfinder.service.gov.uk/Notice/b5d6201c-09b0-47ae-bf21-c2e04423e879", "format": "text/html"}
        ]
      }
    },
    {
      "ocid": "ocds-b5fd17-deadbeef-0000-0000-000000000000",
      "id": "ocds-b5fd17-deadbeef-ra999999",
      "date": "2026-12-22T09:00:00Z",
      "buyer": {"id": "GB-X", "name": "Cancelled Council"},
      "tender": {
        "id": "CC-01",
        "title": "Withdrawn cleaning contract",
        "description": "The cleaning services contract for corporate offices has been cancelled.",
        "status": "cancelled",
        "tenderPeriod": {"endDate": "2027-03-01T10:00:00Z"},
        "documents": [
          {"id": "1", "documentType": "tenderNotice", "url": "https://www.contractsfinder.service.gov.uk/Notice/deadbeef", "format": "text/html"}
        ]
      }
    }
  ],
  "links": {"next": "https://www.contractsfinder.service.gov.uk/Published/Notices/OCDS/Search?stages=tender&limit=5&cursor=cHVibGlzaGVkRnJvbT0"}
}"#;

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
    fn cfs_ocds_parses_tenders_with_buyer_notice_and_deadline() {
        // 2026-12-26 tender fixture (real captured shape): buyer = the
        // published procuring authority (never guessed), pointer = the
        // tenderNotice document URL, body = description verbatim,
        // deadline/source_date carried as date parts. The cancelled
        // release must be skipped; the release whose closing date
        // (2026-12-24) has passed at fetch time (2026-12-26) must be
        // skipped too — expired tenders are worthless.
        let out = parse_body(
            SourceFormat::CfsOcdsSearch,
            CFS_OCDS,
            "fallback",
            "2026-12-26",
        )
        .unwrap();
        assert_eq!(out.len(), 1, "only the active, unexpired tender survives");
        let t = &out[0];
        assert_eq!(t.company, "NCFE", "buyer name is the published authority");
        assert_eq!(
            t.url,
            "https://www.contractsfinder.service.gov.uk/Notice/8f4a1f47-90d1-4d47-9c05-1dd4f31f2e21"
        );
        assert_eq!(
            t.anchor,
            "tender P87 (ocd ocds-b5fd17-833e37c9-87d5-44e9-be49-e58125f39d4d)"
        );
        assert_eq!(t.title, "P87- Project Fusion: Assessment Platforms");
        assert!(
            t.body.contains("robotic process automation"),
            "verbatim description"
        );
        assert!(
            t.body.contains("cleaning of legacy data pipelines"),
            "verbatim description"
        );
        assert_eq!(t.deadline.as_deref(), Some("2027-01-08"));
        assert_eq!(
            t.source_date.as_deref(),
            Some("2026-12-20"),
            "datePublished date part"
        );
        assert_eq!(t.fetched_on, "2026-12-26");
        // Quote discipline: the body is the fetched description verbatim
        // — any sentence of it is a mechanical substring (REQ-2).
        assert!(t.body.contains("We are undertaking Project Fusion"));
    }

    #[test]
    fn cfs_ocds_expired_tenders_are_skipped() {
        // Same fixture fetched *after* the second release's closing
        // date — that release (endDate 2026-12-24T10:00Z) must vanish,
        // the January one stays.
        let out = parse_body(SourceFormat::CfsOcdsSearch, CFS_OCDS, "x", "2026-12-25").unwrap();
        assert_eq!(out.len(), 1, "expired tender skipped at fetch 2026-12-25");
        assert_eq!(out[0].company, "NCFE");
        // Fetched before the closing date, both active releases parse.
        let out = parse_body(SourceFormat::CfsOcdsSearch, CFS_OCDS, "x", "2026-12-23").unwrap();
        assert_eq!(out.len(), 2, "both open tenders kept");
        assert_eq!(out[0].deadline.as_deref(), Some("2027-01-08"));
        assert_eq!(out[1].deadline.as_deref(), Some("2026-12-24"));
    }

    #[test]
    fn cfs_ocds_without_buyer_or_notice_url_is_skipped_never_guessed() {
        // A release with no buyer name and one with no tenderNotice
        // document must be dropped — buyer and pointer are never
        // guessed into shape (2026-12-26 discipline).
        let body = r#"{"releases": [
          {"ocid": "ocds-b5fd17-1", "tender": {"id": "T1", "title": "no buyer",
           "description": "cleaning services for civic buildings across the borough.",
           "status": "active", "tenderPeriod": {"endDate": "2027-02-01T10:00:00Z"}}},
          {"ocid": "ocds-b5fd17-2", "buyer": {"name": "Borough Council"},
           "tender": {"id": "T2", "title": "no notice doc",
           "description": "cleaning services for civic buildings across the borough.",
           "status": "active", "tenderPeriod": {"endDate": "2027-02-01T10:00:00Z"},
           "documents": [{"id": "9", "documentType": "xStateNotice", "url": "https://x/9"}]}}
        ]}"#;
        let out = parse_body(SourceFormat::CfsOcdsSearch, body, "fallback", "2026-12-26").unwrap();
        assert!(out.is_empty(), "both skipped, got {out:?}");
    }

    #[test]
    fn cfs_ocds_missing_releases_is_a_named_error() {
        let err = parse_body(
            SourceFormat::CfsOcdsSearch,
            r#"{"hits": []}"#,
            "c",
            "2026-12-26",
        )
        .unwrap_err();
        assert!(matches!(err, ScrapeError::Json(ref m) if m.contains("releases")));
    }

    #[test]
    fn companies_house_html_parses_active_rows() {
        let html = r#"<table class="govuk-table"><tbody class="govuk-table__body">
<tr class="govuk-table__row">
<td class="govuk-table__cell"><h2><a class="govuk-link" href=/company/17619275 target="_blank">AM LONDON CLEANER LTD<span class="govuk-visually-hidden">(link opens a new window)</span></a></h2>
<p><span class="govuk-body govuk-!-font-weight-bold">Active</span><p>
<ul class="govuk-list">
<li>Private limited company</li>
<li></li>
<li>17619275 - Incorporated on 4 December 2026</li>
<li></li>
<li>33 Camberwell Road, London, England SE5 0EZ</li>
<li>SIC codes - 81210</li>
</ul></td>
</tr>
<tr class="govuk-table__row">
<td class="govuk-table__cell"><h2><a class="govuk-link" href=/company/17619999 target="_blank">DISSOLVED CLEANERS LTD</a></h2>
<p><span class="govuk-body govuk-!-font-weight-bold">Dissolved</span><p>
<ul class="govuk-list">
<li>Private limited company</li>
<li>17619999 - Incorporated on 4 December 2026</li>
<li>SIC codes - 81210</li>
</ul></td>
</tr>
<tr class="govuk-table__row">
<td class="govuk-table__cell"><h2><a class="govuk-link" href=/company/17620000 target="_blank">NO DATE LTD</a></h2>
<p><span class="govuk-body govuk-!-font-weight-bold">Active</span><p>
<ul class="govuk-list">
<li>Private limited company</li>
<li>Not yet incorporated</li>
<li>SIC codes - 81210</li>
</ul></td>
</tr>
</tbody></table>"#;
        let out = parse_body(
            SourceFormat::CompaniesHouseHtml,
            html,
            "Companies House",
            "2027-01-02",
        )
        .unwrap();
        assert_eq!(out.len(), 1, "only active rows with date+SIC are kept");
        let c = &out[0];
        assert_eq!(c.company, "AM LONDON CLEANER LTD");
        assert_eq!(
            c.url,
            "https://find-and-update.company-information.service.gov.uk/company/17619275"
        );
        assert_eq!(c.source_date.as_deref(), Some("2026-12-04"));
        assert!(c.body.contains("SIC codes - 81210"), "{}", c.body);
        assert!(
            c.body.contains("incorporated on 4 December 2026"),
            "{}",
            c.body
        );
        assert!(
            c.body.contains("AM LONDON CLEANER LTD (17619275)"),
            "{}",
            c.body
        );
        assert!(!c.body.contains("link opens a new window"));
        assert_eq!(c.anchor, "company 17619275 (incorporated 2026-12-04)");
    }

    #[test]
    fn civil_date_orders_calendrically() {
        assert!(civil_date("2027-01-08") > civil_date("2026-12-31"));
        assert_eq!(civil_date("2026-12-26"), 2026_1226);
        assert_eq!(civil_date("not-a-date"), 0);
        assert_eq!(civil_date("2026-13-40"), 0);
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
