use crate::app::App;
use crate::cli::Args;
use crate::engine::{
    LoadError, ViewNotes, assemble_view, disk_usage_of, load_repos, resolve_cutoff, size_held_rows,
};
use crate::event::{AppEvent, LoadKind, LoadResult};
use crate::model::RepoStatus;
use crate::poll::limited_status;
use crate::sweep::{start_fetch_batch, start_rebuild_batch};
use crate::{app, config, github, model, time, ui, window_state};
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Assign each repo to the config-defined groups whose member list names it.
/// Clears first so it's safe to re-run after a reload replaces the list.
fn apply_groups(repos: &mut [RepoStatus], config: &config::Config) {
    for repo in repos.iter_mut() {
        repo.groups.clear();
        for (group_name, members) in &config.groups {
            if members.iter().any(|m| m.eq_ignore_ascii_case(&repo.name)) {
                repo.groups.push(group_name.clone());
            }
        }
    }
}

/// Run the full `load_repos` (GitHub fetch + discovery + git status) on a
/// background task and deliver the result as `AppEvent::Loaded`, so the UI
/// keeps painting and accepting keys throughout. `bypass_cache` is what makes
/// `R` see a just-pushed repo. Not for window applies: those are a pure
/// re-filter and go through `spawn_window_apply`.
///
/// `R` fetches its stale remotes before it builds its rows. The initial load
/// only names them, so no remote can hold the first screen; `land_load`
/// fetches them once the rows are up (FZ-130).
#[allow(clippy::too_many_arguments)] // one call spine; a params struct would only rename the problem
pub(crate) fn spawn_load(
    tx: &tokio::sync::mpsc::UnboundedSender<AppEvent>,
    args: &Args,
    config: &config::Config,
    repo_dir: &Path,
    window: Option<time::TimeWindow>,
    kind: LoadKind,
    bypass_cache: bool,
    fetch_claims: &app::FetchClaims,
    size_held: HashSet<String>,
) {
    debug_assert!(
        !matches!(kind, LoadKind::WindowApply(_) | LoadKind::FromMemory),
        "window applies and rebuilds from memory fetch nothing"
    );
    let tx = tx.clone();
    let args = args.clone();
    let config = config.clone();
    let repo_dir = repo_dir.to_path_buf();
    let fetch_claims = fetch_claims.clone();
    let git_fetch = !matches!(kind, LoadKind::Initial);
    let started = chrono::Local::now();
    tokio::spawn(async move {
        let mode = args.mode();
        let result = load_repos(
            &args,
            &config,
            &repo_dir,
            &mode,
            window,
            bypass_cache,
            git_fetch,
            &fetch_claims,
            &size_held,
        )
        .await
        .map(|(repos, notes, dataset, calendar, source, meta)| {
            Box::new(LoadResult {
                kind,
                started,
                repos,
                header: notes.header,
                dataset: Some(dataset),
                github_calendar: calendar,
                source,
                ambiguity: notes.ambiguity,
                stale: notes.stale,
                meta,
            })
        });
        let _ = tx.send(AppEvent::Loaded(result));
    });
}

/// Re-filter the already-fetched dataset against a newly chosen time window,
/// on a background task. No git fetch and no GitHub call, so this is cheap;
/// it still reports statting progress so the footer gauge animates.
pub(crate) fn spawn_window_apply(
    tx: &tokio::sync::mpsc::UnboundedSender<AppEvent>,
    app: &App,
    args: &Args,
    config: &config::Config,
    repo_dir: &Path,
    w: time::TimeWindow,
) {
    let tx = tx.clone();
    let dataset = app.dataset.clone();
    // The note is drawn from the coverage of the dataset being re-filtered.
    let coverage = app.github_meta.coverage.clone();
    let args = args.clone();
    let config = config.clone();
    let repo_dir = repo_dir.to_path_buf();
    let fetch_claims = app.fetch.claims().clone();
    let started = chrono::Local::now();
    tokio::spawn(async move {
        let cutoff = w.cutoff(config.work_start, config.work_end);
        let header = w.label(config.work_start, config.work_end);
        let result = assemble_view(
            &dataset,
            coverage.as_ref(),
            Some(cutoff),
            header,
            &args,
            &config,
            &repo_dir,
            false,
            Some(&tx),
            &fetch_claims,
            &HashSet::new(),
        )
        .await
        .map(|(repos, notes)| Box::new(window_apply_since(started, w, repos, notes)))
        .map_err(LoadError::from);
        let _ = tx.send(AppEvent::Loaded(result));
    });
}

