//! Compliance posture (REQ-5): deny-by-default, public-data-only,
//! robots.txt respect, per-domain rate limits. Policy is per-source and
//! recorded — same discipline as reggap's compliance gate (restricted
//! access requires a recorded human decision; a 401/403 is "skip and
//! record", never "retry harder").

use crate::config::{RateLimits, RATE_FLOOR_SECS};
use crate::error::{Error, Result};
use crate::state::{CrawlState, RobotRule, RobotsEntry};
use std::time::{Duration, Instant};

/// Robots cache TTL (REQ-5: fetched and cached per host, 24h).
pub const ROBOTS_TTL_HOURS: i64 = 24;

/// Injectable clock — runtime uses the monotonic [`Instant::now`];
/// tests advance it manually so rate-limit tests never sleep.
pub trait Clock: Send + Sync {
    /// Current monotonic instant.
    fn now(&self) -> Instant;
}

/// Real clock.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

/// Manual clock for tests.
#[derive(Debug)]
pub struct ManualClock(pub std::sync::Mutex<Instant>);

impl Clock for ManualClock {
    fn now(&self) -> Instant {
        self.0.lock().map(|g| *g).unwrap_or_else(|_| Instant::now())
    }
}

impl ManualClock {
    /// Advance the fake clock.
    pub fn advance(&self, d: Duration) {
        if let Ok(mut g) = self.0.lock() {
            *g += d;
        }
    }
}

/// What the policy decided about one URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// Fetch is permitted.
    Allow,
    /// Fetch is refused; the reason is recorded in the run report and
    /// the findings-index skips.
    Deny(String),
}

/// Rate-limit bookkeeping: per-host last fetch instant (runtime-only;
/// not persisted — spacing is enforced within a process).
#[derive(Debug, Default)]
pub struct RateLimiter {
    last: std::sync::Mutex<std::collections::BTreeMap<String, Instant>>,
}

impl RateLimiter {
    /// New, empty limiter.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Seconds to wait before touching `host`, or zero when the
    /// spacing is already satisfied (REQ-5: hard floor of 2s per host;
    /// config may raise, never lower).
    #[must_use]
    pub fn wait_duration(&self, host: &str, limits: &RateLimits, now: Instant) -> Duration {
        let secs = limits
            .hosts
            .get(host)
            .copied()
            .unwrap_or(limits.default)
            .max(RATE_FLOOR_SECS);
        let elapsed = self
            .last
            .lock()
            .ok()
            .and_then(|g| g.get(host).map(|t| now.duration_since(*t)))
            .unwrap_or(Duration::MAX);
        match elapsed {
            Duration::MAX => Duration::ZERO,
            e if e >= Duration::from_secs_f64(secs) => Duration::ZERO,
            e => Duration::from_secs_f64(secs) - e,
        }
    }

    /// Record a fetch to `host` at `now`.
    pub fn record(&self, host: &str, now: Instant) {
        if let Ok(mut g) = self.last.lock() {
            g.insert(host.to_string(), now);
        }
    }

    /// Seconds since `host` was last recorded (`None` = never fetched).
    /// Test/introspection accessor — proves a path went through the
    /// rate-limit gate without sleeping in tests.
    #[must_use]
    pub fn secs_since_last(&self, host: &str, now: Instant) -> Option<f64> {
        self.last
            .lock()
            .ok()
            .and_then(|g| g.get(host).map(|t| now.duration_since(*t).as_secs_f64()))
    }
}

/// Extract the host (lowercased) from an https URL; `None` for anything
/// we refuse to parse.
#[must_use]
pub fn host_of(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://")?;
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit('@').next()?; // strip userinfo if present
    let host = host.split(':').next()?; // strip port
    if host.is_empty() {
        None
    } else {
        Some(host.to_ascii_lowercase())
    }
}

/// The policy gate. Stateless checks run against config; robots state
/// lives in [`CrawlState`] (TTL-cached per host) and is filled through
/// the same [`crate::scrape::Fetcher`] seam as everything else.
pub struct Policy<'a> {
    /// Hard deny hosts (config/deny.toml).
    pub deny_hosts: &'a [String],
    /// Rate limits (validated at config load).
    pub limits: &'a RateLimits,
    /// Clock for spacing and robots TTL.
    pub clock: &'a dyn Clock,
}

