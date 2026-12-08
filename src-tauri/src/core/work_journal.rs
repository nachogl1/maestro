//! The Work Journal file (`work-journal.json`): one crash-safe JSON file that
//! holds every day page, the deleted-dates list and the journal settings.
//!
//! Not the journal of the removed Samurai feature; the two never shared code
//! or files.
//!
//! - Loading a missing file yields an empty journal and writes nothing.
//! - Every save goes through the durable temp-then-rename helper in
//!   [`crate::core::atomic_write`], so a crash or power cut leaves the old or
//!   the new file.
//! - The file records a layout version. A newer one is refused ("update
//!   Maestro first") without touching the file; an older one is upgraded in
//!   memory by [`upgrade`] and written back only on the next change.
//!
//! Every function takes the file path, so tests run against temp dirs; the
//! Tauri commands pass the app-data path.
//!
//! Backup: [`backup_now`] / [`backup_if_due`] / [`backup_on_close`] copy the
//! journal outward to `<backup folder>/work-journal.json` with the same
//! temp-then-rename write, and beside it its readable copy `work-journal.md`
//! (see [`crate::core::work_journal_markdown`]), written only with the JSON.
//! Only [`restore_from`] reads a backup's content, only the JSON, and only
//! when the user asks; before a backup is written, [`backup_owner`] reads
//! just its `journal_id`, so another computer's backup is not replaced
//! without asking.
//!
//! Restore: [`restore_from`] replaces the whole journal with a backup file
//! after saving the current one as one safety copy
//! (`work-journal.before-restore.json`); [`undo_restore`] puts it back once,
//! keeping the journal it replaces as `work-journal.before-undo.json`.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Datelike, NaiveDate, SecondsFormat, TimeDelta, Utc, Weekday};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::commands::ai_runner::artifact_base_dir;
use crate::core::atomic_write::{atomic_write_durable, rename_with_retry};
use crate::core::extended_paths::normalize_extended_path;
use crate::core::work_journal_markdown;

/// Environment variable that overrides the journal's folder.
pub const DIR_ENV_VAR: &str = "MAESTRO_WORK_JOURNAL_DIR";

/// The layout version this build reads and writes.
pub const LAYOUT_VERSION: u32 = 1;

/// The journal's file name inside its app-data folder, and the backup's file
/// name inside the backup folder.
pub const FILE_NAME: &str = "work-journal.json";

/// How old the last backup may get before the next one is due.
pub const BACKUP_INTERVAL_HOURS: i64 = 24;

/// Errors from loading, changing or saving the Work Journal.
#[derive(Debug, thiserror::Error)]
pub enum WorkJournalError {
    #[error("Failed to read the work journal: {0}")]
    Read(#[source] std::io::Error),
    #[error("The work journal file is not valid JSON: {0}")]
    Parse(#[source] serde_json::Error),
    #[error("The work journal file is valid JSON but not in the expected layout: {0}")]
    Shape(#[source] serde_json::Error),
    #[error("Invalid work journal settings: {0}")]
    InvalidSettings(#[source] serde_json::Error),
    #[error("The work journal file has no layout version")]
    MissingLayoutVersion,
    #[error(
        "The work journal was saved by a newer Maestro (layout version {found}, this \
         version reads up to {supported}). Update Maestro first."
    )]
    NewerLayout { found: u64, supported: u32 },
    #[error("Not a valid date (expected YYYY-MM-DD): {0}")]
    InvalidDate(String),
    #[error("A work journal page for {0} already exists")]
    PageExists(String),
    #[error("No work journal page for {0}")]
    PageNotFound(String),
    #[error("Failed to create the work journal folder: {0}")]
    CreateDir(#[source] std::io::Error),
    #[error("Failed to serialize the work journal: {0}")]
    Serialize(#[source] serde_json::Error),
    #[error("No backup folder chosen. Pick one in Settings to enable the backup.")]
    NoBackupFolder,
    #[error(
        "Backup failed: the backup folder {0} does not exist. Choose another folder or create \
         it again."
    )]
    BackupFolderMissing(String),
    #[error("Backup failed: {0} is a file, not a folder. Choose a folder for the backup.")]
    BackupFolderNotAFolder(String),
    #[error("The backup folder cannot be the journal's own folder. Choose a different folder.")]
    BackupFolderIsJournalFolder,
    /// Same wording as the run-time refusals in
    /// [`crate::core::work_journal_run::claude_args`] and
    /// [`crate::core::work_journal_report::claude_args`] (a test keeps them equal).
    #[error(
        "The Work Journal model \"{0}\" is not a valid model name. Change it in Settings or \
         leave it blank for your default model."
    )]
    InvalidModel(String),
    #[error(
        "Automatic backup skipped: this folder already holds a backup that this Maestro has \
         never written. Press Back up now to replace it, or choose another folder."
    )]
    AutoBackupWouldReplaceUnknownBackup,
    #[error(
        "Automatic backup skipped: this folder holds another computer's Work Journal backup, so \
         it was not replaced. Press Back up now to replace it, or choose another folder."
    )]
    AutoBackupWouldReplaceOtherComputersBackup,
    #[error(
        "Automatic backup skipped: the backup already in this folder could not be read, so it \
         was not replaced. Press Back up now to replace it, or choose another folder."
    )]
    AutoBackupCannotReadExistingBackup,
    #[error("Another computer's backup is in this folder. Replace it?")]
    BackupBelongsToOtherComputer,
    #[error(
        "The backup already in this folder could not be read, so it may be another computer's. \
         Replace it?"
    )]
    BackupUnreadableAskFirst,
    #[error("Backup failed: {0}")]
    BackupWrite(String),
    #[error("Backup written, but the backup time could not be saved: {0}")]
    BackupTimeNotSaved(String),
    #[error("Backup written, but its readable copy work-journal.md could not be written: {0}")]
    ReadableCopyNotWritten(String),
    #[error("There is no backup file at {0}.")]
    RestoreFileMissing(String),
    #[error("The backup {file} cannot be used: {cause}")]
    RestoreSourceUnusable { file: String, cause: String },
    #[error("No backup folder chosen. Choose one, or use Browse to pick a backup file.")]
    RestoreNoBackupFolder,
    #[error(
        "The safety copy of your current journal could not be saved, so nothing was changed: {0}"
    )]
    SafetyCopyNotSaved(String),
    #[error("There is nothing to undo: no safety copy from an earlier restore exists.")]
    NothingToUndo,
    #[error("The safety copy cannot be read: {0}")]
    SafetyCopyUnreadable(String),
    #[error(
        "A copy of your current journal could not be saved before the undo, so nothing was changed: {0}"
    )]
    BeforeUndoCopyNotSaved(String),
    #[error(
        "The safety copy could not be set aside (another program may be using it), so nothing was changed: {0}"
    )]
    SafetyCopyNotSetAside(String),
    #[error(
        "Undo restore failed and your journal was not changed ({cause}), but the safety copy could \
         not be put back, so Undo is no longer offered. It is kept as \
         work-journal.safety-copy.consumed.json in Maestro's data folder: {back}"
    )]
    SafetyCopyLeftAside { cause: String, back: String },
    /// Message from the shared `atomic_write` helper, which reports `String`.
    #[error("{0}")]
    Write(String),
    /// A page or candidate write arrived while a restore or undo replaces the
    /// journal (or began before one): it belongs to the replaced journal. The
    /// frontend matches the `RESTORE_IN_PROGRESS:` code at the start.
    #[error("RESTORE_IN_PROGRESS: The Work Journal is being restored; this change was not saved.")]
    RestoreInProgress,
    /// A page save based on an older copy of the page: another window saved
    /// it since. Nothing was written. The frontend matches the
    /// `PAGE_CHANGED:` code at the start.
    #[error(
        "PAGE_CHANGED: The page for {0} was changed in another window; this change was not saved."
    )]
    PageChanged(String),
}

/// Result type for Work Journal operations.
pub type WorkJournalResult<T> = Result<T, WorkJournalError>;

/// How a page came to exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PageOrigin {
    /// Created by Maestro's day-page lifecycle.
    Auto,
    /// Created by the user.
    Manual,
}

/// The journal entry for one calendar date.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkJournalPage {
    /// ISO date (`YYYY-MM-DD`), the page's unique key.
    pub date: String,
    /// The page title; defaults from the date but the user may edit it.
    pub title: String,
    /// TipTap editor JSON, stored as-is (opaque to the backend).
    pub body: Value,
    /// Whether Maestro or the user created the page.
    pub origin: PageOrigin,
    /// Bumped on every change of the title or body (and by a restore or
    /// undo), so a save based on an older copy can be refused. Absent in
    /// older files: 0.
    #[serde(default)]
    pub rev: u64,
}

/// Journal settings. Later features add named fields with `#[serde(default)]`;
/// keys this build does not know are kept in `extra` and written back, so an
/// older build never drops a newer build's settings.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WorkJournalSettings {
    /// Folder the daily backup is written to; no backup while unset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backup_folder: Option<String>,
    /// When the last successful backup was written (RFC 3339, UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_backup_at: Option<String>,
    /// This install's own id (a UUID v4), created by its first backup and
    /// written into every backup, so a backup another computer wrote to a
    /// shared (synced) folder is recognised. Kept local on restore and undo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub journal_id: Option<String>,
    /// Hours between candidate runs while Maestro is open; absent = 1
    /// (see [`crate::core::work_journal_run::effective_run_every_hours`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_every_hours: Option<u32>,
    /// Model for candidate runs; absent or blank = the user's default model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// When the last candidate run's window ended (RFC 3339, UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_run_at: Option<String>,
    /// When the last candidate run started (RFC 3339, UTC), set before it
    /// runs, so a failed run counts too. Only for display; the schedule
    /// goes by `last_run_at`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_attempt_at: Option<String>,
    /// Whether candidate runs may read the user's Granola meeting notes:
    /// absent = not asked yet, `true` = yes, `false` = no (the run then
    /// never allows the Granola tools).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub granola_opt_in: Option<bool>,
    /// Folder the supervisor report is written to; asked for before the
    /// first report, never created by Maestro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report_folder: Option<String>,
    /// Every project path a candidate run has covered, so later runs still
    /// cover a project after its tab was closed, or before any tab is open
    /// again after a restart.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub known_projects: Vec<String>,
    /// Dates whose candidate run failed and that the next runs try again,
    /// keyed by `YYYY-MM-DD` (see [`CandidateRetry`]). Every other date is
    /// covered up to `last_run_at`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub retry_dates: BTreeMap<String, CandidateRetry>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A date whose candidate run failed: the next runs ask `claude` about it
/// again, until it succeeds or has failed
/// [`crate::core::work_journal_run::MAX_DATE_TRIES`] times.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CandidateRetry {
    /// The date's activity from this instant on (RFC 3339, UTC) is not
    /// covered yet.
    pub since: String,
    /// How many runs failed for the date so far.
    pub failures: u32,
}

/// The whole `work-journal.json` file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkJournal {
    /// The file's layout version, checked on every load (upgrade or refuse).
    pub layout_version: u32,
    /// Pages keyed by their ISO date.
    #[serde(default)]
    pub pages: BTreeMap<String, WorkJournalPage>,
    /// Dates whose page the user deleted; they block auto-creation only.
    #[serde(default)]
    pub deleted_dates: BTreeSet<String>,
    /// Where gap-filling starts on the next launch.
    #[serde(default)]
    pub last_auto_created_date: Option<String>,
    /// Journal settings (see [`WorkJournalSettings`]).
    #[serde(default)]
    pub settings: WorkJournalSettings,
    /// The page `rev` the next change gets (see [`issue_rev`]). One counter
    /// for the whole journal, so a rev is never used twice, not even by a
    /// page deleted and created again for the same date.
    #[serde(default)]
    pub next_rev: u64,
}

impl Default for WorkJournal {
    fn default() -> Self {
        Self {
            layout_version: LAYOUT_VERSION,
            pages: BTreeMap::new(),
            deleted_dates: BTreeSet::new(),
            last_auto_created_date: None,
            settings: WorkJournalSettings::default(),
            next_rev: 0,
        }
    }
}

/// The journal's folder: `$MAESTRO_WORK_JOURNAL_DIR` when set and non-empty,
/// else `<app data>/work-journal/`.
///
/// The override exists for devtest copies of Maestro: `artifact_base_dir`
/// ignores the Tauri identifier, so a devtest build would otherwise read and
/// write the installed Maestro's real journal.
pub fn work_journal_dir() -> PathBuf {
    dir_from_override(std::env::var_os(DIR_ENV_VAR))
}

/// [`work_journal_dir`] with the environment value passed in, so tests never
/// mutate the process environment.
fn dir_from_override(value: Option<OsString>) -> PathBuf {
    match value {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => artifact_base_dir("work-journal"),
    }
}

/// `<base_dir>/work-journal.json`.
pub fn journal_path(base_dir: &Path) -> PathBuf {
    base_dir.join(FILE_NAME)
}

/// Loads the journal. A missing file is an empty journal (nothing written).
/// Never modifies the file, whatever its content.
pub fn load(path: &Path) -> WorkJournalResult<WorkJournal> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(WorkJournal::default());
        }
        Err(e) => return Err(WorkJournalError::Read(e)),
    };
    parse_journal(&text)
}

/// Loads a journal file that must exist: a missing file is an error, never
/// an empty journal. For callers like restore, where "no file" must not
/// become "wipe the journal". Never modifies the file.
pub fn load_existing(path: &Path) -> WorkJournalResult<WorkJournal> {
    let text = std::fs::read_to_string(path).map_err(WorkJournalError::Read)?;
    parse_journal(&text)
}

/// Parses journal file text, refusing a newer layout and upgrading an older
/// one in memory.
pub fn parse_journal(text: &str) -> WorkJournalResult<WorkJournal> {
    let value: Value = serde_json::from_str(text).map_err(WorkJournalError::Parse)?;
    let found = value
        .get("layout_version")
        .and_then(Value::as_u64)
        .ok_or(WorkJournalError::MissingLayoutVersion)?;
    if found > u64::from(LAYOUT_VERSION) {
        return Err(WorkJournalError::NewerLayout {
            found,
            supported: LAYOUT_VERSION,
        });
    }
    // `found` <= LAYOUT_VERSION, so it fits in u32.
    let upgraded = upgrade(value, found as u32);
    serde_json::from_value(upgraded).map_err(WorkJournalError::Shape)
}

/// Upgrades raw file JSON from layout `from` to [`LAYOUT_VERSION`], one step
/// at a time. Each future layout change adds a step for the version it
/// replaces; today no older layout exists, so every step is the identity.
fn upgrade(mut value: Value, from: u32) -> Value {
    for version in from..LAYOUT_VERSION {
        value = upgrade_step(value, version);
    }
    if let Some(obj) = value.as_object_mut() {
        obj.insert("layout_version".to_string(), Value::from(LAYOUT_VERSION));
    }
    value
}

/// Moves raw file JSON from layout `version` to `version + 1`.
fn upgrade_step(value: Value, version: u32) -> Value {
    log::info!(
        "Upgrading the work journal from layout {version} to {}",
        version + 1
    );
    // Identity for now; a future layout adds `match version { … }` here.
    value
}

/// Saves the whole journal crash-safely (temp file, then rename).
pub fn save(path: &Path, journal: &WorkJournal) -> WorkJournalResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(WorkJournalError::CreateDir)?;
    }
    let bytes = serde_json::to_vec_pretty(journal).map_err(WorkJournalError::Serialize)?;
    atomic_write_durable(path, &bytes).map_err(WorkJournalError::Write)
}

/// Loads the journal, applies `change`, and saves it only if `change`
/// succeeds. Returns the saved journal.
pub fn modify(
    path: &Path,
    change: impl FnOnce(&mut WorkJournal) -> WorkJournalResult<()>,
) -> WorkJournalResult<WorkJournal> {
    let mut journal = load(path)?;
    change(&mut journal)?;
    save(path, &journal)?;
    Ok(journal)
}

/// Accepts only a real calendar date written as `YYYY-MM-DD`.
fn validate_date(date: &str) -> WorkJournalResult<()> {
    parse_date(date).map(|_| ())
}

/// Parses a real calendar date written exactly as `YYYY-MM-DD`.
fn parse_date(date: &str) -> WorkJournalResult<NaiveDate> {
    let parsed = NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .map_err(|_| WorkJournalError::InvalidDate(date.to_string()))?;
    // parse_from_str accepts "2026-1-5"; keep the key canonical.
    if parsed.format("%Y-%m-%d").to_string() != date {
        return Err(WorkJournalError::InvalidDate(date.to_string()));
    }
    Ok(parsed)
}

/// Earliest and latest years a day-page lifecycle date may have. A wider
/// range would let one bad date (e.g. `9999-12-31`, or a damaged epoch anchor
/// `1970-01-01`) build tens of thousands of pages under the journal lock.
const DAY_PAGE_YEARS: std::ops::RangeInclusive<i32> = 2000..=2100;

/// Parses a day-page lifecycle date (`today` or the stored anchor): exactly
/// `YYYY-MM-DD` with a four-digit year inside [`DAY_PAGE_YEARS`].
fn parse_day_page_date(date: &str) -> WorkJournalResult<NaiveDate> {
    let invalid = || WorkJournalError::InvalidDate(date.to_string());
    // chrono's `%Y` also accepts signed years like `+262142-12-31`.
    if date.len() != 10 || !date.as_bytes()[..4].iter().all(u8::is_ascii_digit) {
        return Err(invalid());
    }
    let parsed = parse_date(date)?;
    if !DAY_PAGE_YEARS.contains(&parsed.year()) {
        return Err(invalid());
    }
    Ok(parsed)
}

/// Adds a page for `date`. Refused when that date already has a page.
pub fn create_page(
    journal: &mut WorkJournal,
    date: &str,
    title: String,
    body: Value,
    origin: PageOrigin,
) -> WorkJournalResult<()> {
    validate_date(date)?;
    if journal.pages.contains_key(date) {
        return Err(WorkJournalError::PageExists(date.to_string()));
    }
    let rev = issue_rev(journal);
    journal.pages.insert(
        date.to_string(),
        WorkJournalPage {
            date: date.to_string(),
            title,
            body,
            origin,
            rev,
        },
    );
    Ok(())
}