/// Rediscover and re-sweep over the dataset already in memory instead of
/// asking GitHub. On a background task like any load. `R` under a known rate
/// limit (A6) passes `git_fetch` true, for the git fetches `R` has; the
/// account rebuild (design 4.7) passes false.
pub(crate) fn spawn_memory_rebuild(
    tx: &tokio::sync::mpsc::UnboundedSender<AppEvent>,
    app: &App,
    args: &Args,
    config: &config::Config,
    repo_dir: &Path,
    git_fetch: bool,
) {
    let tx = tx.clone();
    let dataset = app.dataset.clone();
    let coverage = app.github_meta.coverage.clone();
    let window = app.window;
    let args = args.clone();
    let config = config.clone();
    let repo_dir = repo_dir.to_path_buf();
    let fetch_claims = app.fetch.claims().clone();
    let size_held = size_held_rows(&app.repos);
    let started = chrono::Local::now();
    tokio::spawn(async move {
        let mode = args.mode();
        let result = match resolve_cutoff(window, &mode, &config) {
            Ok((cutoff, header)) => assemble_view(
                &dataset,
                coverage.as_ref(),
                cutoff,
                header,
                &args,
                &config,
                &repo_dir,
                git_fetch,
                None,
                &fetch_claims,
                &size_held,
            )
            .await
            .map(|(repos, notes)| Box::new(memory_rebuild_since(started, repos, notes)))
            .map_err(LoadError::from),
            Err(e) => Err(LoadError::from(e)),
        };
        let _ = tx.send(AppEvent::Loaded(result));
    });
}

/// What a rebuild from memory delivers: rows and notes, nothing fetched from
/// GitHub, so the dataset, calendar and coverage in the app stay as they are.
fn memory_rebuild_since(
    started: chrono::DateTime<chrono::Local>,
    repos: Vec<RepoStatus>,
    notes: ViewNotes,
) -> LoadResult {
    LoadResult {
        kind: LoadKind::FromMemory,
        started,
        repos,
        header: notes.header,
        dataset: None,
        github_calendar: None,
        // No attempt: data time, last attempt and outcome stay what the last
        // real attempt left (amendment 5).
        source: app::DatasetSource::Local,
        ambiguity: notes.ambiguity,
        stale: notes.stale,
        meta: None,
    }
}

/// `memory_rebuild_since` for a rebuild nothing overlapped.
#[cfg(test)]
pub(crate) fn memory_rebuild_result(repos: Vec<RepoStatus>, notes: ViewNotes) -> LoadResult {
    memory_rebuild_since(chrono::Local::now(), repos, notes)
}

/// `window_apply_since` for an apply nothing overlapped.
#[cfg(test)]
fn window_apply_result(
    w: time::TimeWindow,
    repos: Vec<RepoStatus>,
    notes: ViewNotes,
) -> LoadResult {
    window_apply_since(chrono::Local::now(), w, repos, notes)
}

/// What a window apply delivers: rows and notes, and nothing fetched.
fn window_apply_since(
    started: chrono::DateTime<chrono::Local>,
    w: time::TimeWindow,
    repos: Vec<RepoStatus>,
    notes: ViewNotes,
) -> LoadResult {
    LoadResult {
        kind: LoadKind::WindowApply(w),
        started,
        repos,
        header: notes.header,
        dataset: None,
        github_calendar: None,
        // A window apply re-filters what is already in memory and
        // fetches nothing, so it must not touch the poll clock either
        // way. `dataset: None` already guards that.
        source: app::DatasetSource::Local,
        // Discovery runs again, so the ambiguity rides along like any
        // load's.
        ambiguity: notes.ambiguity,
        stale: notes.stale,
        // Nothing was fetched: the app keeps the dataset's coverage, which
        // the header note above was drawn from.
        meta: None,
    }
}

/// `AppEvent::Loaded`: land the load, then fetch what a launch left unfetched
/// (FZ-130), in one batch. After the landing, because the batch is planned
/// over the rows and size holds that landing made. The list is the landed
/// load's own. `R` ran its fetches already, a window apply asks for none, a
/// rebuild from memory ran its own or asks for none, and a load that failed
/// starts nothing.
///
/// Any load can also have probed a row before a fetch that landed while it
/// ran, and its rows replace the fetched ones. Those rows are rebuilt without
/// a fetch (`fetched_during`), not given their old counts back: the load may
/// as well have probed after the fetch. A path in both lists is only rebuilt:
/// its remote was just asked, and a rebuild beside a fetch of the same row
/// could land the older probes last again.
pub(crate) fn land_load(
    app: &mut App,
    config: &config::Config,
    result: Result<Box<LoadResult>, LoadError>,
    tx: &tokio::sync::mpsc::UnboundedSender<AppEvent>,
    author: &Option<String>,
) {
    let window_store = window_state::WindowState::new();
    land_load_saving_to(app, config, result, tx, author, &window_store);
}

