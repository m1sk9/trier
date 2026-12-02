use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::config::CustomBrowser;

/// Built-in browsers keyed by Homebrew cask token.
///
/// Only entries whose bundle identifier was verified belong here, either with
/// `mdls -name kMDItemCFBundleIdentifier -raw /Applications/<App>.app` or from
/// the cask's `uninstall quit:` stanza (Homebrew quits the app by that id, so
/// it must be exact); unverified ids would silently open nothing.
/// `firefox@beta` / `firefox@esr` are absent: they install as `Firefox.app`
/// with the same bundle id as `firefox`.
/// `google-chrome@beta` / `google-chrome@canary` have no `quit:`; their ids
/// come from the `~/Library/Preferences/<bundle id>.plist` in the cask's
/// `zap:` stanza.
pub const BUILTIN: &[(&str, &str)] = &[
    // Not in `quit:`; matches MAC_BUNDLE_ID in brave-core's BRANDING.
    ("brave-browser", "com.brave.Browser"),
    ("firefox", "org.mozilla.firefox"),
    (
        "firefox@developer-edition",
        "org.mozilla.firefoxdeveloperedition",
    ),
    ("firefox@nightly", "org.mozilla.nightly"),
    ("google-chrome", "com.google.Chrome"),
    ("google-chrome@beta", "com.google.Chrome.beta"),
    ("google-chrome@canary", "com.google.Chrome.canary"),
    ("google-chrome@dev", "com.google.Chrome.dev"),
    ("microsoft-edge", "com.microsoft.edgemac"),
    ("microsoft-edge@beta", "com.microsoft.edgemac.Beta"),
    ("microsoft-edge@dev", "com.microsoft.edgemac.Dev"),
    ("mullvad-browser", "net.mullvad.mullvadbrowser"),
    ("opera", "com.operasoftware.Opera"),
    ("orion", "com.kagi.kagimacOS"),
    // Not a cask: ships with macOS.
    ("safari", "com.apple.Safari"),
    ("tor-browser", "org.torproject.torbrowser"),
    (
        "ungoogled-chromium",
        "io.ungoogled-software.ungoogled-chromium",
    ),
    ("vivaldi", "com.vivaldi.Vivaldi"),
    ("waterfox", "net.waterfox.waterfox"),
    ("zen", "app.zen-browser.zen"),
];

/// A browser name usable in `default_browser`, `rules[].browser` and `[browsers]`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(try_from = "String")]
pub struct BrowserName(String);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid browser name `{0}`: must start with [a-z0-9] and contain only [a-z0-9@+._-]")]
pub struct InvalidBrowserName(String);

impl BrowserName {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for BrowserName {
    type Error = InvalidBrowserName;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        let is_lead = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
        let mut chars = name.chars();
        let valid = chars.next().is_some_and(is_lead)
            && chars.all(|c| is_lead(c) || matches!(c, '@' | '+' | '.' | '_' | '-'));
        if valid {
            Ok(Self(name))
        } else {
            Err(InvalidBrowserName(name))
        }
    }
}

impl fmt::Display for BrowserName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A macOS bundle identifier such as `com.apple.Safari`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
#[serde(try_from = "String")]
pub struct BundleId(String);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("bundle_id must not be empty")]
pub struct EmptyBundleId;

impl BundleId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for BundleId {
    type Error = EmptyBundleId;

    fn try_from(id: String) -> Result<Self, Self::Error> {
        match id.trim() {
            "" => Err(EmptyBundleId),
            trimmed => Ok(Self(trimmed.to_owned())),
        }
    }
}

impl fmt::Display for BundleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A browser profile to open URLs in.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct ProfileName(String);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InvalidProfileName {
    #[error("profile must not be empty")]
    Empty,
    #[error("invalid profile `{0}`: must not start with `-` or contain control characters")]
    Malformed(String),
}

