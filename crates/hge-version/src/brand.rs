//! HyperGrid Explorer's identity: the one place that names this fork of
//! Aurora Viewer. Every crate reads it from here, so an upstream merge only
//! touches the lines that use these constants.
//!
//! HyperGrid Explorer is a modified version of Aurora Viewer (GPL-3.0-or-later,
//! see NOTICE.md). Aurora's TRADEMARKS.md asks a modified version to use its own
//! name and icon, keep Aurora's notices and say that it was modified: this module
//! holds the name; the notices stay in NOTICE.md and the About window.

/// The product name shown to users: window title, About, installer, exe resources.
pub const NAME: &str = "HyperGrid Explorer";

/// The name with no space, for identifiers (user agent, cache folder, IDs).
pub const ID: &str = "HyperGridExplorer";

/// The viewer this fork is based on, named in About and NOTICE.md.
pub const UPSTREAM: &str = "Aurora Viewer";

/// The Aurora Viewer version HyperGrid Explorer was forked from (its
/// `git describe` from Aurora's tags): shown in About, Preferences and the
/// README. **Update these three together after each merge from upstream.**
pub const UPSTREAM_VERSION: &str = "0.9.11-beta.20261116.1+56.g921c272da";
/// That Aurora Viewer commit, in full.
pub const UPSTREAM_COMMIT: &str = "921c272da8b103487e92909bbc6531442e5d49b0";
/// That commit's date.
pub const UPSTREAM_DATE: &str = "2026-11-16";
/// Aurora Viewer's source repository.
pub const UPSTREAM_SOURCE: &str = "https://github.com/Aurora-Viewer/Aurora-Viewer";

/// Who maintains this fork.
pub const OWNER: &str = "Terry Ford";

/// The fork's contact address, shown in About.
pub const OWNER_CONTACT: &str = "terryf43080@outlook.com";

/// When the fork started modifying Aurora Viewer (GPLv3 section 5(a)).
pub const MODIFIED_SINCE: &str = "2026-11-15";

/// The fork's website.
pub const WEBSITE: &str = "https://hypergridexplorer.com";

/// `directories::ProjectDirs::from(QUALIFIER, ORGANIZATION, APPLICATION)`:
/// on Windows `%APPDATA%\HyperGridExplorer\HyperGridExplorer` and
/// `%LOCALAPPDATA%\HyperGridExplorer\HyperGridExplorer`.
pub const QUALIFIER: &str = "com";
pub const ORGANIZATION: &str = "HyperGridExplorer";
pub const APPLICATION: &str = "HyperGridExplorer";

/// The Windows AppUserModelID (notifications, taskbar grouping).
pub const APP_USER_MODEL_ID: &str = "HyperGridExplorer.Viewer";

/// Prefix of the credential-manager entries (passwords, MFA, cache key), so
/// they never collide with other applications' entries.
pub const CREDENTIAL_SERVICE: &str = "HyperGrid Explorer";

/// The GitHub repository whose releases the updater follows and where crash
/// and bug reports go, as `owner/name`. `None` until the fork has its public
/// repository: updates are then announced on the website only, and reports
/// are saved locally instead of being posted.
pub const GITHUB_REPO: Option<&str> = None;
