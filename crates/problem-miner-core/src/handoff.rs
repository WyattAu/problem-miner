//! Handoff to outreachkit (REQ-10): `handoff --finding <id>` emits an
//! outreachkit-ready draft. Contact candidates come from
//! contact-miner's existing public-business-contact scope only
//! (emails/phones/handles from public web pages — here: the finding's
//! own fetched public source text, de-obfuscated). Every contact
//! passes the outreachkit gates before entering a draft (mirrored from
//! `outreachkit/src/gates.rs`: junk markers :50, role prefixes :90,
//! `is_valid_email` :114). The miner writes nothing to outreachkit
//! state and **sends nothing itself** — there is no send path in this
//! crate; sending rides outreachkit's wave machinery, operator-gated.

use crate::error::{Error, Result};
use crate::state::{Finding, FindingStatus, FindingsIndex};
use serde::{Deserialize, Serialize};

/// Role accounts that never receive pitches (outreachkit
/// `gates.rs:90` `ROLE_PREFIXES`, mirrored verbatim).
pub const ROLE_PREFIXES: &[&str] = &[
    "dpo@",
    "privacy@",
    "legal@",
    "gdpr@",
    "compliance@",
    "data.protection@",
    "abuse@",
];

/// Infrastructure-noise markers (outreachkit `gates.rs:50`
/// `JUNK_EMAIL_MARKERS`, mirrored verbatim).
pub const JUNK_EMAIL_MARKERS: &[&str] = &[
    "wixpress",
    "sentry",
    "mysite.com",
    "yourstore.com",
    "example.com",
    "domain.com",
    "localhost",
    "datadoghq",
    "newrelic",
    "amplitude.com",
    "segment.com",
    "mixpanel",
    "heap.io",
    "hotjar",
];

/// Disposable mailbox providers (outreachkit `DISPOSABLE_DOMAINS`,
/// subset of the list that matters for this miner's v1 lanes).
pub const DISPOSABLE_DOMAINS: &[&str] = &[
    "mailinator.com",
    "10minutemail.com",
    "guerrillamail.com",
    "grr.la",
    "yopmail.com",
    "trashmail.com",
    "temp-mail.org",
    "tempmail.net",
    "getnada.com",
    "maildrop.cc",
    "mailnesia.com",
    "1secmail.com",
    "spamgourmet.com",
    "mailcatch.com",
];

/// A gated contact candidate (contact-miner `Lead` scope: public
/// business contacts only).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lead {
    /// Gated email address.
    pub email: String,
    /// Where on the public page it came from.
    pub source_url: String,
}

/// Why a contact was refused; the reason is surfaced, never swallowed
/// (REQ-10 oracle: rejection with the gate's reason).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateReason {
    /// Not an RFC 5321-plausible address (`is_valid_email`, gates.rs:114).
    InvalidShape,
    /// Infrastructure noise marker (gates.rs:50).
    Junk(&'static str),
    /// Role account (gates.rs:90).
    Role(&'static str),
    /// Disposable mailbox provider.
    Disposable(&'static str),
}

impl std::fmt::Display for GateReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GateReason::InvalidShape => {
                write!(f, "invalid email shape (outreachkit is_valid_email)")
            }
            GateReason::Junk(m) => write!(f, "junk email marker '{m}' (outreachkit gates.rs:50)"),
            GateReason::Role(p) => write!(f, "role account '{p}' (outreachkit gates.rs:90)"),
            GateReason::Disposable(d) => write!(f, "disposable mailbox '{d}'"),
        }
    }
}

/// The one admission gate every contact passes before entering a draft
/// (REQ-10: shape → junk → role → disposable; first failure names the
/// reason).
pub fn gate(email: &str) -> std::result::Result<(), GateReason> {
    let lower = email.to_lowercase();
    // is_valid_email (gates.rs:114): RFC 5321 shape checks.
    if email.len() > 254 {
        return Err(GateReason::InvalidShape);
    }
    let Some((local, domain)) = email.split_once('@') else {
        return Err(GateReason::InvalidShape);
    };
    if local.is_empty() || local.len() > 64 {
        return Err(GateReason::InvalidShape);
    }
    if local.starts_with('.')
        || local.ends_with('.')
        || !domain.contains('.')
        || domain.ends_with('.')
        || domain.len() > 253
    {
        return Err(GateReason::InvalidShape);
    }
    for m in JUNK_EMAIL_MARKERS {
        if lower.contains(m) {
            return Err(GateReason::Junk(m));
        }
    }
    for p in ROLE_PREFIXES {
        if lower.starts_with(p) {
            return Err(GateReason::Role(p));
        }
    }
    if let Some(d) = lower.rsplit('@').next() {
        for dd in DISPOSABLE_DOMAINS {
            if d == *dd {
                return Err(GateReason::Disposable(dd));
            }
        }
    }
    Ok(())
}

