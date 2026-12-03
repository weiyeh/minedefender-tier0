//! Connection classification (R7 consent per class; R70 catalogue stand-in,
//! assumption A-5).
//!
//! The Tier 0 proxy sees only a destination host (R4, R21). The host is
//! mapped to a *class* — the unit the switchboard works in (R40) — by the
//! longest suffix match in the static [`Catalogue`], else by the
//! [`registrable_domain`] heuristic with category `unknown`.

use serde::{Deserialize, Serialize};
use std::path::Path;

/// Category of a class that no catalogue entry covers.
pub const UNKNOWN_CATEGORY: &str = "unknown";

/// Typed errors of the classifier.
#[derive(Debug, thiserror::Error)]
pub enum ClassifyError {
    /// The catalogue file could not be read.
    #[error("cannot read catalogue {path}: {source}")]
    Io {
        /// The path attempted.
        path: String,
        /// The underlying error.
        #[source]
        source: std::io::Error,
    },
    /// The catalogue is not the expected JSON array.
    #[error("catalogue is not valid JSON: {0}")]
    Json(#[from] serde_json::Error),
    /// A catalogue entry has an empty suffix or class.
    #[error("catalogue entry {index} has an empty suffix or class")]
    EmptyEntry {
        /// Zero-based index in the array.
        index: usize,
    },
}

/// Second-level public suffixes under which the registrable domain has three
/// labels (`bbc.co.uk`, not `co.uk`). A small built-in list; the real public
/// suffix list is out of scope for Phase 1.
pub const SECOND_LEVEL_SUFFIXES: &[&str] = &[
    "ac.jp", "ac.uk", "co.id", "co.il", "co.in", "co.jp", "co.ke", "co.kr", "co.nz", "co.th", "co.uk", "co.za",
    "com.ar", "com.au", "com.br", "com.cn", "com.eg", "com.hk", "com.mx", "com.my", "com.ng", "com.ph", "com.pk",
    "com.sa", "com.sg", "com.tr", "com.tw", "com.ua", "com.vn", "edu.au", "go.jp", "gov.au", "gov.uk", "ltd.uk",
    "me.uk", "ne.jp", "net.au", "net.br", "net.cn", "net.in", "net.nz", "net.uk", "or.jp", "or.kr", "org.au",
    "org.br", "org.cn", "org.il", "org.in", "org.nz", "org.uk", "org.za", "plc.uk",
];

/// Normalise a host: lowercase, trailing dot and IPv6 brackets removed.
fn normalise(host: &str) -> String {
    let h = host.trim().trim_end_matches('.').to_ascii_lowercase();
    h.strip_prefix('[').and_then(|s| s.strip_suffix(']')).map(str::to_string).unwrap_or(h)
}

/// The registrable domain of `host`: its last two labels, or last three when
/// the last two are a known second-level public suffix (`co.uk`, `com.au`,
/// `co.jp`, …). IP literals and single-label hosts are returned as they are.
pub fn registrable_domain(host: &str) -> String {
    let h = normalise(host);
    if h.is_empty() || h.parse::<std::net::IpAddr>().is_ok() {
        return h;
    }
    let labels: Vec<&str> = h.split('.').collect();
    if labels.len() <= 2 {
        return h;
    }
    let last_two = format!("{}.{}", labels[labels.len() - 2], labels[labels.len() - 1]);
    let keep = if SECOND_LEVEL_SUFFIXES.contains(&last_two.as_str()) { 3 } else { 2 };
    labels[labels.len() - keep..].join(".")
}

/// One line of the catalogue JSON:
/// `{ "suffix": "doubleclick.net", "class": "doubleclick.net", "category": "tracker" }`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogueEntry {
    /// Host suffix to match (a host matches when equal to, or ending in `.` + suffix).
    pub suffix: String,
    /// The class name the switchboard uses.
    pub class: String,
    /// The category shown to the customer (`tracker`, `cdn`, `social`, …).
    pub category: String,
}

/// The result of classifying a host.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Classification {
    /// The class name (switchboard key).
    pub class: String,
    /// The category.
    pub category: String,
}

/// The static class catalogue (stand-in for the MDSS catalogue, R70 / A-5).
#[derive(Clone, Debug, Default)]
pub struct Catalogue {
    /// Entries sorted by suffix length, longest first, so the first match wins.
    entries: Vec<CatalogueEntry>,
}

impl Catalogue {
    /// An empty catalogue: every host classifies by [`registrable_domain`].
    pub fn empty() -> Self {
        Self::default()
    }

    /// Build from entries (normalised and sorted longest-suffix-first).
    pub fn from_entries(entries: Vec<CatalogueEntry>) -> Result<Self, ClassifyError> {
        let mut entries: Vec<CatalogueEntry> = entries
            .into_iter()
            .enumerate()
            .map(|(index, mut e)| {
                e.suffix = normalise(&e.suffix);
                e.class = e.class.trim().to_ascii_lowercase();
                e.category = e.category.trim().to_ascii_lowercase();
                if e.suffix.is_empty() || e.class.is_empty() {
                    Err(ClassifyError::EmptyEntry { index })
                } else {
                    Ok(e)
                }
            })
            .collect::<Result<_, _>>()?;
        entries.sort_by(|a, b| b.suffix.len().cmp(&a.suffix.len()).then_with(|| a.suffix.cmp(&b.suffix)));
        Ok(Self { entries })
    }