/// `land_load` with the window store passed in, as for
/// `apply_load_result_saving_to`.
fn land_load_saving_to(
    app: &mut App,
    config: &config::Config,
    result: Result<Box<LoadResult>, LoadError>,
    tx: &tokio::sync::mpsc::UnboundedSender<AppEvent>,
    author: &Option<String>,
    window_store: &window_state::WindowState,
) {
    // Both read before the landing: it consumes the list, and it replaces the
    // rows whose facts say which fetches landed.
    let mut due = fetches_after_landing(&result);
    let outdated = match &result {
        Ok(lr) => fetched_during(&app.repos, lr.started),
        Err(_) => HashSet::new(),
    };
    due.retain(|path| !outdated.contains(path));
    apply_load_result_saving_to(app, config, result, window_store);
    start_fetch_batch(app, tx, due, author.clone());
    start_rebuild_batch(app, tx, outdated, author.clone());
}

/// The rows a load that began at `started` may have probed before their
/// fetch, by display path, judged on `rows`, the ones it is about to replace:
/// a fetch the load ran itself is on its own rows only, which were probed
/// after it.
///
/// `last_attempt`, not `last_success`: a failed fetch can have moved refs too
/// (git prunes first, and one ref it cannot lock fails the fetch while the
/// others move). Both times are read on the event loop, the landing's in
/// `land_repo_update` and the load's before its task is spawned, so a fetch
/// that landed first has the earlier or the same time. The same time counts as
/// during: a needless rebuild costs a few probes, a missed one a wrong row.
fn fetched_during(
    rows: &[RepoStatus],
    started: chrono::DateTime<chrono::Local>,
) -> HashSet<String> {
    rows.iter()
        .filter(|r| r.fetch.last_attempt.is_some_and(|at| at >= started))
        .filter_map(|r| r.path.clone())
        .collect()
}

/// The display paths to fetch once `result` has landed (`land_load`).
fn fetches_after_landing(result: &Result<Box<LoadResult>, LoadError>) -> Vec<String> {
    match result {
        Ok(lr) if matches!(lr.kind, LoadKind::Initial) => lr.stale.clone(),
        _ => Vec::new(),
    }
}

/// Swap a finished load into the app, preserving UI state (selection is
/// clamped, groups re-applied), and say what happened.
#[cfg(test)]
pub(crate) fn apply_load_result(
    app: &mut App,
    config: &config::Config,
    result: Result<Box<LoadResult>, LoadError>,
) {
    apply_load_result_saving_to(app, config, result, &window_state::WindowState::new());
}