/// The lowest rev that no page of `journal` has used: past `next_rev` and
/// past every page's `rev` (a file written before the counter existed).
fn rev_floor(journal: &WorkJournal) -> u64 {
    let pages = journal.pages.values().map(|p| p.rev + 1).max().unwrap_or(0);
    journal.next_rev.max(pages)
}

/// Hands out a page `rev` never used in this journal (at least 1) and moves
/// the counter past it.
fn issue_rev(journal: &mut WorkJournal) -> u64 {
    let rev = rev_floor(journal).max(1);
    journal.next_rev = rev + 1;
    rev
}

/// Changes the title and/or body of an existing page, bumping its `rev`
/// when either actually changes. With `base_rev` (the `rev` of the copy the
/// change was made on), a page whose `rev` differs was saved by someone
/// else since: refused with [`WorkJournalError::PageChanged`], nothing
/// changed. Without it the change always applies (older callers).
pub fn update_page(
    journal: &mut WorkJournal,
    date: &str,
    title: Option<String>,
    body: Option<Value>,
    base_rev: Option<u64>,
) -> WorkJournalResult<()> {
    let page = journal
        .pages
        .get_mut(date)
        .ok_or_else(|| WorkJournalError::PageNotFound(date.to_string()))?;
    if base_rev.is_some_and(|base| base != page.rev) {
        return Err(WorkJournalError::PageChanged(date.to_string()));
    }
    let mut changed = false;
    if let Some(title) = title {
        changed |= page.title != title;
        page.title = title;
    }
    if let Some(body) = body {
        changed |= page.body != body;
        page.body = body;
    }
    if changed {
        let rev = issue_rev(journal);
        if let Some(page) = journal.pages.get_mut(date) {
            page.rev = rev;
        }
    }
    Ok(())
}

/// Gives every page of a journal coming back from a backup or the safety
/// copy a new `rev` past every rev of the journal it replaces (`floor`, see
/// [`rev_floor`]), so no save based on a page of the replaced journal can
/// match it.
fn bump_revs_past(journal: &mut WorkJournal, floor: u64) {
    journal.next_rev = journal.next_rev.max(floor);
    let dates: Vec<String> = journal.pages.keys().cloned().collect();
    for date in dates {
        let rev = issue_rev(journal);
        if let Some(page) = journal.pages.get_mut(&date) {
            page.rev = rev;
        }
    }
}

/// Removes a page and, when needed, records its date in `deleted_dates` so the
/// auto-creation pass never brings it back.
///
/// The date is recorded when the page was auto-created, or when the
/// auto-creation pass has already reached it: on or before the later of
/// `last_auto_created_date` and `today` (the caller's local `YYYY-MM-DD`, if
/// known). A manual page for a date the pass has not reached yet is simply
/// removed, so that day's automatic page still appears.
pub fn delete_page(
    journal: &mut WorkJournal,
    date: &str,
    today: Option<&str>,
) -> WorkJournalResult<()> {
    let Some(page) = journal.pages.remove(date) else {
        return Err(WorkJournalError::PageNotFound(date.to_string()));
    };
    // ISO dates compare correctly as strings.
    let reached = journal.last_auto_created_date.as_deref().max(today);
    let already_reached = reached.is_some_and(|last| date <= last);
    if page.origin == PageOrigin::Auto || already_reached {
        journal.deleted_dates.insert(date.to_string());
    }
    Ok(())
}

/// Shallow-merges `patch` into the journal settings: each top-level key sent
/// overwrites or adds that key; keys not sent are kept. So a frontend holding
/// a stale copy cannot roll back keys the backend wrote since.
pub fn merge_settings(
    journal: &mut WorkJournal,
    patch: Map<String, Value>,
) -> WorkJournalResult<()> {
    let mut merged = match serde_json::to_value(&journal.settings) {
        Ok(Value::Object(map)) => map,
        Ok(_) => Map::new(),
        Err(e) => return Err(WorkJournalError::Serialize(e)),
    };
    merged.extend(patch);
    journal.settings =
        serde_json::from_value(Value::Object(merged)).map_err(WorkJournalError::InvalidSettings)?;
    Ok(())
}

/// [`merge_settings`] on the journal at `path`, saved. A `backup_folder` that
/// is the journal's own folder, or a `model` a run would refuse, is refused
/// and nothing is saved. A blank model (the user's default) is allowed.
pub fn update_settings(path: &Path, patch: Map<String, Value>) -> WorkJournalResult<WorkJournal> {
    let model = patch
        .get("model")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|model| !model.is_empty());
    if let Some(model) = model {
        if !crate::core::work_journal_run::is_safe_model(model) {
            return Err(WorkJournalError::InvalidModel(model.to_string()));
        }
    }
    let folder = patch
        .get("backup_folder")
        .and_then(Value::as_str)
        .filter(|folder| !folder.trim().is_empty());
    if let Some(folder) = folder {
        ensure_not_journal_folder(path, Path::new(folder))?;
    }
    modify(path, |j| merge_settings(j, patch))
}

/// A folder in the form two folders are compared in: canonicalized when it
/// exists (else made absolute), `\\?\` stripped, trailing separators dropped,
/// and lowercased on Windows, where paths ignore case.
fn comparable_folder(folder: &Path) -> String {
    let resolved = std::fs::canonicalize(folder)
        .or_else(|_| std::path::absolute(folder))
        .unwrap_or_else(|_| folder.to_path_buf());
    let text = normalize_extended_path(&resolved.to_string_lossy());
    let text = text.trim_end_matches(['\\', '/']);
    if cfg!(windows) {
        text.to_lowercase()
    } else {
        text.to_string()
    }
}

/// Refuses `folder` as the backup folder when it is the folder holding the
/// journal at `path`: the backup would overwrite the live file with itself,
/// so there would be no second copy.
fn ensure_not_journal_folder(path: &Path, folder: &Path) -> WorkJournalResult<()> {
    let Some(journal_folder) = path.parent() else {
        return Ok(());
    };
    if comparable_folder(folder) == comparable_folder(journal_folder) {
        return Err(WorkJournalError::BackupFolderIsJournalFolder);
    }
    Ok(())
}

/// `<folder>/work-journal.json`, the one backup file (overwritten each time).
pub fn backup_path(folder: &Path) -> PathBuf {
    folder.join(FILE_NAME)
}

/// `<folder>/work-journal.md`, the backup's readable copy (overwritten with
/// the JSON, never read back).
pub fn readable_backup_path(folder: &Path) -> PathBuf {
    folder.join(work_journal_markdown::FILE_NAME)
}

/// True when a backup is due: none recorded yet, the record is unreadable or
/// in the future (a clock set back), or it is [`BACKUP_INTERVAL_HOURS`] old.
pub fn backup_due(last_backup_at: Option<&str>, now: DateTime<Utc>) -> bool {
    let Some(last) = last_backup_at else {
        return true;
    };
    match DateTime::parse_from_rfc3339(last) {
        Ok(last) => {
            let age = now.signed_duration_since(last.with_timezone(&Utc));
            age < TimeDelta::zero() || age >= TimeDelta::hours(BACKUP_INTERVAL_HOURS)
        }
        Err(_) => true,
    }
}

/// The configured backup folder, if one is set (blank counts as unset).
fn configured_backup_folder(journal: &WorkJournal) -> Option<PathBuf> {
    journal
        .settings
        .backup_folder
        .as_deref()
        .filter(|folder| !folder.trim().is_empty())
        .map(PathBuf::from)
}

/// Writes the journal at `path` to its backup folder now, then records
/// `last_backup_at` in the journal. Refused when no folder is set or the
/// folder is missing; on any failure the journal file is left untouched,
/// except that a newly created `journal_id` may already be saved.
pub fn backup_now(path: &Path, now: DateTime<Utc>) -> WorkJournalResult<WorkJournal> {
    let journal = load(path)?;
    let folder = configured_backup_folder(&journal).ok_or(WorkJournalError::NoBackupFolder)?;
    write_backup(path, journal, &folder, now)
}

/// "Back up now" without the user's go-ahead to replace a backup that may
/// not be this install's (see [`backup_owner`]): refused with
/// [`WorkJournalError::BackupBelongsToOtherComputer`] for another computer's
/// backup and [`WorkJournalError::BackupUnreadableAskFirst`] for one that
/// cannot be read, else the same as [`backup_now`].
pub fn backup_now_if_ours(path: &Path, now: DateTime<Utc>) -> WorkJournalResult<WorkJournal> {
    let journal = load(path)?;
    let folder = configured_backup_folder(&journal).ok_or(WorkJournalError::NoBackupFolder)?;
    match backup_owner(&journal, &folder) {
        BackupOwnerKind::Ours => {}
        BackupOwnerKind::Theirs => return Err(WorkJournalError::BackupBelongsToOtherComputer),
        BackupOwnerKind::Unknown => return Err(WorkJournalError::BackupUnreadableAskFirst),
    }
    write_backup(path, journal, &folder, now)
}

/// Only the `settings.journal_id` of a backup file; serde skips the rest.
#[derive(Deserialize)]
struct BackupOwner {
    #[serde(default)]
    settings: BackupOwnerSettings,
}

#[derive(Default, Deserialize)]
struct BackupOwnerSettings {
    #[serde(default)]
    journal_id: Option<String>,
}

/// Who wrote the backup already in the backup folder (see [`backup_owner`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BackupOwnerKind {
    /// No backup there, or this install's own (or an id-less one).
    Ours,
    /// Another install's: its `journal_id` is not this journal's.
    Theirs,
    /// It cannot be read or parsed (an online-only file while offline, a
    /// permission error, a half-synced file...), so it may be anyone's.
    Unknown,
}

/// Reads only the `journal_id` of `<folder>/work-journal.json`. No file is
/// [`BackupOwnerKind::Ours`]. A backup without an id (an older Maestro's,
/// or this install's own from before ids existed) also counts as ours, so
/// existing users are not blocked. Any other read or parse failure is
/// [`BackupOwnerKind::Unknown`]: replacing it could wipe another computer's
/// newest backup, while skipping only costs a retry.
fn backup_owner(journal: &WorkJournal, folder: &Path) -> BackupOwnerKind {
    let bytes = match std::fs::read(backup_path(folder)) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return BackupOwnerKind::Ours,
        Err(e) => {
            log::warn!("The Work Journal backup cannot be read: {e}");
            return BackupOwnerKind::Unknown;
        }
    };
    let theirs = match serde_json::from_slice::<BackupOwner>(&bytes) {
        Ok(owner) => owner.settings.journal_id,
        Err(e) => {
            log::warn!("The Work Journal backup's id cannot be read: {e}");
            return BackupOwnerKind::Unknown;
        }
    };
    match theirs.filter(|id| !id.trim().is_empty()) {
        None => BackupOwnerKind::Ours,
        Some(theirs) if journal.settings.journal_id.as_deref() == Some(theirs.as_str()) => {
            BackupOwnerKind::Ours
        }
        Some(_) => BackupOwnerKind::Theirs,
    }
}

/// The automatic backup (start-up, hourly, and right after a folder is
/// chosen): runs when a folder is set and [`backup_due`] says so. `None`
/// (nothing written anywhere) when no folder is set or it is not due.
///
/// Guard: while this journal has never been backed up from here (no
/// `last_backup_at`, which a folder change also clears), an existing
/// `<folder>/work-journal.json` is never replaced automatically. It may be
/// another machine's backup, and replacing it could wipe the only copy. Only
/// the file's existence is checked; the backup is never read. "Back up now"
/// ([`backup_now`]) is the explicit override.
///
/// Second guard, after the first backup too: a backup another computer wrote
/// to the same (synced) folder, or one that cannot be read, is never
/// replaced automatically (see [`backup_owner`]); only its `journal_id` is
/// read.
pub fn backup_if_due(path: &Path, now: DateTime<Utc>) -> WorkJournalResult<Option<WorkJournal>> {
    let journal = load(path)?;
    let Some(folder) = configured_backup_folder(&journal) else {
        return Ok(None);
    };
    if !backup_due(journal.settings.last_backup_at.as_deref(), now) {
        return Ok(None);
    }
    automatic_backup(path, journal, &folder, now).map(Some)
}

/// The backup when Maestro closes, so the day's last writing reaches it:
/// written every time a folder is set (not only when due), with the same
/// guards as [`backup_if_due`], so it never replaces a backup this install
/// has not written. `None` (nothing written) when no folder is set.
pub fn backup_on_close(path: &Path, now: DateTime<Utc>) -> WorkJournalResult<Option<WorkJournal>> {
    let journal = load(path)?;
    let Some(folder) = configured_backup_folder(&journal) else {
        return Ok(None);
    };
    automatic_backup(path, journal, &folder, now).map(Some)
}

/// An automatic backup (see [`backup_if_due`] for its two guards) into
/// `folder`, which is set.
fn automatic_backup(
    path: &Path,
    journal: WorkJournal,
    folder: &Path,
    now: DateTime<Utc>,
) -> WorkJournalResult<WorkJournal> {
    // Before the guard, which would mistake the journal itself for a backup.
    ensure_not_journal_folder(path, folder)?;
    let last_backup_at = journal.settings.last_backup_at.as_deref();
    let never_backed_up = !matches!(last_backup_at, Some(at) if !at.trim().is_empty());
    if never_backed_up && backup_path(folder).exists() {
        return Err(WorkJournalError::AutoBackupWouldReplaceUnknownBackup);
    }
    match backup_owner(&journal, folder) {
        BackupOwnerKind::Ours => {}
        BackupOwnerKind::Theirs => {
            return Err(WorkJournalError::AutoBackupWouldReplaceOtherComputersBackup)
        }
        BackupOwnerKind::Unknown => {
            return Err(WorkJournalError::AutoBackupCannotReadExistingBackup)
        }
    }
    write_backup(path, journal, folder, now)
}

/// Checks the folder exists (never creates it, unlike [`save`]) and is not
/// the journal's own folder, writes the backup crash-safely and then its
/// readable copy (never when the JSON failed), then saves the local journal
/// with the new `last_backup_at`. The backup carries that same
/// time, and this install's `journal_id`. A missing id is created here and
/// saved locally before the backup is written, so the folder never holds an
/// id this install did not keep.
fn write_backup(
    path: &Path,
    mut journal: WorkJournal,
    folder: &Path,
    now: DateTime<Utc>,
) -> WorkJournalResult<WorkJournal> {
    if !folder.is_dir() {
        let shown = folder.display().to_string();
        return Err(if folder.exists() {
            WorkJournalError::BackupFolderNotAFolder(shown)
        } else {
            WorkJournalError::BackupFolderMissing(shown)
        });
    }
    ensure_not_journal_folder(path, folder)?;
    let target = backup_path(folder);
    if journal
        .settings
        .journal_id
        .as_deref()
        .is_none_or(|id| id.trim().is_empty())
    {
        journal.settings.journal_id = Some(uuid::Uuid::new_v4().to_string());
        save(path, &journal).map_err(|e| {
            WorkJournalError::BackupWrite(format!(
                "this computer's backup id could not be saved: {e}"
            ))
        })?;
    }
    journal.settings.last_backup_at = Some(now.to_rfc3339_opts(SecondsFormat::Secs, true));
    let bytes = serde_json::to_vec_pretty(&journal).map_err(WorkJournalError::Serialize)?;
    let readable = work_journal_markdown::render(&journal);
    atomic_write_durable(&target, &bytes).map_err(WorkJournalError::BackupWrite)?;
    // Only after the JSON is in place; a failure here still records the time,
    // since the JSON, the backup restore reads, is written.
    let readable_written = atomic_write_durable(&readable_backup_path(folder), readable.as_bytes());
    save(path, &journal).map_err(|e| WorkJournalError::BackupTimeNotSaved(e.to_string()))?;
    readable_written.map_err(WorkJournalError::ReadableCopyNotWritten)?;
    Ok(journal)
}

/// The safety copy's file name, next to the journal.
pub const SAFETY_COPY_FILE_NAME: &str = "work-journal.before-restore.json";

/// `<journal folder>/work-journal.before-restore.json`: the journal as it was
/// before the last restore. Only one is kept; the next restore overwrites it.
pub fn safety_copy_path(path: &Path) -> PathBuf {
    path.with_file_name(SAFETY_COPY_FILE_NAME)
}

/// The file name of the journal as it was just before the last undo.
pub const BEFORE_UNDO_FILE_NAME: &str = "work-journal.before-undo.json";

/// `<journal folder>/work-journal.before-undo.json`: the journal an undo
/// replaced, kept so the undo itself can be reversed by hand. Only one is
/// kept; the next undo overwrites it. It never offers an undo in the app.
pub fn before_undo_path(path: &Path) -> PathBuf {
    path.with_file_name(BEFORE_UNDO_FILE_NAME)
}

/// Where an undo moves the safety copy it used, under a name that offers no
/// undo, before deleting it.
fn consumed_safety_copy_path(path: &Path) -> PathBuf {
    path.with_file_name("work-journal.safety-copy.consumed.json")
}

/// True while a safety copy exists AND reads as a journal, so "Undo restore"
/// has something it can put back. An unreadable safety copy (for example the
/// bytes of a corrupt journal that was restored over) is kept on disk for
/// manual recovery, but offers no undo.
pub fn can_undo_restore(path: &Path) -> bool {
    load_existing(&safety_copy_path(path)).is_ok()
}

/// What the automatic backup does after a restore or undo, for the notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AutoBackupAfterRestore {
    /// A folder is set and already holds a backup: the automatic backup
    /// leaves it alone until "Back up now".
    Paused,
    /// A folder is set but holds no backup yet: the next automatic backup
    /// writes one as usual.
    Runs,
    /// No folder is set: there is no automatic backup.
    NoFolder,
}

/// [`AutoBackupAfterRestore`] for a journal just written by a restore or
/// undo (whose `last_backup_at` is always cleared).
pub fn auto_backup_after_restore(journal: &WorkJournal) -> AutoBackupAfterRestore {
    match configured_backup_folder(journal) {
        None => AutoBackupAfterRestore::NoFolder,
        Some(folder) if backup_path(&folder).exists() => AutoBackupAfterRestore::Paused,
        Some(_) => AutoBackupAfterRestore::Runs,
    }
}

/// The file "Restore from backup" reads by default: the backup in the
/// configured folder. Refused when no folder is set.
pub fn default_restore_source(path: &Path) -> WorkJournalResult<PathBuf> {
    let journal = load(path)?;
    configured_backup_folder(&journal)
        .map(|folder| backup_path(&folder))
        .ok_or(WorkJournalError::RestoreNoBackupFolder)
}