impl ProfileName {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ProfileName {
    type Error = InvalidProfileName;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        match name.trim() {
            "" => Err(InvalidProfileName::Empty),
            // A leading `-` would be read as another flag where the profile
            // is its own argv element (Firefox's `-P <name>`).
            trimmed if trimmed.starts_with('-') || trimmed.chars().any(char::is_control) => {
                Err(InvalidProfileName::Malformed(trimmed.to_owned()))
            }
            trimmed => Ok(Self(trimmed.to_owned())),
        }
    }
}

impl fmt::Display for ProfileName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// How a browser is told on its command line which profile to use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileStyle {
    /// `--profile-directory=<name>`
    Chromium,
    /// `-P <name>`
    Firefox,
}

/// A profile paired with the way its browser is told to use it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub style: ProfileStyle,
    pub name: ProfileName,
}

/// Bundle ids whose browser accepts a profile on its command line, sorted.
///
/// Limited to the browsers the user chose to support (see "Browser profiles"
/// in CLAUDE.md for which of them were launched on a real machine and how to
/// check a new one). Other Chromium or Firefox derivatives are not added by
/// analogy: a flag a browser ignores opens the wrong profile or stops at a
/// dialog, and `open` still exits 0, so trier could not notice and fall back.
pub const PROFILE_STYLES: &[(&str, ProfileStyle)] = &[
    ("com.google.Chrome", ProfileStyle::Chromium),
    ("com.google.Chrome.beta", ProfileStyle::Chromium),
    ("com.google.Chrome.canary", ProfileStyle::Chromium),
    ("com.google.Chrome.dev", ProfileStyle::Chromium),
    ("org.mozilla.firefox", ProfileStyle::Firefox),
    ("org.mozilla.firefoxdeveloperedition", ProfileStyle::Firefox),
    ("org.mozilla.nightly", ProfileStyle::Firefox),
];

/// How `bundle_id` takes a profile, or `None` if trier cannot select one.
pub fn profile_style(bundle_id: &BundleId) -> Option<ProfileStyle> {
    PROFILE_STYLES
        .iter()
        .find(|(id, _)| *id == bundle_id.as_str())
        .map(|(_, style)| *style)
}