/// Swap a finished load into the app, preserving UI state, and say what
/// happened. The store a window apply persists its window to is passed in, so
/// a test can land a window apply without writing the user's saved window.
pub(crate) fn apply_load_result_saving_to(
    app: &mut App,
    config: &config::Config,
    result: Result<Box<LoadResult>, LoadError>,
    window_store: &window_state::WindowState,
) {
    let now = chrono::Local::now();
    app.apply_progress = None;
    app.loading = false;
    match result {
        Ok(lr) => {
            app.load_error = None;
            // A fetch the load ran (launch, `R`) counts toward the timeout
            // hold like a sweep's: only such a row has an attempt.
            for repo in &lr.repos {
                if let (Some(path), Some(at)) = (repo.path.as_deref(), repo.fetch.last_attempt) {
                    app.fetch.record_outcome(path, &repo.fetch.outcome, at);
                }
            }
            app.repos = carry_fetch_facts(&app.repos, lr.repos);
            // Every row now comes from one dataset, so none is "not in" it
            // (design 4.7): a launch, `R`, a window apply, a rebuild from
            // memory and an account rebuild alike.
            app.not_in_last_poll.clear();
            // A load that fetched rebuilt the rows from that fetch's account,
            // which a pending account rebuild would only repeat; a later poll
            // on another account asks again.
            if lr.meta.is_some() {
                app.account_rebuild_due = false;
            }
            apply_groups(&mut app.repos, config);
            app.header = lr.header;
            if let Some(ds) = lr.dataset {
                let reading = lr.meta.as_ref().and_then(|m| m.budget.as_ref());
                app.github.load_attempted(&lr.source, reading, now);
                app.dataset = ds;
                // Only an attempt may start the re-poll clock. Startup serves
                // any cached payload however old (`CacheMode::AnyCached`), and
                // starting the clock from that left the first real poll a full
                // `github_poll_interval` away: every launch opened on whatever
                // the last session had left on disk and sat there for thirty
                // seconds, with nothing on screen to say the numbers were not
                // current. A cache read leaves it unset, so the poll is due on
                // the first tick instead.
                app.github.loaded(&lr.source, now);
            }
            // The rows are new and so may be the dataset: the pre-check
            // reads both (FZ-35b).
            assess_size_holds(&mut app.repos, &app.dataset, app.fetch.max_bytes());
            // Only a load that fetched carries one; a window apply keeps the
            // coverage its dataset came with.
            if let Some(meta) = lr.meta {
                app.github_meta = meta;
            }
            // The calendar rides the same fetch as the dataset. Dropping it
            // here left the strip blank until the first background poll
            // landed, minutes later, which read as the feature being broken.
            // A WindowApply carries None and must not blank a good calendar.
            if lr.github_calendar.is_some() {
                app.contrib.calendar = lr.github_calendar;
            }
            app.clamp_after_reload();
            app.last_refreshed = Some(chrono::Local::now());
            match lr.kind {
                LoadKind::Initial => {}
                LoadKind::Reload => match &lr.source {
                    // `R` exists to be current, so a reload that could only
                    // rebuild from the cache must not claim it reloaded.
                    app::DatasetSource::Fallback { failure, .. } => app.set_status(
                        format!(
                            "Reloaded from cache: GitHub {}",
                            ui::github_failure_label(failure)
                        ),
                        true,
                    ),
                    _ => app.set_status("Reloaded".to_string(), false),
                },
                // `R` under a known limit: nothing was sent, so the status
                // says when GitHub resumes instead of `Reloaded` (A6).
                LoadKind::FromMemory => {
                    let status = match app.github.limit_until(now) {
                        Some(until) => format!("Rebuilt locally: {}", limited_status(until)),
                        None => "Rebuilt locally".to_string(),
                    };
                    app.set_status(status, false);
                }
                LoadKind::WindowApply(w) => {
                    window_store.save(&w);
                    let label = app.header.clone();
                    app.set_status(format!("Window: {label}"), false);
                }
            }
            // After the load's own message, so it wins (N2): the clone stays
            // unclaimed on every load until it gets an origin remote, and a
            // `Reloaded` that hid the reason would leave it unexplained.
            if let Some(line) = lr.ambiguity {
                app.set_status(line, true);
            }
        }
        Err(e) => {
            if let Some(failure) = e.github_failure {
                // An applied attempt: its reading first, then its outcome.
                app.github.observe_budget(e.budget.as_deref(), true, now);
                app.github.attempt_failed(failure, now);
            }
            // The status message says it once; `load_error` keeps saying it
            // for as long as there is nothing on screen to say it instead.
            app.set_status(format!("Load failed: {}", e.message), true);
            app.load_error = Some(e.message);
        }
    }
}

/// Run the fetch cap's pre-check on every row against `dataset`
/// (`FetchFacts::assess_growth`): whenever the dataset or the rows change,
/// so every automatic selection reads a current hold off the row.
pub(crate) fn assess_size_holds(
    repos: &mut [RepoStatus],
    dataset: &[github::GithubRepo],
    cap: Option<u64>,
) {
    for repo in repos {
        let current = disk_usage_of(repo, dataset);
        repo.fetch.assess_growth(current, cap);
    }
}

/// Rows a load rebuilt, with what this session learned about each checkout's
/// fetches carried over from the row it replaces (`FetchFacts::carried_into`).
/// Matched by path, the key the fetch facts are kept under.
fn carry_fetch_facts(old: &[RepoStatus], mut loaded: Vec<RepoStatus>) -> Vec<RepoStatus> {
    let by_path: HashMap<&str, &model::FetchFacts> = old
        .iter()
        .filter_map(|r| Some((r.path.as_deref()?, &r.fetch)))
        .collect();
    for repo in &mut loaded {
        if let Some(kept) = repo.path.as_deref().and_then(|p| by_path.get(p)) {
            repo.fetch = kept.carried_into(&repo.fetch);
        }
    }
    loaded
}

#[cfg(test)]
mod tests;