/// The local journal as [`current_journal`] returns it: its exact bytes, its
/// settings and its [`rev_floor`].
type CurrentJournal = (Vec<u8>, WorkJournalSettings, u64);

/// The local journal as restore and undo see it: its exact bytes (a missing
/// file counts as an empty journal), its settings and its [`rev_floor`]
/// (empty and 0 when missing or unreadable).
///
/// A local journal from a newer Maestro is refused ("update Maestro first"),
/// so an older layout never replaces it. One that cannot be read as a journal
/// at all (corrupt) has empty settings but can still be restored over: its
/// bytes go into the safety copy unchanged.
fn current_journal(path: &Path) -> WorkJournalResult<CurrentJournal> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let empty = serde_json::to_vec_pretty(&WorkJournal::default())
                .map_err(WorkJournalError::Serialize)?;
            return Ok((empty, WorkJournalSettings::default(), 0));
        }
        Err(e) => return Err(WorkJournalError::Read(e)),
    };
    let journal = match std::str::from_utf8(&bytes) {
        Ok(text) => match parse_journal(text) {
            Ok(journal) => Some(journal),
            Err(e @ WorkJournalError::NewerLayout { .. }) => return Err(e),
            Err(e) => {
                log::warn!("Restoring over a work journal that cannot be read: {e}");
                None
            }
        },
        Err(e) => {
            log::warn!("Restoring over a work journal that is not UTF-8 text: {e}");
            None
        }
    };
    let Some(journal) = journal else {
        return Ok((bytes, WorkJournalSettings::default(), 0));
    };
    let floor = rev_floor(&journal);
    Ok((bytes, journal.settings, floor))
}

/// The settings rules for a journal coming back from a backup or the safety
/// copy: every setting stays this machine's own (the file holds the settings
/// of whoever wrote it, which may be another machine or a crafted file), so
/// only the pages, deleted dates and last auto-created date come from the
/// file. A Granola choice not yet made here stays unasked, and the report
/// folder, model and schedule never change by restoring.
///
/// The candidate run state (last run time, last attempt time and the dates
/// waiting for a retry) is this machine's own too, so it is kept: the next
/// run continues from where it left off instead of suggesting the whole day
/// again (lines a restore removed included). The file's run state is never
/// taken, so an old value from it cannot replay days of suggestions.
///
/// Only the last backup time is cleared, so the automatic backup leaves the
/// backup folder alone until "Back up now".
fn keep_local_settings(journal: &mut WorkJournal, local_settings: WorkJournalSettings) {
    journal.settings = local_settings;
    journal.settings.last_backup_at = None;
}

/// "Restore from backup": replaces the whole journal at `path` with the
/// backup at `source` (never a merge). Steps, each stopping with nothing
/// else changed on failure:
///
/// 1. Read `source`: missing, corrupt or newer-layout files are refused; an
///    older layout is upgraded.
/// 2. Read the local journal (see [`current_journal`]).
/// 3. Write its exact bytes as the safety copy, crash-safely.
/// 4. Save the backup's pages with this machine's own settings (see
///    [`keep_local_settings`]).
///
/// The safety copy is written before the journal on purpose: whenever the
/// journal was replaced, the safety copy is the journal from just before.
/// The cost: a restore that fails at step 4 has already replaced the
/// previous safety copy (with the current journal, which stays unchanged).
///
/// Returns the saved journal.
pub fn restore_from(path: &Path, source: &Path) -> WorkJournalResult<WorkJournal> {
    let mut restored = load_existing(source).map_err(|e| {
        let file = source.display().to_string();
        match e {
            WorkJournalError::Read(io) if io.kind() == std::io::ErrorKind::NotFound => {
                WorkJournalError::RestoreFileMissing(file)
            }
            // The bare I/O cause: the read error's own text names the journal.
            WorkJournalError::Read(io) => WorkJournalError::RestoreSourceUnusable {
                file,
                cause: io.to_string(),
            },
            other => WorkJournalError::RestoreSourceUnusable {
                file,
                cause: other.to_string(),
            },
        }
    })?;
    let (current_bytes, local_settings, rev_floor) = current_journal(path)?;
    let safety = safety_copy_path(path);
    if let Some(parent) = safety.parent() {
        std::fs::create_dir_all(parent).map_err(WorkJournalError::CreateDir)?;
    }
    atomic_write_durable(&safety, &current_bytes).map_err(WorkJournalError::SafetyCopyNotSaved)?;
    keep_local_settings(&mut restored, local_settings);
    bump_revs_past(&mut restored, rev_floor);
    save(path, &restored)?;
    Ok(restored)
}

/// Moves a file, retrying briefly like the atomic write does, since
/// antivirus or OneDrive can hold a file for a moment.
fn move_file(from: &Path, to: &Path) -> Result<(), String> {
    rename_with_retry(from, to, || Ok(()), |a, b| std::fs::rename(a, b))
}

/// After a failed undo step, moves the set-aside safety copy back so undo is
/// offered again, and returns the error to report: `cause`, or, when even
/// the move back fails, one that names where the safety copy now is.
fn put_safety_copy_back(
    consumed: &Path,
    safety: &Path,
    cause: WorkJournalError,
) -> WorkJournalError {
    match move_file(consumed, safety) {
        Ok(()) => cause,
        Err(back) => WorkJournalError::SafetyCopyLeftAside {
            cause: cause.to_string(),
            back,
        },
    }
}

/// "Undo restore": puts the safety copy back as the journal (with the same
/// settings rules as a restore: the current settings stay). Undo works once.
/// Steps, each stopping with the journal unchanged on failure:
///
/// 1. Read the safety copy: missing means nothing to undo; an unreadable one
///    is refused and left on disk.
/// 2. Move the safety copy aside under a name that offers no undo. If a
///    program holding it (antivirus, OneDrive) blocks this, the undo is
///    refused, so a finished undo never leaves "Undo restore" enabled.
/// 3. Write the current journal's exact bytes to
///    `work-journal.before-undo.json`, crash-safely, so the undo itself can
///    be reversed by hand (one such file, overwritten by the next undo).
/// 4. Save the journal.
/// 5. Delete the moved-aside copy; a failure there only logs, since that
///    file offers no undo.
///
/// If step 3 or 4 fails, the safety copy is moved back so undo is offered
/// again; if even that fails, the error names the moved-aside file.
pub fn undo_restore(path: &Path) -> WorkJournalResult<WorkJournal> {
    let safety = safety_copy_path(path);
    let mut previous = load_existing(&safety).map_err(|e| match e {
        WorkJournalError::Read(io) if io.kind() == std::io::ErrorKind::NotFound => {
            WorkJournalError::NothingToUndo
        }
        WorkJournalError::Read(io) => WorkJournalError::SafetyCopyUnreadable(io.to_string()),
        other => WorkJournalError::SafetyCopyUnreadable(other.to_string()),
    })?;
    let (current_bytes, local_settings, rev_floor) = current_journal(path)?;
    let consumed = consumed_safety_copy_path(path);
    move_file(&safety, &consumed).map_err(WorkJournalError::SafetyCopyNotSetAside)?;
    let before_undo = before_undo_path(path);
    if let Err(e) = atomic_write_durable(&before_undo, &current_bytes) {
        let cause = WorkJournalError::BeforeUndoCopyNotSaved(e);
        return Err(put_safety_copy_back(&consumed, &safety, cause));
    }
    keep_local_settings(&mut previous, local_settings);
    bump_revs_past(&mut previous, rev_floor);
    if let Err(e) = save(path, &previous) {
        return Err(put_safety_copy_back(&consumed, &safety, e));
    }
    if let Err(e) = std::fs::remove_file(&consumed) {
        log::warn!("Undo restore done, but the used safety copy could not be deleted: {e}");
    }
    Ok(previous)
}

/// The default page title, e.g. `Wed 14 Oct 2026`: short weekday, day without
/// a leading zero, short month, year. Always English: chrono's plain
/// `format` never uses the system locale.
pub fn default_title(date: NaiveDate) -> String {
    date.format("%a %-d %b %Y").to_string()
}

/// The body of a new weekday page: what TipTap's `editor.getJSON()` returns
/// for an empty editor.
pub fn empty_page_body() -> Value {
    serde_json::json!({"type": "doc", "content": [{"type": "paragraph"}]})
}

/// The body of a new Saturday or Sunday page: one paragraph saying `Weekend`.
pub fn weekend_page_body() -> Value {
    serde_json::json!({
        "type": "doc",
        "content": [{"type": "paragraph", "content": [{"type": "text", "text": "Weekend"}]}]
    })
}

/// Makes sure every day has its page, up to `today` (`YYYY-MM-DD`).
///
/// - No `last_auto_created_date` yet (first run): only today's page.
/// - Otherwise every date from the day after `last_auto_created_date` up to
///   today inclusive.
/// - Dates in `deleted_dates` and dates that already have a page (manual or
///   auto) are skipped; gap-filling still moves past them.
/// - New pages are auto pages with the [`default_title`]; Saturday and Sunday
///   get [`weekend_page_body`], other days [`empty_page_body`].
/// - `last_auto_created_date` moves forward to today, never backwards (a
///   clock set back creates nothing).
/// - `today` must be `YYYY-MM-DD` with a year in 2000..=2100; a stored anchor
///   outside that is treated as damaged (first-run behaviour).
///
/// Returns whether the journal changed.
pub fn ensure_pages(journal: &mut WorkJournal, today: &str) -> WorkJournalResult<bool> {
    let today = parse_day_page_date(today)?;
    let anchor = match journal
        .last_auto_created_date
        .as_deref()
        .map(parse_day_page_date)
    {
        Some(Ok(anchor)) => Some(anchor),
        Some(Err(_)) => {
            log::warn!("Ignoring an invalid last auto-created date in the work journal");
            None
        }
        None => None,
    };
    let first = match anchor {
        Some(anchor) if anchor >= today => return Ok(false),
        Some(anchor) => anchor.succ_opt().unwrap_or(today),
        None => today,
    };

    for date in first.iter_days().take_while(|d| *d <= today) {
        let key = date.format("%Y-%m-%d").to_string();
        if journal.pages.contains_key(&key) || journal.deleted_dates.contains(&key) {
            continue;
        }
        let body = match date.weekday() {
            Weekday::Sat | Weekday::Sun => weekend_page_body(),
            _ => empty_page_body(),
        };
        create_page(journal, &key, default_title(date), body, PageOrigin::Auto)?;
    }
    journal.last_auto_created_date = Some(today.format("%Y-%m-%d").to_string());
    Ok(true)
}