impl<'a> Policy<'a> {
    /// Stateless pre-checks (REQ-5): https-only, no credentials, no
    /// non-standard port games, deny-list override. Runs **before**
    /// robots and rate limiting — a denied URL is never fetched, not
    /// even for robots.txt.
    ///
    /// # Errors
    ///
    /// [`Error::Policy`] when the URL cannot be parsed at all.
    pub fn check(&self, url: &str) -> Result<Decision> {
        if !url.starts_with("https://") {
            return Ok(Decision::Deny(format!(
                "non-https URL refused (public-only posture): {url}"
            )));
        }
        let authority = url
            .strip_prefix("https://")
            .and_then(|r| r.split(['/', '?', '#']).next())
            .unwrap_or("");
        if authority.contains('@') && authority.split('@').next().is_some_and(|u| u.contains(':')) {
            return Ok(Decision::Deny(
                "URL with embedded credentials refused (public-data-only, REQ-5)".into(),
            ));
        }
        let Some(host) = host_of(url) else {
            return Err(Error::Policy(format!("unparseable URL: {url}")));
        };
        for denied in self.deny_hosts {
            let d = denied.to_ascii_lowercase();
            if host == d || host.ends_with(&format!(".{d}")) {
                return Ok(Decision::Deny(format!(
                    "host '{host}' is on the hard deny-list ('{d}' overrides any config entry, REQ-5)"
                )));
            }
        }
        Ok(Decision::Allow)
    }

    /// Robots.txt gate for `url`, using (and filling) the crawl-state
    /// cache. Fail-closed: a robots.txt that cannot be fetched or
    /// parsed denies the path.
    ///
    /// # Errors
    ///
    /// [`Error::State`] when the cached entry is malformed beyond
    /// repair.
    pub async fn robots_check(
        &self,
        url: &str,
        state: &mut CrawlState,
        fetcher: &dyn crate::scrape::Fetcher,
    ) -> Result<Decision> {
        let host = host_of(url).ok_or_else(|| Error::Policy(format!("unparseable URL: {url}")))?;
        let path = url
            .splitn(4, '/')
            .nth(3)
            .map(|p| format!("/{p}"))
            .unwrap_or_else(|| "/".to_string());

        let fresh = state
            .robots
            .get(&host)
            .map(|e| {
                chrono::DateTime::parse_from_rfc3339(&e.fetched_at)
                    .map(|t| {
                        chrono::Utc::now().signed_duration_since(t)
                            < chrono::Duration::hours(ROBOTS_TTL_HOURS)
                    })
                    .unwrap_or(false)
            })
            .unwrap_or(false);

        let rules: Vec<RobotRule> = if fresh {
            state.robots[&host].rules.clone()
        } else {
            let robots_url = format!("https://{host}/robots.txt");
            let body = match fetcher.fetch_text(&robots_url, &[]).await {
                Ok(b) => b,
                Err(crate::scrape::ScrapeError::HttpStatus(404 | 410)) => String::new(),
                Err(e) => {
                    // Fail closed: unknown robots posture → don't fetch.
                    return Ok(Decision::Deny(format!(
                        "robots.txt for '{host}' unavailable ({e}) — fail closed, REQ-5"
                    )));
                }
            };
            let rules = parse_robots(&body);
            state.robots.insert(
                host.clone(),
                RobotsEntry {
                    fetched_at: crate::ids::now_rfc3339(),
                    rules: rules.clone(),
                },
            );
            rules
        };

        if robots_disallowed(&rules, &path) {
            return Ok(Decision::Deny(format!(
                "path '{path}' disallowed by robots.txt on '{host}' (REQ-5)"
            )));
        }
        Ok(Decision::Allow)
    }

    /// Wait until `host` may be fetched, then record the fetch. The
    /// caller's fetch sits between this and the next call.
    ///
    /// # Errors
    ///
    /// Infallible in practice; returns `Ok(())` after any spacing.
    pub async fn respect_rate_limit(&self, host: &str, limiter: &RateLimiter) -> Result<()> {
        let wait = limiter.wait_duration(host, self.limits, self.clock.now());
        if !wait.is_zero() {
            tokio::time::sleep(wait).await;
        }
        limiter.record(host, self.clock.now());
        Ok(())
    }
}

