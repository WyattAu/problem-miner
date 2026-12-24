//! Stable short ids and slugs (need-radar conventions, mirrored here so
//! digest ids and filenames survive re-runs byte-identically).
//!
//! `short_id` matches `need-radar-core/src/text.rs` (FNV-1a 64 over the
//! NUL-free join of parts); `slug` matches `need-radar-core/src/intel.rs`.

/// FNV-1a 64-bit, used only for stable short ids and content hashes.#[must_use]
pub fn fnv64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Stable id: `pm-<16 hex>` over the joined parts (REQ-9's stability
/// convention — hash of source class, source URL, company-problem slug).
#[must_use]
pub fn short_id(parts: &[&str]) -> String {
    format!("pm-{:016x}", fnv64(parts.join("\u{1f}").as_bytes()))
}

/// Hex content hash of `bytes` (FNV-1a 64) — "unchanged content never
/// re-digests" (REQ-7). 64 bits is deliberate: change detection, not
/// integrity.
#[must_use]
pub fn content_hash(bytes: &[u8]) -> String {
    format!("{:016x}", fnv64(bytes))
}

/// Lowercase, non-alphanumeric runs collapse to `-`, trimmed edges.
#[must_use]
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = true;
    for ch in s.chars() {
        if ch.is_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash {
            out.push('-');
            prev_dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

/// Truncate to `n` chars (matches need-radar's `truncate_chars`).
#[must_use]
pub fn truncate_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// Today's UTC date as `YYYY-MM-DD` (falling back to the epoch on
/// formatting failure, like need-radar's `datafmt::today`).
#[must_use]
pub fn today() -> String {
    chrono::Utc::now().to_rfc3339().chars().take(10).collect()
}

/// Current UTC time as RFC 3339 (falling back to the epoch).
#[must_use]
pub fn now_rfc3339() -> String {
    chrono::Utc::now().to_rfc3339()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    #[test]
    fn short_id_is_stable_and_prefixed() {
        let a = short_id(&["complaint-thread", "https://x", "acme-gap"]);
        let b = short_id(&["complaint-thread", "https://x", "acme-gap"]);
        assert_eq!(a, b);
        assert!(a.starts_with("pm-"));
        assert_eq!(a.len(), 19); // "pm-" + 16 hex
    }

    #[test]
    fn slug_collapses_runs() {
        assert_eq!(
            slug("Grafana Labs — dashboards!"),
            "grafana-labs-dashboards"
        );
        assert_eq!(slug("--hello  world--"), "hello-world");
        assert_eq!(slug("123 Feature"), "123-feature");
    }

    #[test]
    fn content_hash_changes_with_bytes() {
        assert_ne!(content_hash(b"a"), content_hash(b"b"));
        assert_eq!(content_hash(b"a"), content_hash(b"a"));
    }

    #[test]
    fn today_shape() {
        let t = today();
        assert_eq!(t.len(), 10);
        assert_eq!(t.as_bytes()[4], b'-');
    }
}