/// Loads the journal at `path`, runs [`ensure_pages`] for `today`, and saves
/// only when something changed. Returns the (saved) journal and whether a
/// page was created. An invalid `today` is refused before the file is read.
pub fn ensure_pages_in_file(path: &Path, today: &str) -> WorkJournalResult<(WorkJournal, bool)> {
    parse_day_page_date(today)?;
    let mut journal = load(path)?;
    let pages_before = journal.pages.len();
    if ensure_pages(&mut journal, today)? {
        save(path, &journal)?;
    }
    let created = journal.pages.len() > pages_before;
    Ok((journal, created))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::atomic_write::test_hooks::{block_durable_writes_to, leftover_temps};
    use serde_json::json;
    use tempfile::tempdir;

    fn tiptap_body() -> Value {
        json!({
            "type": "doc",
            "content": [
                {
                    "type": "paragraph",
                    "content": [
                        {
                            "type": "text",
                            "text": "Shipped the parser \u{2713}",
                            "marks": [
                                { "type": "textStyle", "attrs": { "color": "#ff0000" } },
                                { "type": "highlight", "attrs": { "color": null } }
                            ]
                        }
                    ]
                },
                {
                    "type": "taskList",
                    "content": [
                        { "type": "taskItem", "attrs": { "checked": true }, "content": [] }
                    ]
                }
            ],
            "zLast": 1.5,
            "aFirst": [1, 2, 3]
        })
    }

    #[test]
    fn test_load_missing_file_returns_empty_journal_and_writes_nothing() {
        let dir = tempdir().unwrap();
        let folder = dir.path().join("app-data").join("work-journal");
        let path = journal_path(&folder);

        let journal = load(&path).unwrap();

        assert_eq!(journal, WorkJournal::default());
        assert_eq!(journal.layout_version, 1);
        assert!(journal.pages.is_empty());
        assert!(!path.exists(), "loading must not create the file");
        assert!(!folder.exists(), "loading must not create folders");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn test_load_existing_refuses_a_missing_file() {
        let dir = tempdir().unwrap();
        let path = journal_path(dir.path());

        let err = load_existing(&path).unwrap_err();

        assert!(
            matches!(&err, WorkJournalError::Read(e) if e.kind() == std::io::ErrorKind::NotFound),
            "got: {err}"
        );
        assert!(!path.exists());
    }

    #[test]
    fn test_work_journal_dir_uses_non_empty_override() {
        let custom = std::env::temp_dir().join("devtest-journal");
        assert_eq!(dir_from_override(Some(custom.clone().into())), custom);
        let default = artifact_base_dir("work-journal");
        assert_eq!(dir_from_override(Some(OsString::new())), default);
        assert_eq!(dir_from_override(None), default);
    }

    #[test]
    fn test_saved_page_round_trips_after_restart() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("work-journal"));
        let body = tiptap_body();

        modify(&path, |j| {
            create_page(
                j,
                "2026-10-14",
                "Wed 14 Oct 2026".into(),
                body.clone(),
                PageOrigin::Manual,
            )
        })
        .unwrap();

        // A "restart": a fresh load from disk.
        let reloaded = load(&path).unwrap();
        let page = &reloaded.pages["2026-10-14"];
        assert_eq!(page.date, "2026-10-14");
        assert_eq!(page.title, "Wed 14 Oct 2026");
        assert_eq!(page.origin, PageOrigin::Manual);
        assert_eq!(page.body, body);
        assert_eq!(
            serde_json::to_string(&page.body).unwrap(),
            serde_json::to_string(&body).unwrap(),
            "body keeps key order and values exactly"
        );
    }

    #[test]
    fn test_newer_layout_is_refused_and_file_untouched() {
        let dir = tempdir().unwrap();
        let path = journal_path(dir.path());
        let text = r#"{"layout_version": 2, "pages": {}, "future_field": true}"#;
        std::fs::write(&path, text).unwrap();

        let err = load(&path).unwrap_err();
        assert!(matches!(
            err,
            WorkJournalError::NewerLayout {
                found: 2,
                supported: 1
            }
        ));
        assert!(
            err.to_string().contains("Update Maestro first"),
            "got: {err}"
        );

        let err = modify(&path, |j| delete_page(j, "2026-10-14", None)).unwrap_err();
        assert!(matches!(err, WorkJournalError::NewerLayout { .. }));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    }

    #[test]
    fn test_older_layout_is_upgraded_in_memory_only() {
        let dir = tempdir().unwrap();
        let path = journal_path(dir.path());
        let text = r#"{"layout_version": 0, "pages": {"2026-10-13": {"date": "2026-10-13",
            "title": "Tue 13 Oct 2026", "body": {"type": "doc"}, "origin": "auto"}},
            "deleted_dates": ["2026-10-12"]}"#;
        std::fs::write(&path, text).unwrap();

        let journal = load(&path).unwrap();

        assert_eq!(journal.layout_version, LAYOUT_VERSION);
        assert_eq!(journal.pages["2026-10-13"].origin, PageOrigin::Auto);
        assert!(journal.deleted_dates.contains("2026-10-12"));
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            text,
            "an upgrade is written only with the next change"
        );
    }

    #[test]
    fn test_upgrade_hook_sets_current_version() {
        let upgraded = upgrade(json!({"layout_version": 0, "pages": {}}), 0);
        assert_eq!(upgraded["layout_version"], json!(LAYOUT_VERSION));
        assert_eq!(upgraded["pages"], json!({}));
    }

    #[test]
    fn test_missing_layout_version_and_bad_json_are_refused() {
        assert!(matches!(
            parse_journal(r#"{"pages": {}}"#).unwrap_err(),
            WorkJournalError::MissingLayoutVersion
        ));
        let bad_json = parse_journal("{not json").unwrap_err();
        assert!(matches!(bad_json, WorkJournalError::Parse(_)));
        assert!(
            bad_json.to_string().contains("not valid JSON"),
            "got: {bad_json}"
        );
    }

    #[test]
    fn test_wrong_shape_file_has_its_own_message() {
        let err = parse_journal(r#"{"layout_version": 1, "pages": "oops"}"#).unwrap_err();

        assert!(matches!(err, WorkJournalError::Shape(_)), "got: {err}");
        let message = err.to_string();
        assert!(
            message.contains("not in the expected layout"),
            "got: {message}"
        );
        assert!(!message.contains("not valid JSON"), "got: {message}");
    }

    #[test]
    fn test_delete_page_records_deleted_date() {
        let dir = tempdir().unwrap();
        let path = journal_path(dir.path());
        modify(&path, |j| {
            create_page(j, "2026-10-14", "t".into(), json!({}), PageOrigin::Auto)
        })
        .unwrap();

        let journal = modify(&path, |j| delete_page(j, "2026-10-14", None)).unwrap();

        assert!(!journal.pages.contains_key("2026-10-14"));
        assert!(journal.deleted_dates.contains("2026-10-14"));
        let reloaded = load(&path).unwrap();
        assert!(reloaded.deleted_dates.contains("2026-10-14"));
        assert!(reloaded.pages.is_empty());
    }

    #[test]
    fn test_deleting_a_future_manual_page_does_not_block_its_auto_page() {
        let mut journal = journal_anchored_at("2026-10-15");
        create_page(
            &mut journal,
            "2026-10-20",
            "t".into(),
            json!({}),
            PageOrigin::Manual,
        )
        .unwrap();

        delete_page(&mut journal, "2026-10-20", Some("2026-10-15")).unwrap();

        assert!(!journal.deleted_dates.contains("2026-10-20"));
        ensure_pages(&mut journal, "2026-10-20").unwrap();
        let page = &journal.pages["2026-10-20"];
        assert_eq!(page.origin, PageOrigin::Auto);
    }

    #[test]
    fn test_deleting_todays_auto_page_still_blocks_it() {
        let mut journal = WorkJournal::default();
        ensure_pages(&mut journal, "2026-10-15").unwrap();

        delete_page(&mut journal, "2026-10-15", None).unwrap();

        assert!(journal.deleted_dates.contains("2026-10-15"));
        ensure_pages(&mut journal, "2026-10-15").unwrap();
        assert!(!journal.pages.contains_key("2026-10-15"));
    }

    #[test]
    fn test_deleting_a_past_manual_page_still_blocks_it() {
        let mut journal = journal_anchored_at("2026-10-15");
        create_page(
            &mut journal,
            "2026-10-10",
            "t".into(),
            json!({}),
            PageOrigin::Manual,
        )
        .unwrap();

        delete_page(&mut journal, "2026-10-10", None).unwrap();

        assert!(journal.deleted_dates.contains("2026-10-10"));
    }

    #[test]
    fn test_deleting_a_manual_page_on_the_anchor_date_still_blocks_it() {
        let mut journal = journal_anchored_at("2026-10-15");
        create_page(
            &mut journal,
            "2026-10-15",
            "t".into(),
            json!({}),
            PageOrigin::Manual,
        )
        .unwrap();

        delete_page(&mut journal, "2026-10-15", None).unwrap();

        assert!(journal.deleted_dates.contains("2026-10-15"));
    }

    #[test]
    fn test_deleting_todays_manual_page_before_the_auto_pass_still_blocks_it() {
        // The auto pass last ran yesterday; today's page was made by hand.
        let mut journal = journal_anchored_at("2026-10-14");
        create_page(
            &mut journal,
            "2026-10-15",
            "t".into(),
            json!({}),
            PageOrigin::Manual,
        )
        .unwrap();

        delete_page(&mut journal, "2026-10-15", Some("2026-10-15")).unwrap();

        assert!(journal.deleted_dates.contains("2026-10-15"));
        ensure_pages(&mut journal, "2026-10-15").unwrap();
        assert!(!journal.pages.contains_key("2026-10-15"));
    }

    #[test]
    fn test_delete_missing_page_is_refused() {
        let mut journal = WorkJournal::default();
        let err = delete_page(&mut journal, "2026-10-14", None).unwrap_err();
        assert!(matches!(err, WorkJournalError::PageNotFound(_)));
        assert!(journal.deleted_dates.is_empty());
    }

    #[test]
    fn test_create_page_for_existing_date_is_refused_and_file_unchanged() {
        let dir = tempdir().unwrap();
        let path = journal_path(dir.path());
        modify(&path, |j| {
            create_page(
                j,
                "2026-10-14",
                "first".into(),
                json!({"a": 1}),
                PageOrigin::Auto,
            )
        })
        .unwrap();
        let before = std::fs::read_to_string(&path).unwrap();

        let err = modify(&path, |j| {
            create_page(
                j,
                "2026-10-14",
                "second".into(),
                json!({}),
                PageOrigin::Manual,
            )
        })
        .unwrap_err();

        assert!(matches!(err, WorkJournalError::PageExists(_)));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
    }

    #[test]
    fn test_deleted_date_can_be_created_again_by_hand() {
        let mut journal = WorkJournal::default();
        create_page(
            &mut journal,
            "2026-10-14",
            "t".into(),
            json!({}),
            PageOrigin::Auto,
        )
        .unwrap();
        delete_page(&mut journal, "2026-10-14", None).unwrap();

        create_page(
            &mut journal,
            "2026-10-14",
            "again".into(),
            json!({}),
            PageOrigin::Manual,
        )
        .unwrap();

        assert_eq!(journal.pages["2026-10-14"].origin, PageOrigin::Manual);
    }

    #[test]
    fn test_create_page_rejects_invalid_dates() {
        let mut journal = WorkJournal::default();
        for bad in ["2026-1-5", "2026-02-30", "14/10/2026", "", "../x"] {
            let err = create_page(&mut journal, bad, "t".into(), json!({}), PageOrigin::Manual)
                .unwrap_err();
            assert!(matches!(err, WorkJournalError::InvalidDate(_)), "{bad}");
        }
        assert!(journal.pages.is_empty());
    }

    #[test]
    fn test_update_page_changes_only_given_fields() {
        let mut journal = WorkJournal::default();
        create_page(
            &mut journal,
            "2026-10-14",
            "old".into(),
            json!({"v": 1}),
            PageOrigin::Auto,
        )
        .unwrap();

        update_page(&mut journal, "2026-10-14", Some("new".into()), None, None).unwrap();
        assert_eq!(journal.pages["2026-10-14"].title, "new");
        assert_eq!(journal.pages["2026-10-14"].body, json!({"v": 1}));

        update_page(
            &mut journal,
            "2026-10-14",
            None,
            Some(json!({"v": 2})),
            None,
        )
        .unwrap();
        assert_eq!(journal.pages["2026-10-14"].title, "new");
        assert_eq!(journal.pages["2026-10-14"].body, json!({"v": 2}));
        assert_eq!(journal.pages["2026-10-14"].origin, PageOrigin::Auto);

        let err = update_page(&mut journal, "2026-10-15", None, None, None).unwrap_err();
        assert!(matches!(err, WorkJournalError::PageNotFound(_)));
        // The frontend matches this text (isPageNotFound).
        assert_eq!(err.to_string(), "No work journal page for 2026-10-15");
    }

    #[test]
    fn test_update_with_a_stale_base_rev_is_refused_and_leaves_the_page_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let path = journal_path(dir.path());
        let date = "2026-10-15";
        modify(&path, |j| {
            create_page(j, date, "Day".into(), json!({"v": 1}), PageOrigin::Auto)
        })
        .unwrap();
        // The pop-out saves first, based on the new page's rev 1.
        modify(&path, |j| {
            update_page(j, date, None, Some(json!({"v": "accepted"})), Some(1))
        })
        .unwrap();
        let before = std::fs::read(&path).unwrap();

        // The pane's save was made on rev 1 too: refused, file untouched.
        let err = modify(&path, |j| {
            update_page(
                j,
                date,
                Some("Mine".into()),
                Some(json!({"v": "older"})),
                Some(1),
            )
        })
        .unwrap_err();
        assert!(matches!(err, WorkJournalError::PageChanged(ref d) if d == date));
        // The frontend matches this code (`WORK_JOURNAL_PAGE_CHANGED_CODE`).
        assert!(err.to_string().starts_with("PAGE_CHANGED: "));
        assert_eq!(std::fs::read(&path).unwrap(), before);
        let page = &load(&path).unwrap().pages[date];
        assert_eq!(page.body, json!({"v": "accepted"}));
        assert_eq!(page.title, "Day");
        assert_eq!(page.rev, 2);
    }

    #[test]
    fn test_an_appended_line_bumps_the_rev_and_a_current_base_saves() {
        let mut journal = WorkJournal::default();
        let date = "2026-10-15";
        create_page(
            &mut journal,
            date,
            "Day".into(),
            json!({"v": 1}),
            PageOrigin::Auto,
        )
        .unwrap();
        assert_eq!(journal.pages[date].rev, 1);

        // Accepting a suggestion saves the page with its new line.
        update_page(
            &mut journal,
            date,
            None,
            Some(json!({"v": [1, "line"]})),
            Some(1),
        )
        .unwrap();
        assert_eq!(journal.pages[date].rev, 2);
        update_page(&mut journal, date, Some("New".into()), None, Some(2)).unwrap();
        assert_eq!(journal.pages[date].rev, 3);
        assert_eq!(journal.pages[date].body, json!({"v": [1, "line"]}));
        // Saving the same text again changes nothing, so the rev stays.
        update_page(&mut journal, date, Some("New".into()), None, Some(3)).unwrap();
        assert_eq!(journal.pages[date].rev, 3);
    }

    #[test]
    fn test_a_page_deleted_and_created_again_never_reuses_a_rev() {
        let dir = tempfile::tempdir().unwrap();
        let path = journal_path(dir.path());
        let date = "2026-10-15";
        let create = |path: &Path| {
            modify(path, |j| {
                create_page(j, date, "Day".into(), json!({"v": 1}), PageOrigin::Manual)
            })
            .unwrap()
        };
        create(&path);
        modify(&path, |j| {
            update_page(j, date, None, Some(json!({"v": 2})), Some(1))
        })
        .unwrap();
        modify(&path, |j| delete_page(j, date, None)).unwrap();

        // The counter is in the file, so the new page starts past every old rev.
        let again = create(&path).pages[date].rev;
        assert_eq!(again, 3);
        for old in [0, 1, 2] {
            let err = modify(&path, |j| {
                update_page(j, date, None, Some(json!({"v": "stale"})), Some(old))
            })
            .unwrap_err();
            assert!(matches!(err, WorkJournalError::PageChanged(_)));
        }
        modify(&path, |j| {
            update_page(j, date, None, Some(json!({"v": 3})), Some(again))
        })
        .unwrap();
        assert_eq!(load(&path).unwrap().pages[date].rev, 4);
    }

    #[test]
    fn test_update_without_a_base_rev_still_saves() {
        let mut journal = WorkJournal::default();
        let date = "2026-10-15";
        create_page(
            &mut journal,
            date,
            "Day".into(),
            json!({"v": 1}),
            PageOrigin::Auto,
        )
        .unwrap();
        update_page(&mut journal, date, None, Some(json!({"v": 2})), Some(1)).unwrap();

        update_page(&mut journal, date, Some("Old caller".into()), None, None).unwrap();
        assert_eq!(journal.pages[date].title, "Old caller");
        assert_eq!(journal.pages[date].rev, 3);
    }

    #[test]
    fn test_a_page_without_rev_in_an_older_file_reads_as_rev_0() {
        let text = r#"{"layout_version": 1, "pages": {"2026-10-14": {"date": "2026-10-14",
            "title": "Tue", "body": {"type": "doc"}, "origin": "auto"}}}"#;
        let journal = parse_journal(text).unwrap();
        assert_eq!(journal.pages["2026-10-14"].rev, 0);
    }

    #[test]
    fn test_settings_round_trip_and_keep_unknown_keys() {
        let dir = tempdir().unwrap();
        let path = journal_path(dir.path());
        let patch = json!({"from_a_newer_build": {"x": 1}});

        modify(&path, |j| {
            merge_settings(j, patch.as_object().unwrap().clone())
        })
        .unwrap();

        let reloaded = load(&path).unwrap();
        assert_eq!(reloaded.settings.extra.len(), 1);
        assert_eq!(
            reloaded.settings.extra["from_a_newer_build"],
            json!({"x": 1})
        );
    }

    #[test]
    fn test_settings_refuse_an_invalid_model_and_change_nothing() {
        let dir = tempdir().unwrap();
        let path = journal_path(dir.path());
        let other = dir.path().join("OneDrive");
        let save = |patch: Value| update_settings(&path, patch.as_object().unwrap().clone());
        save(json!({ "model": "sonnet" })).unwrap();
        let before = std::fs::read_to_string(&path).unwrap();

        for bad in ["claude opus", " -p ", "opus;rm"] {
            let patch = json!({ "model": bad, "backup_folder": other.to_string_lossy() });
            let err = save(patch).unwrap_err();
            assert!(
                matches!(err, WorkJournalError::InvalidModel(_)),
                "{bad}: got {err}"
            );
            // Word for word what a suggestions run and a report say about it.
            let run_err = crate::core::work_journal_run::claude_args(Some(bad), None).unwrap_err();
            assert_eq!(err.to_string(), run_err, "{bad}");
            let report_err = crate::core::work_journal_report::claude_args(Some(bad)).unwrap_err();
            assert_eq!(err.to_string(), report_err, "{bad}");
            assert_eq!(std::fs::read_to_string(&path).unwrap(), before, "{bad}");
        }

        let saved = save(json!({ "model": "claude-opus-5-5[1m]" })).unwrap();
        assert_eq!(saved.settings.model.as_deref(), Some("claude-opus-5-5[1m]"));
        for blank in [json!(null), json!(""), json!("   ")] {
            save(json!({ "model": blank.clone() })).unwrap();
        }
        save(json!({ "model": null })).unwrap();
        assert!(load(&path).unwrap().settings.model.is_none());
    }

    #[test]
    fn test_merge_settings_keeps_keys_not_sent() {
        let mut journal = WorkJournal::default();
        let backend = json!({"last_backup_at": "2026-10-15T09:00:00Z", "mode": "a"});
        merge_settings(&mut journal, backend.as_object().unwrap().clone()).unwrap();

        // A stale frontend copy sends only the key it changed.
        let patch = json!({"mode": "b", "added": true});
        merge_settings(&mut journal, patch.as_object().unwrap().clone()).unwrap();

        let extra = &journal.settings.extra;
        assert_eq!(
            journal.settings.last_backup_at.as_deref(),
            Some("2026-10-15T09:00:00Z")
        );
        assert_eq!(extra["mode"], json!("b"), "a sent key overwrites");
        assert_eq!(extra["added"], json!(true), "a new key is added");
    }

    #[test]
    fn test_save_writes_through_temp_then_rename() {
        let dir = tempdir().unwrap();
        let path = journal_path(dir.path());
        std::fs::write(&path, r#"{"layout_version": 1}"#).unwrap();

        // Fail the temp-file step: a save that writes the temp first must
        // fail before it ever touches the real file.
        let block = block_durable_writes_to(&path);
        let mut journal = WorkJournal::default();
        create_page(
            &mut journal,
            "2026-10-14",
            "t".into(),
            json!({}),
            PageOrigin::Manual,
        )
        .unwrap();
        let err = save(&path, &journal).unwrap_err();
        assert!(matches!(err, WorkJournalError::Write(_)), "got: {err}");
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            r#"{"layout_version": 1}"#
        );

        // Unblocked, the save lands and the temp file is consumed.
        drop(block);
        save(&path, &journal).unwrap();
        assert!(
            leftover_temps(dir.path()).is_empty(),
            "the rename consumes the temp file"
        );
        assert!(load(&path).unwrap().pages.contains_key("2026-10-14"));
    }

    #[test]
    fn test_newer_layout_error_says_update_maestro_first() {
        let err = WorkJournalError::NewerLayout {
            found: 3,
            supported: 1,
        };
        assert_eq!(
            err.to_string(),
            "The work journal was saved by a newer Maestro (layout version 3, this version \
             reads up to 1). Update Maestro first."
        );
    }

    fn day(date: &str) -> NaiveDate {
        NaiveDate::parse_from_str(date, "%Y-%m-%d").unwrap()
    }

    fn journal_anchored_at(date: &str) -> WorkJournal {
        WorkJournal {
            last_auto_created_date: Some(date.to_string()),
            ..WorkJournal::default()
        }
    }

    #[test]
    fn test_ensure_first_run_creates_only_today() {
        let mut journal = WorkJournal::default();

        let changed = ensure_pages(&mut journal, "2026-10-14").unwrap();

        assert!(changed);
        assert_eq!(journal.pages.len(), 1, "no back-fill on the first run");
        let page = &journal.pages["2026-10-14"];
        assert_eq!(page.date, "2026-10-14");
        assert_eq!(page.title, "Wed 14 Oct 2026");
        assert_eq!(page.body, empty_page_body());
        assert_eq!(page.origin, PageOrigin::Auto);
        assert_eq!(
            journal.last_auto_created_date.as_deref(),
            Some("2026-10-14")
        );
    }

    #[test]
    fn test_ensure_gap_fills_three_days_with_weekend_bodies() {
        // Last auto-created on Friday; today is Monday.
        let mut journal = journal_anchored_at("2026-10-16");

        ensure_pages(&mut journal, "2026-10-19").unwrap();

        let dates: Vec<&str> = journal.pages.keys().map(String::as_str).collect();
        assert_eq!(dates, ["2026-10-17", "2026-10-18", "2026-10-19"]);
        let sat = &journal.pages["2026-10-17"];
        assert_eq!(sat.title, "Sat 17 Oct 2026");
        assert_eq!(sat.body, weekend_page_body());
        let sun = &journal.pages["2026-10-18"];
        assert_eq!(sun.title, "Sun 18 Oct 2026");
        assert_eq!(sun.body, weekend_page_body());
        let mon = &journal.pages["2026-10-19"];
        assert_eq!(mon.title, "Mon 19 Oct 2026");
        assert_eq!(mon.body, empty_page_body());
        assert!(journal.pages.values().all(|p| p.origin == PageOrigin::Auto));
        assert_eq!(
            journal.last_auto_created_date.as_deref(),
            Some("2026-10-19")
        );
    }

    #[test]
    fn test_ensure_gap_fills_weekdays_with_empty_bodies() {
        let mut journal = journal_anchored_at("2026-10-12");

        ensure_pages(&mut journal, "2026-10-15").unwrap();

        let dates: Vec<&str> = journal.pages.keys().map(String::as_str).collect();
        assert_eq!(dates, ["2026-10-13", "2026-10-14", "2026-10-15"]);
        assert!(journal.pages.values().all(|p| p.body == empty_page_body()));
    }

    #[test]
    fn test_ensure_never_recreates_a_deleted_date_and_still_advances() {
        let mut journal = journal_anchored_at("2026-10-12");
        journal.deleted_dates.insert("2026-10-13".to_string());

        ensure_pages(&mut journal, "2026-10-14").unwrap();

        assert!(!journal.pages.contains_key("2026-10-13"));
        assert!(journal.pages.contains_key("2026-10-14"));
        assert_eq!(
            journal.last_auto_created_date.as_deref(),
            Some("2026-10-14")
        );

        // The next day's run starts after the anchor, so the deleted day stays gone.
        ensure_pages(&mut journal, "2026-10-15").unwrap();
        let dates: Vec<&str> = journal.pages.keys().map(String::as_str).collect();
        assert_eq!(dates, ["2026-10-14", "2026-10-15"]);
        assert!(journal.deleted_dates.contains("2026-10-13"));
    }

    #[test]
    fn test_ensure_anchors_on_last_auto_date_not_newest_page() {
        // Yesterday's auto page was deleted; the newest remaining page is older.
        let mut journal = journal_anchored_at("2026-10-13");
        create_page(
            &mut journal,
            "2026-10-12",
            "Mon 12 Oct 2026".into(),
            empty_page_body(),
            PageOrigin::Auto,
        )
        .unwrap();
        journal.deleted_dates.insert("2026-10-13".to_string());

        ensure_pages(&mut journal, "2026-10-14").unwrap();

        assert!(!journal.pages.contains_key("2026-10-13"));
        assert!(journal.pages.contains_key("2026-10-14"));
    }

    #[test]
    fn test_ensure_deleted_today_on_first_run_is_skipped_but_anchored() {
        let mut journal = WorkJournal::default();
        journal.deleted_dates.insert("2026-10-14".to_string());

        assert!(ensure_pages(&mut journal, "2026-10-14").unwrap());

        assert!(journal.pages.is_empty());
        assert_eq!(
            journal.last_auto_created_date.as_deref(),
            Some("2026-10-14")
        );
    }

    #[test]
    fn test_ensure_leaves_existing_manual_and_auto_pages_untouched() {
        let mut journal = journal_anchored_at("2026-10-12");
        let manual_body = json!({"type": "doc", "content": [{"type": "paragraph",
            "content": [{"type": "text", "text": "My notes"}]}]});
        create_page(
            &mut journal,
            "2026-10-13",
            "My own title".into(),
            manual_body.clone(),
            PageOrigin::Manual,
        )
        .unwrap();
        create_page(
            &mut journal,
            "2026-10-14",
            "Edited auto title".into(),
            json!({"v": 1}),
            PageOrigin::Auto,
        )
        .unwrap();

        ensure_pages(&mut journal, "2026-10-15").unwrap();

        let manual = &journal.pages["2026-10-13"];
        assert_eq!(manual.title, "My own title");
        assert_eq!(manual.body, manual_body);
        assert_eq!(manual.origin, PageOrigin::Manual);
        let auto = &journal.pages["2026-10-14"];
        assert_eq!(auto.title, "Edited auto title");
        assert_eq!(auto.body, json!({"v": 1}));
        assert!(journal.pages.contains_key("2026-10-15"));
        assert_eq!(journal.pages.len(), 3);
    }

    #[test]
    fn test_ensure_midnight_rollover_creates_only_the_new_day() {
        let mut journal = WorkJournal::default();
        ensure_pages(&mut journal, "2026-10-14").unwrap();

        assert!(ensure_pages(&mut journal, "2026-10-15").unwrap());

        let dates: Vec<&str> = journal.pages.keys().map(String::as_str).collect();
        assert_eq!(dates, ["2026-10-14", "2026-10-15"]);
        assert_eq!(
            journal.last_auto_created_date.as_deref(),
            Some("2026-10-15")
        );
    }

    #[test]
    fn test_ensure_same_day_or_clock_set_back_changes_nothing() {
        let mut journal = journal_anchored_at("2026-10-14");
        let before = journal.clone();

        assert!(!ensure_pages(&mut journal, "2026-10-14").unwrap());
        assert!(!ensure_pages(&mut journal, "2026-10-10").unwrap());

        assert_eq!(journal, before, "the anchor never moves backwards");
    }

    #[test]
    fn test_ensure_gap_fill_crosses_month_and_year() {
        let mut journal = journal_anchored_at("2026-12-30");

        ensure_pages(&mut journal, "2027-01-02").unwrap();

        let titles: Vec<&str> = journal.pages.values().map(|p| p.title.as_str()).collect();
        assert_eq!(
            titles,
            ["Thu 31 Dec 2026", "Fri 1 Jan 2027", "Sat 2 Jan 2027"]
        );
        assert_eq!(journal.pages["2027-01-02"].body, weekend_page_body());
    }

    #[test]
    fn test_ensure_rejects_invalid_today() {
        let mut journal = journal_anchored_at("2026-10-12");
        let before = journal.clone();
        for bad in [
            "2026-10-5",
            "2026-02-30",
            "15/10/2026",
            "",
            "today",
            "+262142-12-31",
            "9999-12-31",
            "1999-12-31",
            "2101-01-01",
        ] {
            let err = ensure_pages(&mut journal, bad).unwrap_err();
            assert!(matches!(err, WorkJournalError::InvalidDate(_)), "{bad}");
        }
        assert_eq!(journal, before);
    }

    #[test]
    fn test_ensure_treats_an_invalid_anchor_as_first_run() {
        let mut journal = journal_anchored_at("not-a-date");

        ensure_pages(&mut journal, "2026-10-14").unwrap();

        assert_eq!(journal.pages.len(), 1);
        assert!(journal.pages.contains_key("2026-10-14"));
        assert_eq!(
            journal.last_auto_created_date.as_deref(),
            Some("2026-10-14")
        );
    }

    #[test]
    fn test_ensure_treats_an_out_of_range_anchor_as_first_run() {
        for damaged in ["1970-01-01", "+262142-12-31", "9999-12-31"] {
            let mut journal = journal_anchored_at(damaged);

            ensure_pages(&mut journal, "2026-10-14").unwrap();

            let dates: Vec<&str> = journal.pages.keys().map(String::as_str).collect();
            assert_eq!(dates, ["2026-10-14"], "{damaged}");
            assert_eq!(
                journal.last_auto_created_date.as_deref(),
                Some("2026-10-14")
            );
        }
    }

    #[test]
    fn test_ensure_ignores_a_future_manual_page_when_gap_filling() {
        // The wrong rule "start after max(anchor, newest page)" would create nothing.
        let mut journal = journal_anchored_at("2026-10-12");
        create_page(
            &mut journal,
            "2026-10-20",
            "Planned".into(),
            json!({"v": 1}),
            PageOrigin::Manual,
        )
        .unwrap();

        ensure_pages(&mut journal, "2026-10-14").unwrap();

        let dates: Vec<&str> = journal.pages.keys().map(String::as_str).collect();
        assert_eq!(dates, ["2026-10-13", "2026-10-14", "2026-10-20"]);
        assert_eq!(journal.pages["2026-10-20"].title, "Planned");
        assert_eq!(
            journal.last_auto_created_date.as_deref(),
            Some("2026-10-14")
        );
    }

    #[test]
    fn test_default_title_single_digit_day_has_no_leading_zero() {
        assert_eq!(default_title(day("2026-10-05")), "Mon 5 Oct 2026");
        assert_eq!(default_title(day("2026-03-01")), "Sun 1 Mar 2026");
    }

    #[test]
    fn test_default_title_for_each_weekday() {
        let expected = [
            ("2026-10-12", "Mon 12 Oct 2026"),
            ("2026-10-13", "Tue 13 Oct 2026"),
            ("2026-10-14", "Wed 14 Oct 2026"),
            ("2026-10-15", "Thu 15 Oct 2026"),
            ("2026-10-16", "Fri 16 Oct 2026"),
            ("2026-10-17", "Sat 17 Oct 2026"),
            ("2026-10-18", "Sun 18 Oct 2026"),
        ];
        for (date, title) in expected {
            assert_eq!(default_title(day(date)), title);
        }
    }

    #[test]
    fn test_page_bodies_match_tiptap_json() {
        assert_eq!(
            empty_page_body(),
            json!({"type": "doc", "content": [{"type": "paragraph"}]})
        );
        assert_eq!(
            weekend_page_body(),
            json!({"type": "doc", "content": [{"type": "paragraph",
                "content": [{"type": "text", "text": "Weekend"}]}]})
        );
    }

    #[test]
    fn test_ensure_in_file_saves_and_returns_the_journal() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("work-journal"));

        let (journal, created) = ensure_pages_in_file(&path, "2026-10-14").unwrap();

        assert!(created);
        assert!(journal.pages.contains_key("2026-10-14"));
        assert_eq!(
            load(&path).unwrap(),
            journal,
            "the returned journal is the saved one"
        );
    }

    #[test]
    fn test_ensure_in_file_does_not_save_when_nothing_changed() {
        let dir = tempdir().unwrap();
        let path = journal_path(dir.path());
        // Compact JSON: any save would rewrite it pretty-printed.
        let text = r#"{"layout_version":1,"last_auto_created_date":"2026-10-14"}"#;
        std::fs::write(&path, text).unwrap();

        let (journal, created) = ensure_pages_in_file(&path, "2026-10-14").unwrap();

        assert!(!created);
        assert!(journal.pages.is_empty());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    }

    #[test]
    fn test_ensure_in_file_reports_no_page_created_when_every_day_has_one() {
        let dir = tempdir().unwrap();
        let path = journal_path(dir.path());
        modify(&path, |j| {
            create_page(
                j,
                "2026-10-14",
                "Kept".into(),
                empty_page_body(),
                PageOrigin::Manual,
            )
        })
        .unwrap();

        // The anchor moves (a save), but no page is created.
        let (journal, created) = ensure_pages_in_file(&path, "2026-10-14").unwrap();

        assert!(!created);
        assert_eq!(journal.pages.len(), 1);
        assert_eq!(
            journal.last_auto_created_date.as_deref(),
            Some("2026-10-14")
        );
    }

    #[test]
    fn test_ensure_in_file_rejects_invalid_today_without_writing() {
        let dir = tempdir().unwrap();
        let path = journal_path(dir.path());

        let err = ensure_pages_in_file(&path, "2026-13-01").unwrap_err();

        assert!(matches!(err, WorkJournalError::InvalidDate(_)));
        assert!(!path.exists());
    }

    fn at(rfc3339: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(rfc3339)
            .unwrap()
            .with_timezone(&Utc)
    }

    /// A journal with one page and `backup_folder` set, saved at `path`.
    fn journal_with_backup_folder(path: &Path, folder: &Path) {
        modify(path, |j| {
            create_page(
                j,
                "2026-10-15",
                "Thu 15 Oct 2026".into(),
                tiptap_body(),
                PageOrigin::Manual,
            )?;
            let patch = json!({ "backup_folder": folder.to_string_lossy() });
            merge_settings(j, patch.as_object().unwrap().clone())
        })
        .unwrap();
    }

    #[test]
    fn test_backup_due_when_none_old_unreadable_or_future() {
        let now = at("2026-10-15T12:00:00Z");
        assert!(backup_due(None, now), "no backup yet");
        assert!(
            backup_due(Some("2026-10-14T12:00:00Z"), now),
            "exactly a day"
        );
        assert!(backup_due(Some("2026-10-10T08:00:00Z"), now), "days old");
        assert!(backup_due(Some("not a time"), now), "unreadable");
        assert!(
            backup_due(Some("2026-10-16T12:00:00Z"), now),
            "clock set back"
        );
        assert!(
            !backup_due(Some("2026-10-15T11:00:00Z"), now),
            "an hour ago"
        );
        assert!(
            !backup_due(Some("2026-10-14T12:00:01Z"), now),
            "just under a day"
        );
        assert!(
            !backup_due(Some("2026-10-15T13:00:00+02:00"), now),
            "offsets are compared in UTC (11:00Z)"
        );
    }

    #[test]
    fn test_backup_settings_round_trip_as_named_fields() {
        let journal = parse_journal(
            r#"{"layout_version": 1, "settings": {"backup_folder": "D:\\Sync",
                "last_backup_at": "2026-10-15T09:00:00Z", "other": 1}}"#,
        )
        .unwrap();
        assert_eq!(journal.settings.backup_folder.as_deref(), Some("D:\\Sync"));
        assert_eq!(
            journal.settings.last_backup_at.as_deref(),
            Some("2026-10-15T09:00:00Z")
        );
        assert_eq!(
            journal.settings.extra.len(),
            1,
            "only unknown keys in extra"
        );

        let empty = serde_json::to_value(WorkJournalSettings::default()).unwrap();
        assert_eq!(empty, json!({}), "unset fields are not written");
    }

    #[test]
    fn test_granola_opt_in_is_unset_yes_or_no_and_patched_alone() {
        let mut journal =
            parse_journal(r#"{"layout_version": 1, "settings": {"model": "haiku"}}"#).unwrap();
        assert_eq!(
            journal.settings.granola_opt_in, None,
            "absent = not asked yet"
        );

        let patch = |value: Value| Map::from_iter([("granola_opt_in".to_string(), value)]);
        merge_settings(&mut journal, patch(json!(true))).unwrap();
        assert_eq!(journal.settings.granola_opt_in, Some(true));
        assert_eq!(
            journal.settings.model.as_deref(),
            Some("haiku"),
            "other keys kept"
        );
        assert!(
            journal.settings.extra.is_empty(),
            "a named field, not an extra key"
        );
        assert_eq!(
            serde_json::to_value(&journal.settings).unwrap()["granola_opt_in"],
            json!(true)
        );

        merge_settings(&mut journal, patch(json!(false))).unwrap();
        assert_eq!(journal.settings.granola_opt_in, Some(false));
        merge_settings(&mut journal, patch(Value::Null)).unwrap();
        assert_eq!(journal.settings.granola_opt_in, None);
        assert!(merge_settings(&mut journal, patch(json!("yes"))).is_err());
    }

    #[test]
    fn test_backup_now_writes_the_journal_and_records_the_time() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        std::fs::create_dir(&folder).unwrap();
        journal_with_backup_folder(&path, &folder);
        let now = at("2026-10-15T12:34:56Z");

        let saved = backup_now(&path, now).unwrap();

        assert_eq!(
            saved.settings.last_backup_at.as_deref(),
            Some("2026-10-15T12:34:56Z")
        );
        let backup = std::fs::read_to_string(backup_path(&folder)).unwrap();
        let backed_up = parse_journal(&backup).unwrap();
        assert_eq!(backed_up, saved, "the backup is the whole saved journal");
        assert_eq!(backed_up.pages["2026-10-15"].body, tiptap_body());
        assert_eq!(load(&path).unwrap(), saved, "the time is saved locally");
        assert!(leftover_temps(&folder).is_empty());

        // One backup file and its readable copy, overwritten each time.
        backup_now(&path, at("2026-10-16T08:00:00Z")).unwrap();
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 2);
        let again = parse_journal(&std::fs::read_to_string(backup_path(&folder)).unwrap());
        assert_eq!(
            again.unwrap().settings.last_backup_at.as_deref(),
            Some("2026-10-16T08:00:00Z")
        );
    }

    #[test]
    fn test_backup_writes_through_temp_then_rename() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("backup");
        std::fs::create_dir(&folder).unwrap();
        journal_with_backup_folder(&path, &folder);
        let target = backup_path(&folder);
        std::fs::write(&target, "previous backup").unwrap();
        // An id already kept, so a new one is not saved before the backup.
        modify(&path, |j| {
            j.settings.journal_id = Some("this-install".into());
            Ok(())
        })
        .unwrap();
        let journal_before = std::fs::read_to_string(&path).unwrap();

        // Fail the temp-file step: a backup that writes the temp first must
        // fail before it touches the previous backup or the journal.
        let block = block_durable_writes_to(&target);
        let err = backup_now(&path, at("2026-10-15T12:00:00Z")).unwrap_err();
        assert!(
            matches!(err, WorkJournalError::BackupWrite(_)),
            "got: {err}"
        );
        assert!(err.to_string().starts_with("Backup failed: "), "got: {err}");
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "previous backup");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), journal_before);

        drop(block);
        backup_now(&path, at("2026-10-15T12:00:00Z")).unwrap();
        assert!(
            leftover_temps(&folder).is_empty(),
            "the rename consumes the temp file"
        );
        assert!(parse_journal(&std::fs::read_to_string(&target).unwrap()).is_ok());
    }

    #[test]
    fn test_backup_that_cannot_be_moved_into_place_errors_and_leaves_no_temp_file() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("backup");
        std::fs::create_dir(&folder).unwrap();
        journal_with_backup_folder(&path, &folder);
        // An id already kept, so the journal is not saved before the backup.
        modify(&path, |j| {
            j.settings.journal_id = Some("this-install".into());
            Ok(())
        })
        .unwrap();
        // A folder where the backup file goes: the temp file is written, but
        // renaming it over the folder fails (on Windows and on Linux alike).
        let target = backup_path(&folder);
        std::fs::create_dir(&target).unwrap();
        std::fs::write(target.join("keep.txt"), "inside").unwrap();
        let journal_before = std::fs::read_to_string(&path).unwrap();

        let err = backup_now(&path, at("2026-10-15T12:00:00Z")).unwrap_err();

        assert!(
            matches!(err, WorkJournalError::BackupWrite(_)),
            "got: {err}"
        );
        assert!(err.to_string().starts_with("Backup failed: "), "got: {err}");
        assert!(
            leftover_temps(&folder).is_empty(),
            "the failed write removes its temp file"
        );
        let names: Vec<_> = std::fs::read_dir(&folder)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names, vec![std::ffi::OsString::from(FILE_NAME)]);
        assert!(target.is_dir());
        assert_eq!(
            std::fs::read_to_string(target.join("keep.txt")).unwrap(),
            "inside"
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), journal_before);
    }

    #[test]
    fn test_backup_to_a_missing_folder_errors_and_leaves_the_journal_untouched() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("deleted-folder");
        journal_with_backup_folder(&path, &folder);
        let before = std::fs::read_to_string(&path).unwrap();

        let err = backup_now(&path, at("2026-10-15T12:00:00Z")).unwrap_err();
        assert!(
            matches!(err, WorkJournalError::BackupFolderMissing(_)),
            "got: {err}"
        );
        assert!(err.to_string().contains("does not exist"), "got: {err}");

        let err = backup_if_due(&path, at("2026-10-15T12:00:00Z")).unwrap_err();
        assert!(matches!(err, WorkJournalError::BackupFolderMissing(_)));

        assert!(!folder.exists(), "a backup never creates the folder");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
    }

    #[test]
    fn test_backup_into_the_journal_folder_is_refused_and_changes_nothing() {
        let dir = tempdir().unwrap();
        let app = dir.path().join("app");
        let path = journal_path(&app);
        // Saved before the settings guard existed: write_backup must refuse too.
        journal_with_backup_folder(&path, &app);
        let before = std::fs::read_to_string(&path).unwrap();

        let err = backup_now(&path, at("2026-10-15T12:00:00Z")).unwrap_err();
        assert!(
            matches!(err, WorkJournalError::BackupFolderIsJournalFolder),
            "got: {err}"
        );
        assert_eq!(
            err.to_string(),
            "The backup folder cannot be the journal's own folder. Choose a different folder."
        );
        let err = backup_if_due(&path, at("2026-10-15T12:00:00Z")).unwrap_err();
        assert!(matches!(err, WorkJournalError::BackupFolderIsJournalFolder));

        assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
        assert!(load(&path).unwrap().settings.last_backup_at.is_none());
        assert_eq!(std::fs::read_dir(&app).unwrap().count(), 1);
    }

    #[test]
    fn test_settings_refuse_the_journal_folder_and_keep_the_previous_one() {
        let dir = tempdir().unwrap();
        let app = dir.path().join("app");
        let path = journal_path(&app);
        let other = dir.path().join("OneDrive");
        std::fs::create_dir(&other).unwrap();
        let choose = |folder: String| {
            let patch = json!({ "backup_folder": folder, "last_backup_at": null });
            update_settings(&path, patch.as_object().unwrap().clone())
        };

        // A different folder is saved and backs up as before.
        let saved = choose(other.to_string_lossy().into_owned()).unwrap();
        assert_eq!(
            saved.settings.backup_folder.as_deref(),
            Some(other.to_string_lossy().as_ref())
        );
        backup_now(&path, at("2026-10-15T12:00:00Z")).unwrap();
        assert!(backup_path(&other).exists());
        let before = std::fs::read_to_string(&path).unwrap();

        // The journal's folder, however it is spelled, is refused unsaved.
        let mut spellings = vec![
            app.to_string_lossy().into_owned(),
            format!("{}{}", app.display(), std::path::MAIN_SEPARATOR),
            app.join("..").join("app").to_string_lossy().into_owned(),
        ];
        if cfg!(windows) {
            spellings.push(app.to_string_lossy().to_uppercase());
        }
        for spelling in spellings {
            let err = choose(spelling.clone()).unwrap_err();
            assert!(
                matches!(err, WorkJournalError::BackupFolderIsJournalFolder),
                "{spelling}: got {err}"
            );
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                before,
                "{spelling}"
            );
        }
        let kept = load(&path).unwrap().settings;
        assert_eq!(
            kept.backup_folder.as_deref(),
            Some(other.to_string_lossy().as_ref())
        );
        assert!(kept.last_backup_at.is_some());
    }

    #[test]
    fn test_backup_without_a_folder_does_nothing() {
        let dir = tempdir().unwrap();
        let path = journal_path(dir.path());

        assert!(backup_if_due(&path, at("2026-10-15T12:00:00Z"))
            .unwrap()
            .is_none());
        assert!(!path.exists(), "no folder: nothing is written");

        let blank = json!({ "backup_folder": "  " });
        modify(&path, |j| {
            merge_settings(j, blank.as_object().unwrap().clone())
        })
        .unwrap();
        let before = std::fs::read_to_string(&path).unwrap();
        assert!(backup_if_due(&path, at("2026-10-15T12:00:00Z"))
            .unwrap()
            .is_none());
        let err = backup_now(&path, at("2026-10-15T12:00:00Z")).unwrap_err();
        assert!(
            matches!(err, WorkJournalError::NoBackupFolder),
            "got: {err}"
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn test_backup_if_due_runs_only_when_due() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("backup");
        std::fs::create_dir(&folder).unwrap();
        journal_with_backup_folder(&path, &folder);

        let first = backup_if_due(&path, at("2026-10-15T08:00:00Z")).unwrap();
        assert!(first.is_some(), "never backed up: due on start");
        assert!(backup_path(&folder).exists());

        let later_today = backup_if_due(&path, at("2026-10-15T20:00:00Z")).unwrap();
        assert!(later_today.is_none(), "backed up today: not due");

        let next_day = backup_if_due(&path, at("2026-10-16T08:00:00Z"))
            .unwrap()
            .expect("a day later: due");
        assert_eq!(
            next_day.settings.last_backup_at.as_deref(),
            Some("2026-10-16T08:00:00Z")
        );
    }

    /// The old machine's backup; deliberately not valid JSON, since the guard
    /// must only check that the file exists, never read it.
    const FOREIGN_BACKUP: &[u8] = b"another machine's backup \x00 bytes";

    #[test]
    fn test_automatic_backup_never_replaces_a_backup_it_did_not_write() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(backup_path(&folder), FOREIGN_BACKUP).unwrap();
        journal_with_backup_folder(&path, &folder);
        let journal_before = std::fs::read(&path).unwrap();

        let err = backup_if_due(&path, at("2026-10-15T12:00:00Z")).unwrap_err();

        assert!(
            matches!(err, WorkJournalError::AutoBackupWouldReplaceUnknownBackup),
            "got: {err}"
        );
        assert_eq!(
            err.to_string(),
            "Automatic backup skipped: this folder already holds a backup that this Maestro \
             has never written. Press Back up now to replace it, or choose another folder."
        );
        assert_eq!(std::fs::read(backup_path(&folder)).unwrap(), FOREIGN_BACKUP);
        assert_eq!(std::fs::read(&path).unwrap(), journal_before);
        assert!(load(&path).unwrap().settings.last_backup_at.is_none());
        assert!(leftover_temps(&folder).is_empty());
    }

    #[test]
    fn test_automatic_backup_writes_a_first_backup_into_an_empty_folder() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("fresh");
        std::fs::create_dir(&folder).unwrap();
        // No pages at all: an empty journal is backed up like any other.
        let patch = json!({ "backup_folder": folder.to_string_lossy() });
        modify(&path, |j| {
            merge_settings(j, patch.as_object().unwrap().clone())
        })
        .unwrap();

        let saved = backup_if_due(&path, at("2026-10-15T12:00:00Z"))
            .unwrap()
            .expect("never backed up: due");

        let backup = std::fs::read_to_string(backup_path(&folder)).unwrap();
        assert_eq!(parse_journal(&backup).unwrap(), saved);
        assert!(saved.pages.is_empty());
    }

    #[test]
    fn test_automatic_backup_replaces_its_own_earlier_backup() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        std::fs::create_dir(&folder).unwrap();
        journal_with_backup_folder(&path, &folder);
        backup_now(&path, at("2026-10-14T08:00:00Z")).unwrap();

        let saved = backup_if_due(&path, at("2026-10-15T09:00:00Z"))
            .unwrap()
            .expect("a day later: due");

        let backup = std::fs::read_to_string(backup_path(&folder)).unwrap();
        assert_eq!(parse_journal(&backup).unwrap(), saved);
        assert_eq!(
            saved.settings.last_backup_at.as_deref(),
            Some("2026-10-15T09:00:00Z")
        );
    }

    #[test]
    fn test_back_up_now_replaces_a_backup_it_did_not_write() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(backup_path(&folder), FOREIGN_BACKUP).unwrap();
        journal_with_backup_folder(&path, &folder);

        let saved = backup_now(&path, at("2026-10-15T12:00:00Z")).unwrap();

        let backup = std::fs::read_to_string(backup_path(&folder)).unwrap();
        assert_eq!(parse_journal(&backup).unwrap(), saved);
        assert!(saved.pages.contains_key("2026-10-15"));
    }

    /// Rewrites the backup in `folder` with `settings.journal_id` set to `id`,
    /// or removed when `None` (a backup from an older Maestro). Returns the
    /// new bytes.
    fn set_backup_journal_id(folder: &Path, id: Option<&str>) -> Vec<u8> {
        let text = std::fs::read_to_string(backup_path(folder)).unwrap();
        let mut backup: Value = serde_json::from_str(&text).unwrap();
        let settings = backup["settings"].as_object_mut().unwrap();
        match id {
            Some(id) => settings.insert("journal_id".into(), json!(id)),
            None => settings.remove("journal_id"),
        };
        let bytes = backup.to_string().into_bytes();
        std::fs::write(backup_path(folder), &bytes).unwrap();
        bytes
    }

    fn backup_journal_id(folder: &Path) -> Option<String> {
        let text = std::fs::read_to_string(backup_path(folder)).unwrap();
        parse_journal(&text).unwrap().settings.journal_id
    }

    #[test]
    fn test_first_backup_creates_the_journal_id_once_and_writes_it() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        std::fs::create_dir(&folder).unwrap();
        journal_with_backup_folder(&path, &folder);
        assert!(load(&path).unwrap().settings.journal_id.is_none());

        let first = backup_now(&path, at("2026-10-14T08:00:00Z")).unwrap();
        let id = first
            .settings
            .journal_id
            .clone()
            .expect("created by the first backup");
        assert!(uuid::Uuid::parse_str(&id).is_ok(), "a UUID: {id}");
        assert_eq!(
            load(&path).unwrap().settings.journal_id.as_deref(),
            Some(id.as_str())
        );
        assert_eq!(backup_journal_id(&folder).as_deref(), Some(id.as_str()));

        let later = backup_if_due(&path, at("2026-10-15T09:00:00Z"))
            .unwrap()
            .unwrap();
        assert_eq!(
            later.settings.journal_id.as_deref(),
            Some(id.as_str()),
            "kept"
        );
        assert_eq!(backup_journal_id(&folder).as_deref(), Some(id.as_str()));
    }

    #[test]
    fn test_automatic_backup_skips_another_computers_backup_after_its_first() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        std::fs::create_dir(&folder).unwrap();
        journal_with_backup_folder(&path, &folder);
        backup_now(&path, at("2026-10-14T08:00:00Z")).unwrap();
        // The other computer's daily backup lands in the synced folder.
        let theirs = set_backup_journal_id(&folder, Some("other-computer"));
        let journal_before = std::fs::read(&path).unwrap();

        let err = backup_if_due(&path, at("2026-10-15T09:00:00Z")).unwrap_err();

        assert!(matches!(
            err,
            WorkJournalError::AutoBackupWouldReplaceOtherComputersBackup
        ));
        assert!(err
            .to_string()
            .contains("another computer's Work Journal backup"));
        assert_eq!(std::fs::read(backup_path(&folder)).unwrap(), theirs);
        assert_eq!(std::fs::read(&path).unwrap(), journal_before);
    }

    #[test]
    fn test_automatic_backup_skips_an_id_backup_while_this_install_has_none() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        std::fs::create_dir(&folder).unwrap();
        journal_with_backup_folder(&path, &folder);
        backup_now(&path, at("2026-10-14T08:00:00Z")).unwrap();
        let theirs = set_backup_journal_id(&folder, Some("other-computer"));
        // A journal from before ids existed, already backed up from here.
        modify(&path, |j| {
            j.settings.journal_id = None;
            Ok(())
        })
        .unwrap();

        let err = backup_if_due(&path, at("2026-10-15T09:00:00Z")).unwrap_err();

        assert!(matches!(
            err,
            WorkJournalError::AutoBackupWouldReplaceOtherComputersBackup
        ));
        assert_eq!(std::fs::read(backup_path(&folder)).unwrap(), theirs);
    }

    #[test]
    fn test_automatic_backup_replaces_a_backup_without_an_id() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        std::fs::create_dir(&folder).unwrap();
        journal_with_backup_folder(&path, &folder);
        backup_now(&path, at("2026-10-14T08:00:00Z")).unwrap();
        // As an older Maestro wrote it.
        set_backup_journal_id(&folder, None);

        let saved = backup_if_due(&path, at("2026-10-15T09:00:00Z"))
            .unwrap()
            .unwrap();

        let backup = std::fs::read_to_string(backup_path(&folder)).unwrap();
        assert_eq!(parse_journal(&backup).unwrap(), saved);
        assert!(saved.settings.journal_id.is_some());
    }

    #[test]
    fn test_back_up_now_asks_before_replacing_another_computers_backup() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        std::fs::create_dir(&folder).unwrap();
        journal_with_backup_folder(&path, &folder);
        let own = backup_now_if_ours(&path, at("2026-10-14T08:00:00Z")).unwrap();
        let id = own.settings.journal_id.clone().unwrap();
        let theirs = set_backup_journal_id(&folder, Some("other-computer"));
        let journal_before = std::fs::read(&path).unwrap();

        let err = backup_now_if_ours(&path, at("2026-10-15T12:00:00Z")).unwrap_err();
        assert!(matches!(
            err,
            WorkJournalError::BackupBelongsToOtherComputer
        ));
        assert_eq!(std::fs::read(backup_path(&folder)).unwrap(), theirs);
        assert_eq!(std::fs::read(&path).unwrap(), journal_before);

        // The user agreed: the override replaces it with this install's id.
        let saved = backup_now(&path, at("2026-10-15T12:00:00Z")).unwrap();
        assert_eq!(backup_journal_id(&folder).as_deref(), Some(id.as_str()));
        assert_eq!(saved.settings.journal_id.as_deref(), Some(id.as_str()));
        // And the next automatic backup runs again.
        assert!(backup_if_due(&path, at("2026-10-16T13:00:00Z"))
            .unwrap()
            .is_some());
    }

    #[test]
    fn test_restore_and_undo_keep_the_local_journal_id() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        std::fs::create_dir(&folder).unwrap();
        journal_with_backup_folder(&path, &folder);
        let id = backup_now(&path, at("2026-10-14T08:00:00Z"))
            .unwrap()
            .settings
            .journal_id
            .unwrap();
        set_backup_journal_id(&folder, Some("from-the-file"));

        let restored = restore_from(&path, &backup_path(&folder)).unwrap();
        assert_eq!(restored.settings.journal_id.as_deref(), Some(id.as_str()));

        let undone = undo_restore(&path).unwrap();
        assert_eq!(undone.settings.journal_id.as_deref(), Some(id.as_str()));
    }

    /// A journal backed up once from here, then the backup file replaced by
    /// `bytes`. Returns the journal's bytes after that backup.
    fn backed_up_then_backup_is(path: &Path, folder: &Path, bytes: &[u8]) -> Vec<u8> {
        std::fs::create_dir(folder).unwrap();
        journal_with_backup_folder(path, folder);
        backup_now(path, at("2026-10-14T08:00:00Z")).unwrap();
        std::fs::write(backup_path(folder), bytes).unwrap();
        std::fs::read(path).unwrap()
    }

    #[test]
    fn test_a_backup_that_cannot_be_read_is_never_replaced_without_asking() {
        let mut with_bom = vec![0xEF, 0xBB, 0xBF];
        with_bom.extend_from_slice(br#"{"layout_version": 1, "settings": {}}"#);
        let cases: [(&str, Vec<u8>); 4] = [
            ("a BOM", with_bom),
            (
                "a non-string id",
                br#"{"layout_version": 1, "settings": {"journal_id": 42}}"#.to_vec(),
            ),
            (
                "settings null",
                br#"{"layout_version": 1, "settings": null}"#.to_vec(),
            ),
            (
                "half-synced bytes",
                br#"{"layout_version": 1, "sett"#.to_vec(),
            ),
        ];
        for (case, bytes) in cases {
            let dir = tempdir().unwrap();
            let path = journal_path(&dir.path().join("app"));
            let folder = dir.path().join("OneDrive");
            let journal_before = backed_up_then_backup_is(&path, &folder, &bytes);

            let err = backup_if_due(&path, at("2026-10-15T09:00:00Z")).unwrap_err();
            assert!(
                matches!(err, WorkJournalError::AutoBackupCannotReadExistingBackup),
                "{case}: {err}"
            );
            let err = backup_now_if_ours(&path, at("2026-10-15T09:00:00Z")).unwrap_err();
            assert!(
                matches!(err, WorkJournalError::BackupUnreadableAskFirst),
                "{case}: {err}"
            );
            assert_eq!(
                std::fs::read(backup_path(&folder)).unwrap(),
                bytes,
                "{case}"
            );
            assert_eq!(std::fs::read(&path).unwrap(), journal_before, "{case}");

            // The user agreed: replaced.
            let saved = backup_now(&path, at("2026-10-15T09:00:00Z")).unwrap();
            let backup = std::fs::read_to_string(backup_path(&folder)).unwrap();
            assert_eq!(parse_journal(&backup).unwrap(), saved, "{case}");
        }
    }

    #[test]
    fn test_a_backup_path_that_cannot_be_read_counts_as_unknown() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        std::fs::create_dir(&folder).unwrap();
        journal_with_backup_folder(&path, &folder);
        backup_now(&path, at("2026-10-14T08:00:00Z")).unwrap();
        // A folder where the backup file should be: reading it fails, but
        // not with "not found".
        std::fs::remove_file(backup_path(&folder)).unwrap();
        std::fs::create_dir(backup_path(&folder)).unwrap();

        let journal = load(&path).unwrap();
        assert_eq!(backup_owner(&journal, &folder), BackupOwnerKind::Unknown);
        let err = backup_if_due(&path, at("2026-10-15T09:00:00Z")).unwrap_err();
        assert!(matches!(
            err,
            WorkJournalError::AutoBackupCannotReadExistingBackup
        ));
    }

    #[test]
    fn test_a_new_id_that_cannot_be_kept_locally_is_never_written_to_the_folder() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        std::fs::create_dir(&folder).unwrap();
        journal_with_backup_folder(&path, &folder);
        let before = std::fs::read(&path).unwrap();

        let _block = block_durable_writes_to(&path);
        let err = backup_now(&path, at("2026-10-15T12:00:00Z")).unwrap_err();

        assert!(
            matches!(err, WorkJournalError::BackupWrite(ref m) if m.contains("backup id")),
            "got: {err}"
        );
        assert!(!backup_path(&folder).exists(), "no backup written");
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }

    #[test]
    fn test_folder_change_patch_clears_last_backup_at() {
        let mut journal = WorkJournal::default();
        let first = json!({ "backup_folder": "D:\\Old", "last_backup_at": "2026-10-15T09:00:00Z" });
        merge_settings(&mut journal, first.as_object().unwrap().clone()).unwrap();

        let change = json!({ "backup_folder": "E:\\New", "last_backup_at": null });
        merge_settings(&mut journal, change.as_object().unwrap().clone()).unwrap();

        assert_eq!(journal.settings.backup_folder.as_deref(), Some("E:\\New"));
        assert!(journal.settings.last_backup_at.is_none());
    }

    #[test]
    fn test_backup_folder_that_is_a_file_says_so() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let not_a_folder = dir.path().join("backup.txt");
        std::fs::write(&not_a_folder, "a file").unwrap();
        journal_with_backup_folder(&path, &not_a_folder);
        let before = std::fs::read(&path).unwrap();

        let err = backup_now(&path, at("2026-10-15T12:00:00Z")).unwrap_err();

        assert!(
            matches!(err, WorkJournalError::BackupFolderNotAFolder(_)),
            "got: {err}"
        );
        assert!(
            err.to_string().contains("is a file, not a folder"),
            "got: {err}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert_eq!(std::fs::read_to_string(&not_a_folder).unwrap(), "a file");
    }

    #[test]
    fn test_backup_written_but_time_not_saved_is_reported_as_such() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("backup");
        std::fs::create_dir(&folder).unwrap();
        journal_with_backup_folder(&path, &folder);
        // An id already kept, so the first local save is the time's.
        modify(&path, |j| {
            j.settings.journal_id = Some("this-install".into());
            Ok(())
        })
        .unwrap();
        let before = std::fs::read(&path).unwrap();

        // Fail the journal's own save after the backup has been written.
        let _block = block_durable_writes_to(&path);
        let err = backup_now(&path, at("2026-10-15T12:00:00Z")).unwrap_err();

        assert!(
            matches!(err, WorkJournalError::BackupTimeNotSaved(_)),
            "got: {err}"
        );
        assert!(
            err.to_string()
                .starts_with("Backup written, but the backup time could not be saved"),
            "got: {err}"
        );
        let backup = std::fs::read_to_string(backup_path(&folder)).unwrap();
        assert!(parse_journal(&backup).is_ok(), "the backup itself landed");
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }

    /// A made-up page body: a heading, one entry card and a bold free note.
    fn page_with_card() -> Value {
        json!({
            "type": "doc",
            "content": [
                { "type": "heading", "attrs": { "level": 2 },
                  "content": [{ "type": "text", "text": "Morning" }] },
                { "type": "journalEntry",
                  "attrs": { "time": "09:15", "project": "demo-app", "source": "claude" },
                  "content": [{ "type": "paragraph",
                                "content": [{ "type": "text", "text": "Fixed the login form" }] }] },
                { "type": "paragraph", "content": [
                    { "type": "text", "text": "Remember", "marks": [{ "type": "bold" }] },
                    { "type": "text", "text": " the demo on Friday" }
                ] }
            ]
        })
    }

    /// [`journal_with_backup_folder`] plus a newer page holding a card.
    fn journal_with_card_page(path: &Path, folder: &Path) {
        journal_with_backup_folder(path, folder);
        modify(path, |j| {
            create_page(
                j,
                "2026-10-16",
                "Fri 16 Oct 2026".into(),
                page_with_card(),
                PageOrigin::Auto,
            )
        })
        .unwrap();
    }

    #[test]
    fn test_every_backup_writes_a_readable_copy_beside_the_json() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("backup");
        std::fs::create_dir(&folder).unwrap();
        journal_with_card_page(&path, &folder);

        backup_now(&path, at("2026-10-16T18:00:00Z")).unwrap();

        let readable = std::fs::read_to_string(readable_backup_path(&folder)).unwrap();
        let newest = readable.find("## 2026-10-16 — Fri 16 Oct 2026\n").unwrap();
        let oldest = readable.find("## 2026-10-15 — Thu 15 Oct 2026\n").unwrap();
        assert!(newest < oldest, "newest day first:\n{readable}");
        assert!(
            readable.contains(
                "#### Morning\n\n**09:15** demo-app (claude) Fixed the login form\n\n\
                 **Remember** the demo on Friday\n"
            ),
            "{readable}"
        );
        assert!(
            readable.contains("Shipped the parser \u{2713}"),
            "the older page too"
        );
        assert!(leftover_temps(&folder).is_empty());

        // The automatic and the close backup write it too, replacing it.
        modify(&path, |j| {
            update_page(j, "2026-10-16", Some("Renamed".into()), None, None)
        })
        .unwrap();
        backup_if_due(&path, at("2026-10-17T19:00:00Z"))
            .unwrap()
            .unwrap();
        let after_due = std::fs::read_to_string(readable_backup_path(&folder)).unwrap();
        assert!(after_due.contains("## 2026-10-16 — Renamed\n"));
        modify(&path, |j| {
            update_page(j, "2026-10-16", Some("On close".into()), None, None)
        })
        .unwrap();
        backup_on_close(&path, at("2026-10-17T19:05:00Z"))
            .unwrap()
            .unwrap();
        let after_close = std::fs::read_to_string(readable_backup_path(&folder)).unwrap();
        assert!(after_close.contains("## 2026-10-16 — On close\n"));
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 2);
    }

    #[test]
    fn test_readable_copy_is_not_written_when_the_json_backup_fails() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("backup");
        std::fs::create_dir(&folder).unwrap();
        journal_with_backup_folder(&path, &folder);
        std::fs::write(readable_backup_path(&folder), "previous readable copy").unwrap();

        let _block = block_durable_writes_to(&backup_path(&folder));
        let err = backup_now(&path, at("2026-10-15T12:00:00Z")).unwrap_err();

        assert!(
            matches!(err, WorkJournalError::BackupWrite(_)),
            "got: {err}"
        );
        assert_eq!(
            std::fs::read_to_string(readable_backup_path(&folder)).unwrap(),
            "previous readable copy"
        );
        assert!(!backup_path(&folder).exists());
    }

    #[test]
    fn test_readable_copy_that_fails_is_reported_and_the_json_backup_still_counts() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("backup");
        std::fs::create_dir(&folder).unwrap();
        journal_with_backup_folder(&path, &folder);

        let _block = block_durable_writes_to(&readable_backup_path(&folder));
        let err = backup_now(&path, at("2026-10-15T12:00:00Z")).unwrap_err();

        assert!(
            matches!(err, WorkJournalError::ReadableCopyNotWritten(_)),
            "got: {err}"
        );
        assert!(err
            .to_string()
            .starts_with("Backup written, but its readable copy work-journal.md could not be"));
        let backup = parse_journal(&std::fs::read_to_string(backup_path(&folder)).unwrap());
        assert!(backup.is_ok(), "the JSON backup landed");
        assert_eq!(
            load(&path).unwrap().settings.last_backup_at.as_deref(),
            Some("2026-10-15T12:00:00Z"),
            "recorded, so the automatic backup is not stuck on its first-backup guard"
        );
        assert!(!readable_backup_path(&folder).exists());
        assert!(leftover_temps(&folder).is_empty());
    }

    #[test]
    fn test_close_backup_writes_even_when_not_due_and_nothing_without_a_folder() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("backup");
        std::fs::create_dir(&folder).unwrap();
        journal_with_backup_folder(&path, &folder);
        backup_now(&path, at("2026-10-15T08:00:00Z")).unwrap();

        let saved = backup_on_close(&path, at("2026-10-15T08:30:00Z"))
            .unwrap()
            .expect("half an hour later: not due, but written on close");
        assert_eq!(
            saved.settings.last_backup_at.as_deref(),
            Some("2026-10-15T08:30:00Z")
        );
        let backup = parse_journal(&std::fs::read_to_string(backup_path(&folder)).unwrap());
        assert_eq!(backup.unwrap(), saved);

        let elsewhere = journal_path(&dir.path().join("no-folder"));
        modify(&elsewhere, |_| Ok(())).unwrap();
        let before = std::fs::read(&elsewhere).unwrap();
        assert!(backup_on_close(&elsewhere, at("2026-10-15T09:00:00Z"))
            .unwrap()
            .is_none());
        assert_eq!(
            std::fs::read(&elsewhere).unwrap(),
            before,
            "nothing written"
        );
    }

    #[test]
    fn test_close_backup_never_replaces_another_computers_backup_or_its_readable_copy() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        std::fs::create_dir(&folder).unwrap();
        journal_with_backup_folder(&path, &folder);
        backup_now(&path, at("2026-10-14T08:00:00Z")).unwrap();
        // The other computer's backup and readable copy land in the folder.
        let theirs = set_backup_journal_id(&folder, Some("other-computer"));
        std::fs::write(readable_backup_path(&folder), "their readable copy").unwrap();
        let journal_before = std::fs::read(&path).unwrap();

        let err = backup_on_close(&path, at("2026-10-14T18:00:00Z")).unwrap_err();

        assert!(matches!(
            err,
            WorkJournalError::AutoBackupWouldReplaceOtherComputersBackup
        ));
        assert_eq!(std::fs::read(backup_path(&folder)).unwrap(), theirs);
        assert_eq!(
            std::fs::read_to_string(readable_backup_path(&folder)).unwrap(),
            "their readable copy"
        );
        assert_eq!(std::fs::read(&path).unwrap(), journal_before);

        // A backup this install never wrote is left alone too.
        let fresh = dir.path().join("fresh");
        std::fs::create_dir(&fresh).unwrap();
        std::fs::write(backup_path(&fresh), FOREIGN_BACKUP).unwrap();
        let other = journal_path(&dir.path().join("app2"));
        journal_with_backup_folder(&other, &fresh);
        let err = backup_on_close(&other, at("2026-10-14T18:00:00Z")).unwrap_err();
        assert!(matches!(
            err,
            WorkJournalError::AutoBackupWouldReplaceUnknownBackup
        ));
        assert!(!readable_backup_path(&fresh).exists());
    }

    #[test]
    fn test_restore_never_reads_the_readable_copy() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("backup");
        std::fs::create_dir(&folder).unwrap();
        journal_with_card_page(&path, &folder);
        // Only a readable copy in the folder: there is nothing to restore.
        std::fs::write(readable_backup_path(&folder), "# Work Journal\n").unwrap();
        let source = default_restore_source(&path).unwrap();
        assert_eq!(source, backup_path(&folder));
        let err = restore_from(&path, &source).unwrap_err();
        assert!(
            matches!(err, WorkJournalError::RestoreFileMissing(_)),
            "got: {err}"
        );

        // With both files, restore takes the JSON whatever the copy says.
        backup_now(&path, at("2026-10-16T18:00:00Z")).unwrap();
        std::fs::write(readable_backup_path(&folder), "not a journal \x00").unwrap();
        let restored = restore_from(&path, &source).unwrap();
        assert_eq!(restored.pages["2026-10-16"].body, page_with_card());
    }

    /// A backup written by another machine: its own folder, backup time, an
    /// unknown settings key and a page the local journal does not have.
    fn other_machine_backup(folder: &Path) -> String {
        let text = json!({
            "layout_version": 1,
            "pages": {
                "2026-09-01": {
                    "date": "2026-09-01",
                    "title": "Tue 1 Sep 2026",
                    "body": tiptap_body(),
                    "origin": "manual"
                }
            },
            "deleted_dates": ["2026-08-31"],
            "last_auto_created_date": "2026-09-01",
            "settings": {
                "backup_folder": "Z:\\OtherMachine",
                "last_backup_at": "2026-09-01T08:00:00Z",
                "granola_opt_in": true
            }
        })
        .to_string();
        std::fs::create_dir_all(folder).unwrap();
        std::fs::write(backup_path(folder), &text).unwrap();
        text
    }

    /// `pages` with the revs a restore gave them in `saved` (see
    /// `bump_revs_past`, tested on its own), so the rest compares exactly.
    fn with_revs_of(
        mut pages: BTreeMap<String, WorkJournalPage>,
        saved: &WorkJournal,
    ) -> BTreeMap<String, WorkJournalPage> {
        for (date, page) in pages.iter_mut() {
            page.rev = saved.pages[date].rev;
        }
        pages
    }

    /// A local journal with one page, a backup folder and a backup time.
    fn local_journal(path: &Path, folder: &Path) -> Vec<u8> {
        journal_with_backup_folder(path, folder);
        modify(path, |j| {
            j.settings.last_backup_at = Some("2026-10-15T09:00:00Z".into());
            Ok(())
        })
        .unwrap();
        std::fs::read(path).unwrap()
    }

    /// Asserts a refused restore changed nothing: same journal bytes and no
    /// safety copy.
    fn assert_restore_changed_nothing(path: &Path, before: &[u8]) {
        assert_eq!(std::fs::read(path).unwrap(), before);
        assert!(!safety_copy_path(path).exists(), "no safety copy written");
        assert!(leftover_temps(path.parent().unwrap()).is_empty());
    }

    #[test]
    fn test_restore_replaces_the_journal_and_keeps_a_safety_copy() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        let backup = other_machine_backup(&folder);
        // The backup also carries the other machine's last candidate run.
        let mut with_run: Value = serde_json::from_str(&backup).unwrap();
        with_run["settings"]["last_run_at"] = json!("2026-09-01T09:00:00Z");
        let backup = with_run.to_string();
        std::fs::write(backup_path(&folder), &backup).unwrap();
        local_journal(&path, &folder);
        // This machine's own candidate run state.
        modify(&path, |j| {
            j.settings.last_run_at = Some("2026-10-15T10:00:00Z".into());
            j.settings.last_attempt_at = Some("2026-10-15T09:59:00Z".into());
            j.settings.retry_dates.insert(
                "2026-10-14".into(),
                CandidateRetry {
                    since: "2026-10-13T22:00:00Z".into(),
                    failures: 1,
                },
            );
            Ok(())
        })
        .unwrap();
        let old_bytes = std::fs::read(&path).unwrap();
        let old = parse_journal(std::str::from_utf8(&old_bytes).unwrap()).unwrap();

        let saved = restore_from(&path, &backup_path(&folder)).unwrap();

        let mut expected = parse_journal(&backup).unwrap();
        expected.settings = old.settings.clone();
        expected.settings.last_backup_at = None;
        // A restored page always gets a new rev (see `bump_revs_past`).
        expected.pages = with_revs_of(expected.pages, &saved);
        expected.next_rev = saved.next_rev;
        assert_eq!(saved, expected);
        assert_eq!(
            saved.settings.last_run_at.as_deref(),
            Some("2026-10-15T10:00:00Z"),
            "the local last run is kept and the backup's is not taken"
        );
        assert_eq!(saved.settings.last_attempt_at, old.settings.last_attempt_at);
        assert_eq!(saved.settings.retry_dates, old.settings.retry_dates);
        assert!(saved.settings.last_backup_at.is_none());
        assert_eq!(
            load(&path).unwrap(),
            expected,
            "the journal equals the backup, with the local settings"
        );
        assert_eq!(
            saved.settings.granola_opt_in, None,
            "a Granola choice not made on this machine stays unasked"
        );
        assert!(
            !saved.pages.contains_key("2026-10-15"),
            "replace, never merge"
        );
        assert_eq!(
            std::fs::read(safety_copy_path(&path)).unwrap(),
            old_bytes,
            "the safety copy equals the old journal"
        );
        assert!(can_undo_restore(&path));
        assert_eq!(
            std::fs::read_to_string(backup_path(&folder)).unwrap(),
            backup
        );
        assert!(leftover_temps(path.parent().unwrap()).is_empty());
    }

    #[test]
    fn test_restore_and_undo_move_each_page_rev_past_the_replaced_one() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        let mut backup: Value = serde_json::from_str(&other_machine_backup(&folder)).unwrap();
        backup["pages"]["2026-10-15"] = json!({"date": "2026-10-15", "title": "Backup",
            "body": {"type": "doc"}, "origin": "auto", "rev": 2});
        std::fs::write(backup_path(&folder), backup.to_string()).unwrap();
        local_journal(&path, &folder);
        for n in 0..5 {
            modify(&path, |j| {
                update_page(j, "2026-10-15", Some(format!("Local {n}")), None, None)
            })
            .unwrap();
        }
        assert_eq!(load(&path).unwrap().pages["2026-10-15"].rev, 6);

        let restored = restore_from(&path, &backup_path(&folder)).unwrap();
        // No save made on a local page (revs 1 to 6) can match a restored one.
        assert_eq!(restored.pages["2026-09-01"].rev, 7);
        assert_eq!(restored.pages["2026-10-15"].rev, 8);

        let undone = undo_restore(&path).unwrap();
        assert_eq!(undone.pages["2026-10-15"].title, "Local 4");
        assert_eq!(undone.pages["2026-10-15"].rev, 9);
        assert_eq!(load(&path).unwrap(), undone);
    }

    #[test]
    fn test_restore_and_undo_keep_the_local_known_projects() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        let mut backup: Value = serde_json::from_str(&other_machine_backup(&folder)).unwrap();
        backup["settings"]["known_projects"] = json!([r"Z:\OtherMachine\repo"]);
        std::fs::write(backup_path(&folder), backup.to_string()).unwrap();
        local_journal(&path, &folder);
        let local = vec![r"C:\git\closed-tab".to_string()];
        let known = local.clone();
        modify(&path, |j| {
            j.settings.known_projects = known;
            Ok(())
        })
        .unwrap();

        let restored = restore_from(&path, &backup_path(&folder)).unwrap();
        assert_eq!(
            restored.settings.known_projects, local,
            "the local list is kept and the file's list is ignored"
        );
        assert_eq!(load(&path).unwrap().settings.known_projects, local);

        let undone = undo_restore(&path).unwrap();
        assert_eq!(undone.settings.known_projects, local);
        assert_eq!(load(&path).unwrap().settings.known_projects, local);
    }

    #[test]
    fn test_undo_restore_puts_the_old_journal_back_once() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        other_machine_backup(&folder);
        local_journal(&path, &folder);
        modify(&path, |j| {
            j.settings.last_run_at = Some("2026-10-15T10:00:00Z".into());
            j.settings.last_attempt_at = Some("2026-10-15T09:59:00Z".into());
            j.settings.retry_dates.insert(
                "2026-10-14".into(),
                CandidateRetry {
                    since: "2026-10-13T22:00:00Z".into(),
                    failures: 1,
                },
            );
            Ok(())
        })
        .unwrap();
        let old_bytes = std::fs::read(&path).unwrap();
        let old = parse_journal(std::str::from_utf8(&old_bytes).unwrap()).unwrap();
        restore_from(&path, &backup_path(&folder)).unwrap();

        let saved = undo_restore(&path).unwrap();

        let mut expected = old;
        expected.settings.last_backup_at = None;
        expected.pages = with_revs_of(expected.pages, &saved);
        expected.next_rev = saved.next_rev;
        assert_eq!(saved, expected);
        // This machine's candidate run state survives the restore and the undo.
        assert_eq!(
            saved.settings.last_run_at.as_deref(),
            Some("2026-10-15T10:00:00Z")
        );
        assert_eq!(
            saved.settings.last_attempt_at.as_deref(),
            Some("2026-10-15T09:59:00Z")
        );
        assert!(saved.settings.retry_dates.contains_key("2026-10-14"));
        assert!(saved.settings.last_backup_at.is_none());
        assert_eq!(load(&path).unwrap(), expected);
        assert!(saved.pages.contains_key("2026-10-15"));
        assert!(!safety_copy_path(&path).exists(), "undo works once");
        assert!(!can_undo_restore(&path));

        let err = undo_restore(&path).unwrap_err();
        assert!(matches!(err, WorkJournalError::NothingToUndo), "got: {err}");
        assert_eq!(load(&path).unwrap(), expected);
    }

    #[test]
    fn test_undo_keeps_the_journal_it_replaces_as_the_before_undo_copy() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        other_machine_backup(&folder);
        local_journal(&path, &folder);
        restore_from(&path, &backup_path(&folder)).unwrap();
        // Work done after the restore.
        modify(&path, |j| {
            j.settings.last_run_at = Some("2026-10-20T10:00:00Z".into());
            Ok(())
        })
        .unwrap();
        let first_bytes = std::fs::read(&path).unwrap();

        undo_restore(&path).unwrap();

        assert_eq!(BEFORE_UNDO_FILE_NAME, "work-journal.before-undo.json");
        assert_eq!(std::fs::read(before_undo_path(&path)).unwrap(), first_bytes);
        assert!(leftover_temps(path.parent().unwrap()).is_empty());
        assert!(!can_undo_restore(&path));
        assert!(!consumed_safety_copy_path(&path).exists());
        let err = undo_restore(&path).unwrap_err();
        assert!(matches!(err, WorkJournalError::NothingToUndo), "got: {err}");
        assert_eq!(std::fs::read(before_undo_path(&path)).unwrap(), first_bytes);

        // The next restore and undo overwrite the one before-undo copy.
        restore_from(&path, &backup_path(&folder)).unwrap();
        let second_bytes = std::fs::read(&path).unwrap();
        assert_ne!(second_bytes, first_bytes);
        undo_restore(&path).unwrap();
        assert_eq!(
            std::fs::read(before_undo_path(&path)).unwrap(),
            second_bytes
        );
    }

    #[test]
    fn test_undo_changes_nothing_when_the_safety_copy_cannot_be_set_aside() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        other_machine_backup(&folder);
        local_journal(&path, &folder);
        restore_from(&path, &backup_path(&folder)).unwrap();
        let restored_bytes = std::fs::read(&path).unwrap();
        // A non-empty folder where the safety copy would move blocks the move,
        // as a program holding the file would.
        let consumed = consumed_safety_copy_path(&path);
        std::fs::create_dir(&consumed).unwrap();
        std::fs::write(consumed.join("held"), b"x").unwrap();

        let err = undo_restore(&path).unwrap_err();

        assert!(
            matches!(err, WorkJournalError::SafetyCopyNotSetAside(_)),
            "got: {err}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), restored_bytes);
        assert!(
            can_undo_restore(&path),
            "the undo did not happen, so it stays offered"
        );
    }

    #[test]
    fn test_undo_changes_nothing_when_the_before_undo_copy_cannot_be_saved() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        other_machine_backup(&folder);
        local_journal(&path, &folder);
        restore_from(&path, &backup_path(&folder)).unwrap();
        let restored_bytes = std::fs::read(&path).unwrap();
        let _block = block_durable_writes_to(&before_undo_path(&path));

        let err = undo_restore(&path).unwrap_err();

        assert!(
            matches!(err, WorkJournalError::BeforeUndoCopyNotSaved(_)),
            "got: {err}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), restored_bytes);
        assert!(can_undo_restore(&path));
        assert!(!consumed_safety_copy_path(&path).exists());
    }

    #[test]
    fn test_undo_is_still_offered_when_the_journal_save_fails() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        other_machine_backup(&folder);
        local_journal(&path, &folder);
        restore_from(&path, &backup_path(&folder)).unwrap();
        let restored_bytes = std::fs::read(&path).unwrap();
        // Failing the journal's temp-file step makes the save fail.
        let block = block_durable_writes_to(&path);

        let err = undo_restore(&path).unwrap_err();

        assert!(matches!(err, WorkJournalError::Write(_)), "got: {err}");
        assert_eq!(std::fs::read(&path).unwrap(), restored_bytes);
        assert!(can_undo_restore(&path), "the safety copy was moved back");
        assert!(!consumed_safety_copy_path(&path).exists());

        drop(block);
        undo_restore(&path).unwrap();
        assert!(!can_undo_restore(&path));
    }

    #[test]
    fn test_undo_keeps_the_current_backup_folder() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        other_machine_backup(&folder);
        local_journal(&path, &folder);
        restore_from(&path, &backup_path(&folder)).unwrap();
        let patch = json!({ "backup_folder": "E:\\New" });
        modify(&path, |j| {
            merge_settings(j, patch.as_object().unwrap().clone())
        })
        .unwrap();

        let saved = undo_restore(&path).unwrap();

        assert_eq!(saved.settings.backup_folder.as_deref(), Some("E:\\New"));
        assert!(saved.settings.last_backup_at.is_none());
    }

    /// Writes a backup whose every setting differs from the local ones.
    fn backup_with_foreign_settings(folder: &Path) {
        let mut backup: Value = serde_json::from_str(&other_machine_backup(folder)).unwrap();
        backup["settings"] = json!({
            "backup_folder": "Z:\\OtherMachine",
            "granola_opt_in": true,
            "report_folder": "Z:\\Reports",
            "model": "claude-opus",
            "run_every_hours": 6,
            "future_setting": "from the file"
        });
        std::fs::write(backup_path(folder), backup.to_string()).unwrap();
    }

    /// Sets this machine's own Granola choice, report folder, model and
    /// schedule.
    fn set_local_settings(path: &Path, granola: bool, report: &str, model: &str, hours: u32) {
        modify(path, |j| {
            j.settings.granola_opt_in = Some(granola);
            j.settings.report_folder = Some(report.into());
            j.settings.model = Some(model.into());
            j.settings.run_every_hours = Some(hours);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn test_restore_keeps_the_local_granola_no_when_the_backup_says_yes() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        backup_with_foreign_settings(&folder);
        local_journal(&path, &folder);
        set_local_settings(&path, false, "C:\\Reports", "sonnet", 2);

        let saved = restore_from(&path, &backup_path(&folder)).unwrap();

        assert_eq!(saved.settings.granola_opt_in, Some(false));
        assert_eq!(load(&path).unwrap().settings.granola_opt_in, Some(false));
    }

    #[test]
    fn test_restore_keeps_the_local_settings_and_takes_the_backup_pages() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        backup_with_foreign_settings(&folder);
        local_journal(&path, &folder);
        set_local_settings(&path, true, "C:\\Reports", "sonnet", 2);
        modify(&path, |j| {
            j.settings.extra.insert("local_only".into(), json!("kept"));
            Ok(())
        })
        .unwrap();
        let backup = load_existing(&backup_path(&folder)).unwrap();

        let saved = restore_from(&path, &backup_path(&folder)).unwrap();

        let s = &saved.settings;
        assert_eq!(
            s.backup_folder.as_deref(),
            Some(folder.to_string_lossy().as_ref())
        );
        assert_eq!(s.report_folder.as_deref(), Some("C:\\Reports"));
        assert_eq!(s.model.as_deref(), Some("sonnet"));
        assert_eq!(s.run_every_hours, Some(2));
        assert!(
            !s.extra.contains_key("future_setting"),
            "no setting comes from the file"
        );
        assert_eq!(
            s.extra.get("local_only"),
            Some(&json!("kept")),
            "a local setting this build does not know survives"
        );
        assert!(s.last_backup_at.is_none());
        assert_eq!(
            saved.pages,
            with_revs_of(backup.pages.clone(), &saved),
            "pages come from the backup"
        );
        assert_eq!(saved.deleted_dates, backup.deleted_dates);
        assert_eq!(saved.last_auto_created_date, backup.last_auto_created_date);
        assert!(
            !saved.pages.contains_key("2026-10-15"),
            "replace, never merge"
        );
    }

    #[test]
    fn test_undo_keeps_the_current_settings() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        backup_with_foreign_settings(&folder);
        local_journal(&path, &folder);
        set_local_settings(&path, true, "C:\\Reports", "sonnet", 2);
        restore_from(&path, &backup_path(&folder)).unwrap();
        // Settings changed after the restore win over the safety copy's.
        set_local_settings(&path, false, "D:\\Later", "haiku", 4);

        let saved = undo_restore(&path).unwrap();

        let s = &saved.settings;
        assert_eq!(s.granola_opt_in, Some(false));
        assert_eq!(s.report_folder.as_deref(), Some("D:\\Later"));
        assert_eq!(s.model.as_deref(), Some("haiku"));
        assert_eq!(s.run_every_hours, Some(4));
        assert!(s.last_backup_at.is_none());
        assert!(
            saved.pages.contains_key("2026-10-15"),
            "the old pages are back"
        );
    }

    #[test]
    fn test_restore_refuses_a_newer_layout_and_changes_nothing() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let before = local_journal(&path, &dir.path().join("OneDrive"));
        let source = dir.path().join("newer.json");
        std::fs::write(&source, r#"{"layout_version": 2, "pages": {}}"#).unwrap();

        let err = restore_from(&path, &source).unwrap_err();

        assert!(
            matches!(err, WorkJournalError::RestoreSourceUnusable { .. }),
            "got: {err}"
        );
        assert!(
            err.to_string().starts_with(&format!(
                "The backup {} cannot be used: The work journal was saved by a newer Maestro",
                source.display()
            )),
            "got: {err}"
        );
        assert!(
            err.to_string().ends_with("Update Maestro first."),
            "got: {err}"
        );
        assert_restore_changed_nothing(&path, &before);
    }

    #[test]
    fn test_restore_refuses_a_corrupt_file_and_changes_nothing() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let before = local_journal(&path, &dir.path().join("OneDrive"));
        let source = dir.path().join("corrupt.json");
        std::fs::write(&source, r#"{"layout_version": 1, "pages": {"#).unwrap();

        let err = restore_from(&path, &source).unwrap_err();

        assert!(
            matches!(err, WorkJournalError::RestoreSourceUnusable { .. }),
            "got: {err}"
        );
        assert!(err.to_string().contains("not valid JSON"), "got: {err}");
        assert!(
            err.to_string()
                .starts_with(&format!("The backup {} cannot be used", source.display())),
            "got: {err}"
        );
        assert_restore_changed_nothing(&path, &before);
    }

    #[test]
    fn test_restore_refuses_a_missing_file_and_changes_nothing() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let before = local_journal(&path, &dir.path().join("OneDrive"));
        let source = dir.path().join("gone").join("work-journal.json");

        let err = restore_from(&path, &source).unwrap_err();

        assert!(
            matches!(err, WorkJournalError::RestoreFileMissing(_)),
            "got: {err}"
        );
        assert_eq!(
            err.to_string(),
            format!("There is no backup file at {}.", source.display())
        );
        assert_restore_changed_nothing(&path, &before);
    }

    #[test]
    fn test_restore_upgrades_an_older_layout() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let source = dir.path().join("old.json");
        let text = r#"{"layout_version": 0, "pages": {"2026-10-13": {"date": "2026-10-13",
            "title": "Tue 13 Oct 2026", "body": {"type": "doc"}, "origin": "auto"}}}"#;
        std::fs::write(&source, text).unwrap();

        let saved = restore_from(&path, &source).unwrap();

        assert_eq!(saved.layout_version, LAYOUT_VERSION);
        assert!(saved.pages.contains_key("2026-10-13"));
        let on_disk: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(on_disk["layout_version"], json!(LAYOUT_VERSION));
        assert_eq!(
            std::fs::read_to_string(&source).unwrap(),
            text,
            "the backup file itself is never changed"
        );
    }

    #[test]
    fn test_restore_without_a_local_journal_keeps_an_empty_safety_copy() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("new-laptop"));
        let folder = dir.path().join("OneDrive");
        let backup = other_machine_backup(&folder);

        let saved = restore_from(&path, &backup_path(&folder)).unwrap();

        let safety = std::fs::read_to_string(safety_copy_path(&path)).unwrap();
        assert_eq!(parse_journal(&safety).unwrap(), WorkJournal::default());
        assert_eq!(
            saved.pages,
            with_revs_of(parse_journal(&backup).unwrap().pages, &saved)
        );
        assert!(
            saved.settings.backup_folder.is_none(),
            "no local folder yet"
        );
        assert!(saved.settings.last_backup_at.is_none());
        assert_eq!(
            saved.settings,
            WorkJournalSettings::default(),
            "a new laptop takes no settings from the backup; Granola stays unasked"
        );

        let undone = undo_restore(&path).unwrap();
        // Empty again, but the rev counter never goes back.
        assert!(undone.next_rev >= saved.next_rev);
        let empty = WorkJournal {
            next_rev: undone.next_rev,
            ..WorkJournal::default()
        };
        assert_eq!(undone, empty);
    }

    #[test]
    fn test_undo_without_a_safety_copy_says_nothing_to_undo() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let before = local_journal(&path, &dir.path().join("OneDrive"));

        let err = undo_restore(&path).unwrap_err();

        assert!(matches!(err, WorkJournalError::NothingToUndo), "got: {err}");
        assert_eq!(
            err.to_string(),
            "There is nothing to undo: no safety copy from an earlier restore exists."
        );
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }

    #[test]
    fn test_restore_stops_when_the_safety_copy_cannot_be_saved() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        other_machine_backup(&folder);
        let before = local_journal(&path, &folder);
        // Fail the safety copy's temp-file step, so its write fails.
        let _block = block_durable_writes_to(&safety_copy_path(&path));

        let err = restore_from(&path, &backup_path(&folder)).unwrap_err();

        assert!(
            matches!(err, WorkJournalError::SafetyCopyNotSaved(_)),
            "got: {err}"
        );
        assert!(
            err.to_string().contains("nothing was changed"),
            "got: {err}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert!(!safety_copy_path(&path).exists());
    }

    #[test]
    fn test_restore_refuses_while_the_local_journal_is_newer() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        other_machine_backup(&folder);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let newer = r#"{"layout_version": 9, "pages": {}}"#;
        std::fs::write(&path, newer).unwrap();

        let err = restore_from(&path, &backup_path(&folder)).unwrap_err();

        assert!(
            matches!(err, WorkJournalError::NewerLayout { found: 9, .. }),
            "got: {err}"
        );
        assert_restore_changed_nothing(&path, newer.as_bytes());
    }

    #[test]
    fn test_restore_over_a_corrupt_local_journal_keeps_its_bytes() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        let backup = other_machine_backup(&folder);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let broken: &[u8] = b"{ broken \xff";
        std::fs::write(&path, broken).unwrap();

        let saved = restore_from(&path, &backup_path(&folder)).unwrap();

        assert_eq!(
            saved.pages,
            with_revs_of(parse_journal(&backup).unwrap().pages, &saved)
        );
        assert!(saved.settings.backup_folder.is_none());
        assert_eq!(std::fs::read(safety_copy_path(&path)).unwrap(), broken);

        // The corrupt bytes offer no undo, and undo names the safety copy
        // and never deletes it.
        assert!(!can_undo_restore(&path));
        let err = undo_restore(&path).unwrap_err();
        assert!(
            matches!(err, WorkJournalError::SafetyCopyUnreadable(_)),
            "got: {err}"
        );
        assert!(
            err.to_string()
                .starts_with("The safety copy cannot be read: "),
            "got: {err}"
        );
        assert_eq!(std::fs::read(safety_copy_path(&path)).unwrap(), broken);
        assert_eq!(load(&path).unwrap(), saved, "the journal is unchanged");
    }

    #[test]
    fn test_restore_that_fails_at_the_save_keeps_the_journal() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        other_machine_backup(&folder);
        let before = local_journal(&path, &folder);
        // Fail the journal's own save: the safety copy lands, the final
        // save fails.
        let _block = block_durable_writes_to(&path);

        let err = restore_from(&path, &backup_path(&folder)).unwrap_err();

        assert!(matches!(err, WorkJournalError::Write(_)), "got: {err}");
        assert_eq!(std::fs::read(&path).unwrap(), before, "journal unchanged");
        assert_eq!(
            std::fs::read(safety_copy_path(&path)).unwrap(),
            before,
            "the safety copy now equals the current journal"
        );
    }

    #[test]
    fn test_automatic_backup_is_skipped_after_a_restore() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let folder = dir.path().join("OneDrive");
        let backup = other_machine_backup(&folder);
        local_journal(&path, &folder);
        let restored = restore_from(&path, &backup_path(&folder)).unwrap();
        assert_eq!(
            auto_backup_after_restore(&restored),
            AutoBackupAfterRestore::Paused
        );

        let err = backup_if_due(&path, at("2026-10-15T12:00:00Z")).unwrap_err();

        assert!(
            matches!(err, WorkJournalError::AutoBackupWouldReplaceUnknownBackup),
            "got: {err}"
        );
        assert_eq!(
            std::fs::read_to_string(backup_path(&folder)).unwrap(),
            backup
        );
    }

    #[test]
    fn test_auto_backup_after_restore_tells_the_three_cases_apart() {
        let dir = tempdir().unwrap();
        let mut journal = WorkJournal::default();
        assert_eq!(
            auto_backup_after_restore(&journal),
            AutoBackupAfterRestore::NoFolder
        );

        let folder = dir.path().join("Empty");
        std::fs::create_dir(&folder).unwrap();
        journal.settings.backup_folder = Some(folder.to_string_lossy().into_owned());
        assert_eq!(
            auto_backup_after_restore(&journal),
            AutoBackupAfterRestore::Runs
        );

        std::fs::write(backup_path(&folder), "{}").unwrap();
        assert_eq!(
            auto_backup_after_restore(&journal),
            AutoBackupAfterRestore::Paused
        );
    }

    #[test]
    fn test_restore_from_a_file_that_is_not_text_names_the_file() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));
        let source = dir.path().join("photo.json");
        std::fs::write(&source, b"\xff\xfe\x00binary").unwrap();

        let err = restore_from(&path, &source).unwrap_err();

        let message = err.to_string();
        assert!(
            message.starts_with(&format!("The backup {} cannot be used: ", source.display())),
            "got: {message}"
        );
        assert!(
            !message.contains("Failed to read the work journal"),
            "got: {message}"
        );
        assert!(!path.exists());
    }

    #[test]
    fn test_default_restore_source_is_the_backup_in_the_folder() {
        let dir = tempdir().unwrap();
        let path = journal_path(&dir.path().join("app"));

        let err = default_restore_source(&path).unwrap_err();
        assert!(
            matches!(err, WorkJournalError::RestoreNoBackupFolder),
            "got: {err}"
        );

        let folder = dir.path().join("OneDrive");
        journal_with_backup_folder(&path, &folder);
        assert_eq!(default_restore_source(&path).unwrap(), backup_path(&folder));
    }
}