    /// Parse the catalogue JSON array.
    pub fn from_json(text: &str) -> Result<Self, ClassifyError> {
        let entries: Vec<CatalogueEntry> = serde_json::from_str(text)?;
        Self::from_entries(entries)
    }

    /// Load the catalogue JSON file at `path`.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, ClassifyError> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path)
            .map_err(|source| ClassifyError::Io { path: path.display().to_string(), source })?;
        Self::from_json(&text)
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True when no entries are loaded.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The entries, longest suffix first.
    pub fn entries(&self) -> &[CatalogueEntry] {
        &self.entries
    }

    /// Classify `host`: longest matching catalogue suffix, else the
    /// registrable domain with category [`UNKNOWN_CATEGORY`].
    pub fn classify(&self, host: &str) -> Classification {
        let h = normalise(host);
        for e in &self.entries {
            if h == e.suffix || h.ends_with(&format!(".{}", e.suffix)) {
                return Classification { class: e.class.clone(), category: e.category.clone() };
            }
        }
        Classification { class: registrable_domain(&h), category: UNKNOWN_CATEGORY.to_string() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registrable_domain_two_labels_by_default() {
        assert_eq!(registrable_domain("www.example.com"), "example.com");
        assert_eq!(registrable_domain("a.b.c.example.org"), "example.org");
        assert_eq!(registrable_domain("example.com"), "example.com");
        assert_eq!(registrable_domain("localhost"), "localhost");
        assert_eq!(registrable_domain("WWW.Example.COM."), "example.com");
    }

    #[test]
    fn registrable_domain_three_labels_for_second_level_suffixes() {
        assert_eq!(registrable_domain("news.bbc.co.uk"), "bbc.co.uk");
        assert_eq!(registrable_domain("www.abc.net.au"), "abc.net.au");
        assert_eq!(registrable_domain("shop.rakuten.co.jp"), "rakuten.co.jp");
        assert_eq!(registrable_domain("bbc.co.uk"), "bbc.co.uk");
        assert_eq!(registrable_domain("co.uk"), "co.uk");
    }

    #[test]
    fn registrable_domain_keeps_ip_literals() {
        assert_eq!(registrable_domain("93.184.216.34"), "93.184.216.34");
        assert_eq!(registrable_domain("[2606:2800:220:1:248:1893:25c8:1946]"), "2606:2800:220:1:248:1893:25c8:1946");
        assert_eq!(registrable_domain(""), "");
    }

    fn catalogue() -> Catalogue {
        Catalogue::from_json(
            r#"[
              { "suffix": "doubleclick.net", "class": "doubleclick.net", "category": "tracker" },
              { "suffix": "google.com", "class": "google.com", "category": "search" },
              { "suffix": "analytics.google.com", "class": "google-analytics", "category": "tracker" },
              { "suffix": "fbcdn.net", "class": "facebook", "category": "social" },
              { "suffix": "facebook.com", "class": "facebook", "category": "social" }
            ]"#,
        )
        .expect("catalogue")
    }

    #[test]
    fn classify_by_longest_suffix_match() {
        let c = catalogue();
        assert_eq!(c.len(), 5);
        assert_eq!(c.classify("ad.doubleclick.net"), Classification { class: "doubleclick.net".into(), category: "tracker".into() });
        assert_eq!(c.classify("doubleclick.net").class, "doubleclick.net");
        assert_eq!(c.classify("www.google.com").class, "google.com");
        assert_eq!(c.classify("analytics.google.com").class, "google-analytics");
        assert_eq!(c.classify("ssl.analytics.google.com").class, "google-analytics");
        assert_eq!(c.classify("scontent.xx.fbcdn.net").class, "facebook");
        assert_eq!(c.classify("notdoubleclick.net").class, "notdoubleclick.net", "suffix match is on a label boundary");
    }

    #[test]
    fn classify_falls_back_to_registrable_domain_unknown() {
        let c = catalogue();
        assert_eq!(c.classify("www.example.com"), Classification { class: "example.com".into(), category: "unknown".into() });
        assert_eq!(c.classify("news.bbc.co.uk").class, "bbc.co.uk");
        assert_eq!(Catalogue::empty().classify("Ad.DoubleClick.NET").class, "doubleclick.net");
    }

    #[test]
    fn catalogue_rejects_bad_json_and_empty_entries() {
        assert!(matches!(Catalogue::from_json("{"), Err(ClassifyError::Json(_))));
        assert!(matches!(Catalogue::from_json(r#"[{"suffix": "", "class": "x", "category": "y"}]"#), Err(ClassifyError::EmptyEntry { index: 0 })));
        assert!(matches!(Catalogue::from_json(r#"[{"suffix": "a.com", "class": "a", "category": "y", "extra": 1}]"#), Err(ClassifyError::Json(_))));
        assert!(matches!(Catalogue::load("/nonexistent/catalogue.json"), Err(ClassifyError::Io { .. })));
    }
}