/// The app as shown in output, logs and alerts: the bundle id, plus the
/// profile when there is one.
pub fn app_label(bundle_id: &BundleId, profile: Option<&Profile>) -> String {
    match profile {
        Some(profile) => format!("{bundle_id}, profile {}", profile.name),
        None => bundle_id.to_string(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    BuiltIn,
    Custom,
}

/// Built-in browsers merged with the config's `[browsers]` table.
#[derive(Debug, Clone)]
pub struct BrowserRegistry {
    entries: BTreeMap<BrowserName, Entry>,
}

#[derive(Debug, Clone)]
struct Entry {
    bundle_id: BundleId,
    origin: Origin,
    profile: Option<Profile>,
}

impl BrowserRegistry {
    pub fn new(custom: &BTreeMap<BrowserName, CustomBrowser>) -> Self {
        let builtin = BUILTIN.iter().map(|(name, id)| {
            let entry = Entry {
                bundle_id: BundleId((*id).to_owned()),
                origin: Origin::BuiltIn,
                profile: None,
            };
            (BrowserName((*name).to_owned()), entry)
        });
        let custom = custom.iter().map(|(name, b)| {
            let profile = b
                .profile
                .clone()
                .and_then(|name| profile_style(&b.bundle_id).map(|style| Profile { style, name }));
            let entry = Entry {
                bundle_id: b.bundle_id.clone(),
                origin: Origin::Custom,
                profile,
            };
            (name.clone(), entry)
        });
        Self {
            entries: builtin.chain(custom).collect(),
        }
    }

    pub fn resolve(&self, name: &BrowserName) -> Option<&BundleId> {
        self.entries.get(name).map(|e| &e.bundle_id)
    }

    /// The profile `name` opens URLs in, if it sets one.
    pub fn profile(&self, name: &BrowserName) -> Option<&Profile> {
        self.entries.get(name).and_then(|e| e.profile.as_ref())
    }

    /// Entries sorted by name.
    pub fn iter(&self) -> impl Iterator<Item = (&BrowserName, &BundleId, Origin)> {
        self.entries
            .iter()
            .map(|(name, e)| (name, &e.bundle_id, e.origin))
    }
}

/// The bundle id a built-in entry maps `name` to, if any.
pub fn builtin_bundle_id(name: &BrowserName) -> Option<&'static str> {
    BUILTIN
        .iter()
        .find(|(n, _)| *n == name.as_str())
        .map(|(_, id)| *id)
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;

    fn name(s: &str) -> BrowserName {
        BrowserName::try_from(s.to_owned()).unwrap()
    }

    fn custom(id: &str) -> CustomBrowser {
        CustomBrowser {
            bundle_id: BundleId::try_from(id.to_owned()).unwrap(),
            profile: None,
        }
    }

    fn bundle_id(s: &str) -> BundleId {
        BundleId::try_from(s.to_owned()).unwrap()
    }

    fn profile_name(s: &str) -> ProfileName {
        ProfileName::try_from(s.to_owned()).unwrap()
    }

    #[test]
    fn every_builtin_name_is_a_valid_browser_name() {
        for (n, _) in BUILTIN {
            assert!(BrowserName::try_from((*n).to_owned()).is_ok(), "{n}");
        }
    }

    #[test]
    fn builtin_table_is_sorted_and_unique() {
        assert!(BUILTIN.windows(2).all(|w| w[0].0 < w[1].0));
    }

    #[test]
    fn example_config_lists_every_builtin_name() {
        let example = include_str!("../config/config.toml.example");
        for (n, _) in BUILTIN {
            assert!(example.contains(n), "{n} missing from config.toml.example");
        }
    }

    #[test]
    fn browser_name_accepts_cask_tokens() {
        for ok in [
            "firefox",
            "firefox@developer-edition",
            "a+b._-c",
            "1password",
        ] {
            assert!(BrowserName::try_from(ok.to_owned()).is_ok(), "{ok}");
        }
    }

    #[test]
    fn browser_name_rejects_uppercase_leading_symbols_and_empty() {
        for bad in ["", "Firefox", "-firefox", "@dev", "fire fox", "fire/fox"] {
            assert!(BrowserName::try_from(bad.to_owned()).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn bundle_id_rejects_blank() {
        assert_eq!(BundleId::try_from("  ".to_owned()), Err(EmptyBundleId));
    }

    #[test]
    fn bundle_id_is_trimmed() {
        assert_eq!(
            BundleId::try_from(" com.apple.Safari\n".to_owned()).map(|id| id.as_str().to_owned()),
            Ok("com.apple.Safari".to_owned())
        );
    }

    #[test]
    fn resolves_builtin_browser() {
        let registry = BrowserRegistry::new(&BTreeMap::new());
        assert_eq!(
            registry.resolve(&name("safari")).map(BundleId::as_str),
            Some("com.apple.Safari")
        );
    }

    #[test]
    fn unknown_browser_does_not_resolve() {
        let registry = BrowserRegistry::new(&BTreeMap::new());
        assert_eq!(registry.resolve(&name("netscape")), None);
    }

    #[test]
    fn custom_entry_overrides_builtin() {
        let registry = BrowserRegistry::new(&BTreeMap::from([(
            name("safari"),
            custom("com.apple.SafariTechnologyPreview"),
        )]));
        assert_eq!(
            registry.resolve(&name("safari")).map(BundleId::as_str),
            Some("com.apple.SafariTechnologyPreview")
        );
        let origin = registry
            .iter()
            .find(|(n, _, _)| n.as_str() == "safari")
            .map(|(_, _, o)| o);
        assert_eq!(origin, Some(Origin::Custom));
    }

    #[test]
    fn iter_yields_builtin_and_custom_entries_sorted_by_name() {
        let registry = BrowserRegistry::new(&BTreeMap::from([(
            name("firefox@dev"),
            custom("org.mozilla.firefoxdeveloperedition"),
        )]));
        let names: Vec<_> = registry.iter().map(|(n, _, _)| n.as_str()).collect();
        let mut sorted = names.clone();
        sorted.sort_unstable();
        assert_eq!(names, sorted);
        assert_eq!(names.len(), BUILTIN.len() + 1);
        assert!(
            registry
                .iter()
                .any(|(n, _, o)| n.as_str() == "firefox@dev" && o == Origin::Custom)
        );
        assert!(
            registry
                .iter()
                .any(|(n, _, o)| n.as_str() == "firefox" && o == Origin::BuiltIn)
        );
    }

    #[test]
    fn builtin_bundle_id_looks_up_builtin_table_only() {
        assert_eq!(
            builtin_bundle_id(&name("google-chrome")),
            Some("com.google.Chrome")
        );
        assert_eq!(builtin_bundle_id(&name("firefox@dev")), None);
    }

    #[test]
    fn profile_name_is_trimmed() {
        assert_eq!(profile_name(" Profile 1\n").as_str(), "Profile 1");
    }

    #[test]
    fn profile_name_rejects_blank() {
        assert_eq!(
            ProfileName::try_from(" \t".to_owned()),
            Err(InvalidProfileName::Empty)
        );
    }

    #[test]
    fn profile_name_rejects_leading_dash_and_control_characters() {
        for bad in ["-P", " --profile-directory=x", "work\nhome", "a\u{7}"] {
            assert!(
                matches!(
                    ProfileName::try_from(bad.to_owned()),
                    Err(InvalidProfileName::Malformed(_))
                ),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn profile_name_accepts_inner_spaces() {
        assert_eq!(profile_name("Profile 12").to_string(), "Profile 12");
    }

    #[test]
    fn profile_styles_table_is_sorted_and_unique() {
        assert!(PROFILE_STYLES.windows(2).all(|w| w[0].0 < w[1].0));
    }

    #[test]
    fn every_profile_style_bundle_id_is_a_builtin_bundle_id() {
        for (id, _) in PROFILE_STYLES {
            assert!(BUILTIN.iter().any(|(_, b)| b == id), "{id}");
        }
    }

    #[test]
    fn profile_style_is_known_for_chrome_and_firefox() {
        assert_eq!(
            profile_style(&bundle_id("com.google.Chrome")),
            Some(ProfileStyle::Chromium)
        );
        assert_eq!(
            profile_style(&bundle_id("org.mozilla.firefoxdeveloperedition")),
            Some(ProfileStyle::Firefox)
        );
    }

    #[test]
    fn profile_style_is_unknown_for_safari() {
        assert_eq!(profile_style(&bundle_id("com.apple.Safari")), None);
    }

    #[test]
    fn app_label_names_the_profile_only_when_set() {
        let id = bundle_id("com.google.Chrome");
        let profile = Profile {
            style: ProfileStyle::Chromium,
            name: profile_name("Profile 1"),
        };
        assert_eq!(app_label(&id, None), "com.google.Chrome");
        assert_eq!(
            app_label(&id, Some(&profile)),
            "com.google.Chrome, profile Profile 1"
        );
    }

    #[test]
    fn registry_exposes_the_profile_of_a_custom_browser() {
        let mut work = custom("com.google.Chrome");
        work.profile = Some(profile_name("Profile 1"));
        let registry = BrowserRegistry::new(&BTreeMap::from([(name("chrome-work"), work)]));
        assert_eq!(
            registry.profile(&name("chrome-work")),
            Some(&Profile {
                style: ProfileStyle::Chromium,
                name: profile_name("Profile 1"),
            })
        );
    }

    #[test]
    fn builtin_browsers_have_no_profile() {
        let registry = BrowserRegistry::new(&BTreeMap::new());
        assert!(
            BUILTIN
                .iter()
                .all(|(n, _)| registry.profile(&name(n)).is_none())
        );
    }
}