/// De-obfuscate common public-page email spellings (contact-miner's
/// de-optimization: `name [at] domain [dot] com` and `(at)`/`(dot)`).
#[must_use]
pub fn deobfuscate(text: &str) -> String {
    text.replace(" [at] ", "@")
        .replace("(at)", "@")
        .replace(" [dot] ", ".")
        .replace("(dot)", ".")
}

fn email_re() -> Option<&'static regex::Regex> {
    static RE: std::sync::OnceLock<Option<regex::Regex>> = std::sync::OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"[A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+\.[A-Za-z]{2,}").ok())
        .as_ref()
}

/// Extract contact candidates from a public page body (contact-miner's
/// public-business-contact scope: emails found in already-fetched
/// public text; no people-search, no enrichment beyond the page, REQ-10
/// non-goal line). Deduplicated, capped at 5.
#[must_use]
pub fn extract_contacts(body: &str) -> Vec<String> {
    let Some(re) = email_re() else {
        return Vec::new();
    };
    let text = deobfuscate(body);
    let mut out: Vec<String> = Vec::new();
    let mut start = 0;
    while let Some(mat) = re.find(&text[start..]) {
        let email = mat
            .as_str()
            .trim_matches(|c: char| c == '.' || c == ',')
            .to_string();
        if !out.contains(&email) {
            out.push(email);
        }
        if mat.end() == 0 || out.len() >= 5 {
            break;
        }
        start += mat.end();
    }
    out
}

/// The emitted draft.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    /// Draft filename: `<finding-id>.md`.
    pub filename: String,
    /// Full markdown content.
    pub content: String,
    /// Contacts that passed the gates.
    pub leads: Vec<Lead>,
    /// Contacts refused, with the gate's reason (surfaced in command
    /// output, never in the draft).
    pub rejected: Vec<(String, GateReason)>,
}