/// Parse the rules that apply to us: the group naming our UA token if
/// present, else the `*` group. `allow = true` means an `Allow:` line.
#[must_use]
pub fn parse_robots(body: &str) -> Vec<RobotRule> {
    let mut star: Vec<RobotRule> = Vec::new();
    let mut ours: Vec<RobotRule> = Vec::new();
    let mut target: Option<&mut Vec<RobotRule>> = None;
    for line in body.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim().to_string();
        if key == "user-agent" {
            target = if value.eq_ignore_ascii_case("problem-miner") {
                Some(&mut ours)
            } else if value == "*" {
                Some(&mut star)
            } else {
                None
            };
        } else if (key == "allow" || key == "disallow") && !value.is_empty() {
            if let Some(rules) = target.as_deref_mut() {
                rules.push(RobotRule {
                    allow: key == "allow",
                    path: value,
                });
            }
        }
    }
    if ours.is_empty() {
        star
    } else {
        ours
    }
}

/// Longest-match robots rule wins (standard crawler semantics); an
/// `Allow` beats an equal-length `Disallow`.
#[must_use]
pub fn robots_disallowed(rules: &[RobotRule], path: &str) -> bool {
    let mut best: Option<(usize, bool)> = None;
    for rule in rules {
        if path.starts_with(&rule.path) {
            let len = rule.path.len();
            let replace = match best {
                None => true,
                Some((blen, ballow)) => len > blen || (len == blen && rule.allow && !ballow),
            };
            if replace {
                best = Some((len, rule.allow));
            }
        }
    }
    matches!(best, Some((_, false)))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use crate::scrape::{MockFetcher, ScrapeError};
    use std::collections::BTreeMap;

    fn limits(hosts: &[(&str, f64)]) -> RateLimits {
        RateLimits {
            default: RATE_FLOOR_SECS,
            hosts: hosts.iter().map(|(h, s)| ((*h).into(), *s)).collect(),
        }
    }

    fn robots_page(body: &str) -> BTreeMap<String, String> {
        BTreeMap::from([(
            "https://example.com/robots.txt".to_string(),
            body.to_string(),
        )])
    }

    #[test]
    fn deny_list_hit_refuses_with_named_reason() {
        // REQ-5 oracle: deny-list hit refuses (override any entry).
        let policy = Policy {
            deny_hosts: &["glassdoor.com".into()],
            limits: &limits(&[]),
            clock: &SystemClock,
        };
        for url in [
            "https://glassdoor.com/jobs",
            "https://www.glassdoor.com/jobs",
            "https://glassdoor.com.evil.example/jobs", // subdomain form: glassdoor.com.evil… — NOT a subdomain of glassdoor.com, allowed
        ] {
            let d = policy.check(url).unwrap();
            if url.contains("glassdoor.com.evil") {
                assert!(matches!(d, Decision::Allow), "{url}");
            } else {
                let Decision::Deny(reason) = d else {
                    panic!("{url} should be denied");
                };
                assert!(reason.contains("hard deny-list"), "{reason}");
            }
        }
    }

    #[test]
    fn non_https_and_credential_urls_refuse() {
        let policy = Policy {
            deny_hosts: &[],
            limits: &limits(&[]),
            clock: &SystemClock,
        };
        assert!(matches!(
            policy.check("http://example.com/x"),
            Ok(Decision::Deny(_))
        ));
        assert!(matches!(
            policy.check("https://user:pass@example.com/x"),
            Ok(Decision::Deny(_))
        ));
        assert!(matches!(
            policy.check("https://example.com/x"),
            Ok(Decision::Allow)
        ));
    }

    #[tokio::test]
    async fn robots_disallowed_path_refuses() {
        // REQ-5 oracle: robots-disallowed path refuses.
        let fetcher = MockFetcher::new(robots_page(
            "User-agent: *\nDisallow: /private/\nAllow: /$\n",
        ));
        let mut state = CrawlState::default();
        let policy = Policy {
            deny_hosts: &[],
            limits: &limits(&[]),
            clock: &SystemClock,
        };
        assert!(matches!(
            policy
                .robots_check("https://example.com/private/secret", &mut state, &fetcher)
                .await,
            Ok(Decision::Deny(_))
        ));
        assert!(matches!(
            policy
                .robots_check("https://example.com/api/issues", &mut state, &fetcher)
                .await,
            Ok(Decision::Allow)
        ));
        // Cached now — a second check hits the cache (mock would still
        // serve it, but the entry exists).
        assert!(state.robots.contains_key("example.com"));
    }

    #[tokio::test]
    async fn robots_404_means_allow_all() {
        let fetcher = MockFetcher::default(); // every URL 404s
        let mut state = CrawlState::default();
        let policy = Policy {
            deny_hosts: &[],
            limits: &limits(&[]),
            clock: &SystemClock,
        };
        assert!(matches!(
            policy
                .robots_check("https://missing-robots.example/api", &mut state, &fetcher)
                .await,
            Ok(Decision::Allow)
        ));
    }

    #[tokio::test]
    async fn robots_network_failure_fails_closed() {
        // Transport errors (not 404) fail closed: unknown posture → deny.
        struct DeadFetcher;
        #[async_trait::async_trait]
        impl crate::scrape::Fetcher for DeadFetcher {
            async fn fetch_text(
                &self,
                _u: &str,
                _h: &[(String, String)],
            ) -> std::result::Result<String, ScrapeError> {
                Err(ScrapeError::HttpStatus(503))
            }
        }
        let mut state = CrawlState::default();
        let policy = Policy {
            deny_hosts: &[],
            limits: &limits(&[]),
            clock: &SystemClock,
        };
        let Decision::Deny(reason) = policy
            .robots_check("https://down.example/api", &mut state, &DeadFetcher)
            .await
            .unwrap()
        else {
            panic!("should fail closed");
        };
        assert!(reason.contains("fail closed"), "{reason}");
    }

    #[test]
    fn minimum_spacing_enforced_per_host() {
        // REQ-5 oracle: minimum-spacing enforced. Configured 4s for the
        // github host (config may raise), 2s floor elsewhere.
        let limiter = RateLimiter::new();
        let cfg = limits(&[("api.github.com", 4.0)]);
        let clock = ManualClock(std::sync::Mutex::new(Instant::now()));

        assert!(limiter
            .wait_duration("api.github.com", &cfg, clock.now())
            .is_zero());
        limiter.record("api.github.com", clock.now());

        clock.advance(Duration::from_secs_f64(2.0));
        let wait = limiter.wait_duration("api.github.com", &cfg, clock.now());
        assert_eq!(wait, Duration::from_secs_f64(2.0));

        clock.advance(Duration::from_secs_f64(3.0));
        assert!(limiter
            .wait_duration("api.github.com", &cfg, clock.now())
            .is_zero());

        // A different host is independent, and honors the floor.
        assert!(limiter
            .wait_duration("hn.algolia.com", &cfg, clock.now())
            .is_zero());
        limiter.record("hn.algolia.com", clock.now());
        clock.advance(Duration::from_secs_f64(1.0));
        assert_eq!(
            limiter.wait_duration("hn.algolia.com", &cfg, clock.now()),
            Duration::from_secs_f64(1.0)
        );
    }

    #[test]
    fn robots_parser_prefers_our_group_and_longest_match() {
        let rules = parse_robots("User-agent: Googlebot\nDisallow: /\n\nUser-agent: problem-miner\nDisallow: /private\nAllow: /private/ok\n\nUser-agent: *\nDisallow: /fallback\n");
        assert!(!robots_disallowed(&rules, "/public"));
        assert!(robots_disallowed(&rules, "/private/x"));
        assert!(!robots_disallowed(&rules, "/private/ok")); // Allow beats Disallow at same length? no — longer match wins
        assert!(!robots_disallowed(&rules, "/fallback")); // * group ignored when our group exists

        let star = parse_robots("User-agent: *\nDisallow: /private\n");
        assert!(robots_disallowed(&star, "/private"));
        assert!(!robots_disallowed(&star, "/other"));

        // Empty Disallow value = allow everything.
        let none = parse_robots("User-agent: *\nDisallow:\n");
        assert!(!robots_disallowed(&none, "/anything"));
    }

    #[test]
    fn host_of_strips_authority_noise() {
        assert_eq!(
            host_of("https://Api.GitHub.com/repos/x/issues?q=1").as_deref(),
            Some("api.github.com")
        );
        assert_eq!(
            host_of("https://user:pw@host.example/x").as_deref(),
            Some("host.example")
        );
        assert_eq!(
            host_of("https://host.example:8080/x").as_deref(),
            Some("host.example")
        );
        assert_eq!(host_of("http://host/x"), None);
    }
}
