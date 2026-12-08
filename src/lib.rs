#![forbid(unsafe_code)]
//! SigmaOS-help-tips — onboarding tips/tours inventory.
//!
//! Detects welcome screens, tips daemons, and guided tours
//! (gnome-tours .tour files, xfce4-tips, mintwelcome) so the
//! desktop can surface contextual help.

use std::path::Path;

/// A tips/tour provider.
#[derive(Debug, Clone, PartialEq)]
pub struct TipsProvider {
    pub name: String,
    pub kind: &'static str, // "tour" | "tips" | "welcome"
    pub installed: bool,
    pub detail: String,
}

/// Known onboarding providers and their detection paths.
pub const PROVIDERS: &[(&str, &str, &[&str])] = &[
    (
        "gnome-tours",
        "tour",
        &["/usr/bin/gnome-tours", "/usr/share/gnome-tours"],
    ),
    ("yelp", "help", &["/usr/bin/yelp", "/usr/local/bin/yelp"]),
    (
        "mintwelcome",
        "welcome",
        &[
            "/usr/bin/mintwelcome",
            "/usr/share/applications/mintwelcome.desktop",
        ],
    ),
    (
        "xfce4-tips",
        "tips",
        &["/usr/bin/xfce4-tips", "/usr/share/xfce4/tips"],
    ),
    (
        "cinnamon",
        "welcome",
        &["/usr/bin/cinnamon-settings", "/usr/share/cinnamon"],
    ),
];

/// Detect installed providers.
pub fn detect() -> Vec<TipsProvider> {
    PROVIDERS
        .iter()
        .map(|(name, kind, paths)| {
            let found = paths.iter().find(|p| Path::new(p).exists());
            TipsProvider {
                name: name.to_string(),
                kind,
                installed: found.is_some(),
                detail: found
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "not found".into()),
            }
        })
        .collect()
}

/// Parse a .desktop file for tips-relevant keys.
pub fn parse_desktop(text: &str) -> (Option<String>, Option<String>, Option<String>) {
    // returns (name, comment, exec)
    let mut name = None;
    let mut comment = None;
    let mut exec = None;
    for l in text.lines() {
        let l = l.trim();
        if let Some(v) = l.strip_prefix("Name=") {
            name = Some(v.to_string());
        } else if let Some(v) = l.strip_prefix("Comment=") {
            comment = Some(v.to_string());
        } else if let Some(v) = l.strip_prefix("Exec=") {
            exec = Some(v.to_string());
        }
    }
    (name, comment, exec)
}

/// Find tips/welcome .desktop files in an applications dir.
pub fn scan_desktop_dir(dir: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        let fname = e.file_name().to_string_lossy().to_string();
        if !fname.ends_with(".desktop") {
            continue;
        }
        let low = fname.to_lowercase();
        if !(low.contains("tip")
            || low.contains("tour")
            || low.contains("welcome")
            || low.contains("help"))
        {
            continue;
        }
        if let Ok(t) = std::fs::read_to_string(&p) {
            let (name, comment, _) = parse_desktop(&t);
            out.push((fname, name.or(comment).unwrap_or_default()));
        }
    }
    out.sort();
    out
}

/// Overall onboarding coverage score (0-100).
pub fn coverage(providers: &[TipsProvider]) -> u32 {
    let tours = providers.iter().any(|p| p.kind == "tour" && p.installed);
    let tips = providers.iter().any(|p| p.kind == "tips" && p.installed);
    let welcome = providers.iter().any(|p| p.kind == "welcome" && p.installed);
    let help = providers.iter().any(|p| p.kind == "help" && p.installed);
    let mut score = 0;
    if tours {
        score += 40;
    }
    if tips {
        score += 30;
    }
    if welcome {
        score += 20;
    }
    if help {
        score += 10;
    }
    score
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn parse_desktop_fields() {
        let (n, c, e) =
            parse_desktop("[Desktop Entry]\nName=Tips\nComment=Show tips\nExec=xfce4-tips\n");
        assert_eq!(n.as_deref(), Some("Tips"));
        assert_eq!(c.as_deref(), Some("Show tips"));
        assert_eq!(e.as_deref(), Some("xfce4-tips"));
    }

    #[test]
    fn scan_filters() {
        let d = std::env::temp_dir().join(format!("tips-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        fs::write(
            d.join("mintwelcome.desktop"),
            "[Desktop Entry]\nName=Welcome\n",
        )
        .unwrap();
        fs::write(d.join("firefox.desktop"), "[Desktop Entry]\nName=Firefox\n").unwrap();
        let v = scan_desktop_dir(&d);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].0, "mintwelcome.desktop");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn coverage_score() {
        let p = vec![
            TipsProvider {
                name: "a".into(),
                kind: "tour",
                installed: true,
                detail: String::new(),
            },
            TipsProvider {
                name: "b".into(),
                kind: "welcome",
                installed: true,
                detail: String::new(),
            },
        ];
        assert_eq!(coverage(&p), 60);
    }
}