/// Build the draft for one finding. Never calls any send path — the
/// return value is a file to hand to the operator (REQ-10).
///
/// # Errors
///
/// [`Error::State`] when the finding is not `Accepted` (REQ-10: only
/// operator-accepted findings hand off) or not in the index.
pub fn draft_for(finding: &Finding, index: &FindingsIndex) -> Result<Draft> {
    let stored = index
        .findings
        .get(&finding.id)
        .ok_or_else(|| Error::State(format!("finding {} not in index", finding.id)))?;
    if stored.status != FindingStatus::Accepted {
        return Err(Error::State(format!(
            "finding {} is {:?}, not accepted — handoff is operator-gated (REQ-10)",
            finding.id, stored.status
        )));
    }

    let mut leads = Vec::new();
    let mut rejected = Vec::new();
    for email in &stored.contacts {
        match gate(email) {
            Ok(()) => leads.push(Lead {
                email: email.clone(),
                source_url: stored.url.clone(),
            }),
            Err(reason) => rejected.push((email.clone(), reason)),
        }
    }

    let mut md = String::new();
    md.push_str(&format!(
        "# Outreach draft — {} ({})\n\n",
        stored.company, stored.problem_label
    ));
    md.push_str(&format!(
        "finding: `{}` · class: `{}` · evidence: n/a (see digest) · corroborated: {}\n\n",
        stored.id,
        stored.class.as_str(),
        stored.corroborated
    ));
    md.push_str("## Signal quote (verbatim)\n\n");
    md.push_str(&format!("> {}\n\n", stored.quote));
    md.push_str("## Pointer\n\n");
    md.push_str(&format!("{}\n\n", stored.url));
    md.push_str("## Suggested lane\n\n");
    md.push_str(
        "S2 engagement (DESIGN.md §3). Delivery rides outreachkit's wave machinery \
         (`Wave.kind` feeds per-track circuits and the send ledger); the miner wrote \
         nothing to outreachkit state and nothing here sends — sending is \
         operator-gated, always.\n\n",
    );
    md.push_str("## Gated contacts\n\n");
    if leads.is_empty() {
        md.push_str(
            "_none passed the gates — source contacts through contact-miner's \
                     public-business-contact scope before sending._\n",
        );
    } else {
        for lead in &leads {
            md.push_str(&format!("- {} (from {})\n", lead.email, lead.source_url));
        }
    }
    md.push_str(
        "\n## Next step\n\nOperator reviews, then feeds the draft into the \
                 appropriate outreachkit wave. Nothing is scheduled by this file.\n",
    );

    Ok(Draft {
        filename: format!("{}.md", stored.id),
        content: md,
        leads,
        rejected,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use crate::config::SourceClass;
    use crate::ids;

    fn finding(contacts: &[&str]) -> Finding {
        Finding {
            id: ids::short_id(&["public-tracker", "https://github.com/acme", "acme-cluster"]),
            class: SourceClass::PublicTracker,
            source_id: "s1".into(),
            company: "Acme".into(),
            company_slug: "acme".into(),
            source_date: None,
            deadline: None,
            problem_slug: "support-cluster".into(),
            problem_label: "support cluster".into(),
            url: "https://github.com/acme/widget/issues/1".into(),
            anchor: "issue #1".into(),
            quote: "we can't keep up with manual onboarding".into(),
            pattern_id: "support-cluster".into(),
            tier: crate::config::Tier::Base,
            fetched_on: "2026-12-24".into(),
            status: FindingStatus::Accepted,
            digest_file: Some("2026-12-24-acme-support-cluster.md".into()),
            corroborated: false,
            first_seen: "2026-12-24T00:00:00Z".into(),
            contacts: contacts.iter().map(|s| (*s).to_string()).collect(),
        }
    }

    fn index(f: &Finding) -> FindingsIndex {
        let mut idx = FindingsIndex::default();
        idx.findings.insert(f.id.clone(), f.clone());
        idx
    }

    #[test]
    fn gates_reject_role_and_junk_with_named_reason() {
        // REQ-10 oracle: a draft referencing a role account or junk
        // email is rejected **with the gate's reason**.
        assert!(matches!(
            gate("privacy@acme.io"),
            Err(GateReason::Role("privacy@"))
        ));
        assert!(matches!(
            gate("alerts@sentry.io"),
            Err(GateReason::Junk("sentry"))
        ));
        assert!(matches!(
            gate("noone@mailinator.com"),
            Err(GateReason::Disposable("mailinator.com"))
        ));
        assert!(matches!(
            gate("not-an-email"),
            Err(GateReason::InvalidShape)
        ));
        assert!(matches!(gate("a@nodot"), Err(GateReason::InvalidShape)));
        assert!(matches!(
            gate(".weird@acme.io"),
            Err(GateReason::InvalidShape)
        ));
        assert!(gate("jane.doe+ops@acme.io").is_ok());
    }

    #[test]
    fn extraction_is_public_page_scope_and_deobfuscated() {
        let body = "Ping jane.doe [at] acme [dot] io, or ops@acme.io. \
                    repeat ops@acme.io. spare: bob@example.com (junk marker)";
        let got = extract_contacts(body);
        assert!(got.contains(&"jane.doe@acme.io".to_string()));
        assert!(got.contains(&"ops@acme.io".to_string()));
        assert_eq!(
            got.iter().filter(|e| *e == "ops@acme.io").count(),
            1,
            "dedup"
        );
        assert!(
            got.contains(&"bob@example.com".to_string()),
            "extraction is mechanical; the gate rejects junk at handoff"
        );
    }

    #[test]
    fn draft_contains_only_gated_contacts_and_never_sends() {
        // REQ-10 oracle: a handoff never calls any send path — the
        // module has none; the draft is a file for the operator.
        let f = finding(&["jane.doe@acme.io", "privacy@acme.io", "alerts@sentry.io"]);
        let idx = index(&f);
        let draft = draft_for(&f, &idx).unwrap();
        assert!(draft.content.contains("jane.doe@acme.io"));
        assert!(
            !draft.content.contains("privacy@acme.io"),
            "role account never enters the draft"
        );
        assert!(
            !draft.content.contains("alerts@sentry.io"),
            "junk email never enters the draft"
        );
        let reasons: Vec<String> = draft
            .rejected
            .iter()
            .map(|(e, r)| format!("{e}: {r}"))
            .collect();
        assert!(
            reasons.iter().any(|r| r.contains("role account")),
            "{reasons:?}"
        );
        assert!(
            reasons.iter().any(|r| r.contains("junk email marker")),
            "{reasons:?}"
        );
        assert!(draft.content.contains("S2 engagement"));
        assert!(draft.content.contains("operator-gated"));
        assert_eq!(draft.filename, format!("{}.md", f.id));
    }

    #[test]
    fn only_accepted_findings_hand_off() {
        let mut f = finding(&[]);
        f.status = FindingStatus::Candidate;
        let idx = index(&f);
        let err = format!("{}", draft_for(&f, &idx).unwrap_err());
        assert!(err.contains("not accepted"), "{err}");
        let mut f2 = finding(&[]);
        f2.id = "pm-other".into();
        let err = format!("{}", draft_for(&f2, &idx).unwrap_err());
        assert!(err.contains("not in index"), "{err}");
    }
}
