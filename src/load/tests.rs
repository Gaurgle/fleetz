use super::*;
use crate::engine::with_coverage_note;
use crate::input::{ReloadAction, reload_action};
use crate::tests::{
    MIB, alice_app, budget_app, counted_fleet, drain, entry, fetch_failed, fetch_on, fleet_app, gh,
    hold_sizes, id_repo, land, land_account_rebuild, land_fetched, limited_now, missing_paths_app,
    owners_coverage, path_arg, poll_says_passed, poll_with, remote, status_text, test_repo,
    wt_scratch, wt_sh,
};
use crate::{contributions, git};
use clap::Parser;

/// No usable cache and the request fails: the error panel, as before, and
/// the failed attempt is recorded so the retry clock advances.
#[test]
fn a_launch_with_no_usable_cache_records_the_failed_attempt() {
    let mut app = App::new(Vec::new(), "h".to_string(), 120, 44);
    let failure = github::Failure::new(github::FailureKind::Auth, "not authenticated");
    apply_load_result(
        &mut app,
        &config::Config::default(),
        Err(LoadError {
            message: failure.message.clone(),
            github_failure: Some(failure.clone()),
            budget: None,
        }),
    );
    assert_eq!(app.load_error.as_deref(), Some("not authenticated"));
    assert_eq!(
        app.github.freshness().outcome,
        app::Outcome::Failed(failure)
    );
    assert!(app.github.freshness().last_attempt.is_some());
    assert_eq!(app.github.freshness().data_time, app::DataTime::NoData);
}

/// A reload replaces every row; the session's fetch facts go across by
/// path, so a window apply cannot wipe a failure off a row.
#[test]
fn a_reload_carries_the_fetch_facts_by_path() {
    let mut app = fleet_app(2);
    land(&mut app, 1, fetch_failed(git::FetchFailureKind::Auth));
    let reloaded = fleet_app(2).repos;
    let carried = carry_fetch_facts(&app.repos, reloaded);
    assert_eq!(carried[0].fetch, model::FetchFacts::default());
    assert_eq!(carried[1].fetch, app.repos[1].fetch);
}

/// FZ-35b (#85), criterion 4: a successful fetch records GitHub's current
/// size as the baseline and lifts the hold.
#[test]
fn a_successful_fetch_records_the_baseline_and_lifts_the_hold() {
    let mut app = fleet_app(1);
    app.dataset = vec![github::GithubRepo {
        disk_usage: Some(308_200),
        ..gh("repo-0", "2026-10-20T11:00:00Z")
    }];
    hold_sizes(&mut app, 0, 0);
    assert!(app.repos[0].fetch.size_hold().is_some());
    land(&mut app, 0, git::FetchOutcome::Succeeded);
    assert_eq!(app.repos[0].fetch.size_hold(), None);
    assert_eq!(app.repos[0].fetch.disk_baseline, Some(308_200));
    assess_size_holds(&mut app.repos, &app.dataset, app.fetch.max_bytes());
    assert_eq!(
        app.repos[0].fetch.size_hold(),
        None,
        "held again at its own size"
    );
}

/// FZ-34 (#83): a timeout from a fetch a load ran (launch, `R`) holds the
/// row like a sweep's.
#[test]
fn a_load_that_timed_out_holds_the_row() {
    let mut app = fleet_app(1);
    let path = app.repos[0].path.clone().unwrap();
    let now = chrono::Local::now();
    let mut repo = app.repos[0].clone();
    repo.fetch
        .record(&fetch_failed(git::FetchFailureKind::TimedOut), now);
    apply_load_result(
        &mut app,
        &config::Config::default(),
        Ok(Box::new(LoadResult {
            kind: LoadKind::Reload,
            started: chrono::Local::now(),
            repos: vec![repo],
            header: "h".to_string(),
            dataset: Some(Vec::new()),
            github_calendar: None,
            source: app::DatasetSource::Local,
            ambiguity: None,
            stale: Vec::new(),
            meta: None,
        })),
    );
    assert!(
        app.fetch.held(&path, now, app.refresh_interval as i64),
        "the load's timeout held nothing"
    );
}

/// The startup fetch carries the calendar; dropping it here left the
/// strip blank until the first background poll landed minutes later.
#[test]
fn a_load_result_stores_its_calendar_on_the_app() {
    let mut app = App::new(Vec::new(), "h".to_string(), 120, 44);
    assert!(app.contrib.calendar.is_none());
    let today = chrono::Local::now().date_naive();
    let mut cal = contributions::Calendar::new(today, contributions::Source::Github);
    cal.add(today, 5);
    apply_load_result(
        &mut app,
        &config::Config::default(),
        Ok(Box::new(LoadResult {
            kind: LoadKind::Initial,
            started: chrono::Local::now(),
            repos: Vec::new(),
            header: "h".to_string(),
            dataset: Some(Vec::new()),
            github_calendar: Some(Box::new(cal)),
            source: app::DatasetSource::Network,
            ambiguity: None,
            stale: Vec::new(),
            meta: None,
        })),
    );
    assert_eq!(
        app.contrib.calendar.as_ref().map(|c| c.total()),
        Some(5),
        "the startup fetch must fill the strip"
    );
}

/// A cache-served launch must leave the re-poll clock unset, so the first
/// tick polls immediately.
///
/// Startup passes `CacheMode::AnyCached` and takes any payload however
/// old, so "the load returned a dataset" never meant "GitHub was just
/// asked". Starting the clock from it put the first real poll a whole
/// `github_poll_interval` away, and the dashboard spent it showing what
/// the previous session had left on disk. Seen for real: a launch at
/// 15:38:11 painted a stale contribution count and did not correct it
/// until 15:38:50.
#[test]
fn a_cache_served_launch_leaves_the_poll_due_immediately() {
    let mut app = App::new(Vec::new(), "h".to_string(), 120, 44);
    apply_load_result(
        &mut app,
        &config::Config::default(),
        Ok(Box::new(LoadResult {
            kind: LoadKind::Initial,
            started: chrono::Local::now(),
            repos: Vec::new(),
            header: "h".to_string(),
            dataset: Some(Vec::new()),
            github_calendar: None,
            source: app::DatasetSource::Cache { written: None },
            ambiguity: None,
            stale: Vec::new(),
            meta: None,
        })),
    );
    assert!(
        app.github.freshness().last_attempt.is_none(),
        "a cached payload started the re-poll clock, delaying the first \
         real poll by a whole interval"
    );
}

/// The other half: a load that did reach GitHub has just polled, so the
/// clock starts here rather than firing again a tick later.
#[test]
fn a_network_served_launch_starts_the_poll_clock() {
    let mut app = App::new(Vec::new(), "h".to_string(), 120, 44);
    apply_load_result(
        &mut app,
        &config::Config::default(),
        Ok(Box::new(LoadResult {
            kind: LoadKind::Initial,
            started: chrono::Local::now(),
            repos: Vec::new(),
            header: "h".to_string(),
            dataset: Some(Vec::new()),
            github_calendar: None,
            source: app::DatasetSource::Network,
            ambiguity: None,
            stale: Vec::new(),
            meta: None,
        })),
    );
    assert!(
        app.github.freshness().last_attempt.is_some(),
        "fresh data should not re-poll at once"
    );
}

/// CV19: a window apply fetches nothing, so it carries no `FetchMeta`;
/// the app keeps the load's, and the apply draws its note from it.
#[test]
fn cv19_a_window_apply_keeps_the_loads_coverage_and_draws_its_note() {
    let scratch = wt_scratch("cv19");
    let store = window_state::WindowState::at(scratch.join("window.toml"));
    let config = config::Config::default();
    let mut app = App::new(Vec::new(), "h".to_string(), 120, 44);
    let meta = github::FetchMeta {
        coverage: Some(owners_coverage()),
        ..Default::default()
    };
    apply_load_result_saving_to(
        &mut app,
        &config,
        Ok(Box::new(LoadResult {
            kind: LoadKind::Initial,
            started: chrono::Local::now(),
            repos: Vec::new(),
            header: "h".to_string(),
            dataset: Some(Vec::new()),
            github_calendar: None,
            source: app::DatasetSource::Network,
            ambiguity: None,
            stale: Vec::new(),
            meta: Some(meta.clone()),
        })),
        &store,
    );
    assert_eq!(app.github_meta, meta);

    // As `spawn_window_apply` builds it, from the app's coverage.
    let w = time::TimeWindow::clamped(1, time::WindowUnit::Years);
    let header = with_coverage_note(
        w.label(config.work_start, config.work_end),
        app.github_meta.coverage.as_ref(),
        Some(w.cutoff(config.work_start, config.work_end)),
        config.repo_limit,
    );
    let notes = ViewNotes {
        header,
        ambiguity: None,
        stale: Vec::new(),
    };
    let result = window_apply_result(w, Vec::new(), notes);
    assert!(result.meta.is_none(), "a window apply fetched nothing");
    apply_load_result_saving_to(&mut app, &config, Ok(Box::new(result)), &store);

    assert_eq!(app.github_meta, meta, "the load's coverage was dropped");
    assert!(
        app.header.ends_with("(fetched 50 of 95 repos)"),
        "no note at 365 days: {}",
        app.header
    );
    std::fs::remove_dir_all(&scratch).ok();
}

/// A time-window apply re-filters what is already loaded and carries no
/// calendar. It must not blank the one already on screen.
#[test]
fn a_window_apply_does_not_blank_the_calendar() {
    let mut app = App::new(Vec::new(), "h".to_string(), 120, 44);
    let today = chrono::Local::now().date_naive();
    let mut cal = contributions::Calendar::new(today, contributions::Source::Github);
    cal.add(today, 9);
    app.contrib.calendar = Some(Box::new(cal));
    apply_load_result(
        &mut app,
        &config::Config::default(),
        Ok(Box::new(LoadResult {
            kind: LoadKind::Initial,
            started: chrono::Local::now(),
            repos: Vec::new(),
            header: "h".to_string(),
            dataset: None,
            github_calendar: None,
            source: app::DatasetSource::Network,
            ambiguity: None,
            stale: Vec::new(),
            meta: None,
        })),
    );
    assert_eq!(app.contrib.calendar.as_ref().map(|c| c.total()), Some(9));
}

#[test]
fn s16_r_under_a_rate_limit_rebuilds_from_memory_and_names_the_resume() {
    let (mut app, config) = budget_app(model::CiStatus::Passed, 1.0, 10);
    app.dataset = poll_says_passed().ok().unwrap().repos;
    let resume = limited_now(&mut app);
    assert_eq!(
        reload_action(&app, chrono::Local::now()),
        ReloadAction::FromMemory
    );
    let before = app.github.freshness().clone();
    let notes = ViewNotes {
        header: "h".to_string(),
        ambiguity: None,
        stale: Vec::new(),
    };
    apply_load_result(
        &mut app,
        &config,
        Ok(Box::new(memory_rebuild_result(vec![test_repo()], notes))),
    );
    assert_eq!(*app.github.freshness(), before, "freshness moved");
    let status = status_text(&app);
    assert_ne!(status, "Reloaded");
    assert!(
        status.contains(&resume.format("%H:%M").to_string()),
        "{status:?}"
    );
    assert!(!app.github.inflight());
    assert!(!app.loading);
}

#[tokio::test]
async fn cv15_every_rebuild_from_one_dataset_clears_the_not_covered_set() {
    let scratch = wt_scratch("cv15");
    let store = window_state::WindowState::at(scratch.join("window.toml"));
    let alice = || {
        vec![
            entry("alice", "a", model::CiStatus::Passed),
            entry("alice", "b", model::CiStatus::Passed),
        ]
    };
    let marked = || {
        let mut app = alice_app();
        app.dataset = alice();
        poll_with(
            &mut app,
            fetch_on(
                None,
                vec![entry("alice", "a", model::CiStatus::Passed)],
                None,
            ),
        );
        assert!(app.not_in_last_poll.contains(&remote("alice", "b")));
        app
    };
    let notes = || ViewNotes {
        header: "h".to_string(),
        ambiguity: None,
        stale: Vec::new(),
    };
    let config = config::Config::default();

    let mut app = marked();
    land_fetched(
        &mut app,
        LoadKind::Initial,
        None,
        alice_app().repos,
        alice(),
        None,
        &store,
    );
    assert!(app.not_in_last_poll.is_empty(), "after a launch");

    let mut app = marked();
    land_fetched(
        &mut app,
        LoadKind::Reload,
        None,
        alice_app().repos,
        alice(),
        None,
        &store,
    );
    assert!(app.not_in_last_poll.is_empty(), "after R");

    let mut app = marked();
    let w = time::TimeWindow::clamped(2, time::WindowUnit::Days);
    let result = window_apply_result(w, alice_app().repos, notes());
    apply_load_result_saving_to(&mut app, &config, Ok(Box::new(result)), &store);
    assert!(app.not_in_last_poll.is_empty(), "after a window apply");

    let mut app = marked();
    let result = memory_rebuild_result(alice_app().repos, notes());
    apply_load_result_saving_to(&mut app, &config, Ok(Box::new(result)), &store);
    assert!(
        app.not_in_last_poll.is_empty(),
        "after a rebuild from memory"
    );

    let mut app = marked();
    poll_with(
        &mut app,
        fetch_on(
            Some("B"),
            vec![entry("bob", "x", model::CiStatus::Passed)],
            None,
        ),
    );
    assert!(app.account_rebuild_due);
    assert!(!app.not_in_last_poll.is_empty());
    land_account_rebuild(&mut app, &scratch, &store).await;
    assert!(app.not_in_last_poll.is_empty(), "after an account rebuild");
    std::fs::remove_dir_all(&scratch).ok();
}

#[tokio::test]
async fn cv16_a_launch_on_an_unknown_account_rebuilds_once_on_the_first_keyed_poll() {
    let scratch = wt_scratch("cv16");
    let store = window_state::WindowState::at(scratch.join("window.toml"));
    let mut app = App::new(Vec::new(), "h".to_string(), 120, 44);
    // Served from the legacy file, or under the signed-out rule: the
    // load's account is unknown.
    apply_load_result_saving_to(
        &mut app,
        &config::Config::default(),
        Ok(Box::new(LoadResult {
            kind: LoadKind::Initial,
            started: chrono::Local::now(),
            repos: alice_app().repos,
            header: "h".to_string(),
            dataset: Some(vec![entry("alice", "a", model::CiStatus::Passed)]),
            github_calendar: None,
            source: app::DatasetSource::Cache { written: None },
            ambiguity: None,
            stale: Vec::new(),
            meta: Some(github::FetchMeta::default()),
        })),
        &store,
    );
    assert_eq!(app.github_meta.account, None);
    let a_poll = || {
        fetch_on(
            Some("A"),
            vec![entry("alice", "a", model::CiStatus::Failed)],
            None,
        )
    };

    poll_with(&mut app, a_poll());
    assert!(
        app.account_rebuild_due,
        "the first keyed poll did not rebuild"
    );
    app.account_rebuild_due = false;
    land_account_rebuild(&mut app, &scratch, &store).await;
    let rows: Vec<_> = app.repos.iter().map(|r| r.name.clone()).collect();
    assert_eq!(rows, vec!["a".to_string()], "not rebuilt from A's dataset");

    poll_with(&mut app, a_poll());
    assert!(!app.account_rebuild_due, "a second rebuild");
    std::fs::remove_dir_all(&scratch).ok();
}

#[test]
fn cv20_a_window_apply_keeps_the_account_so_a_poll_on_it_does_not_rebuild() {
    let scratch = wt_scratch("cv20");
    let store = window_state::WindowState::at(scratch.join("window.toml"));
    let mut app = App::new(Vec::new(), "h".to_string(), 120, 44);
    land_fetched(
        &mut app,
        LoadKind::Initial,
        Some("A"),
        alice_app().repos,
        vec![entry("alice", "a", model::CiStatus::Passed)],
        None,
        &store,
    );
    let w = time::TimeWindow::clamped(2, time::WindowUnit::Days);
    let notes = ViewNotes {
        header: "h".to_string(),
        ambiguity: None,
        stale: Vec::new(),
    };
    apply_load_result_saving_to(
        &mut app,
        &config::Config::default(),
        Ok(Box::new(window_apply_result(w, alice_app().repos, notes))),
        &store,
    );
    assert_eq!(app.github_meta.account.as_deref(), Some("A"));
    poll_with(
        &mut app,
        fetch_on(
            Some("A"),
            vec![entry("alice", "a", model::CiStatus::Passed)],
            None,
        ),
    );
    assert!(
        !app.account_rebuild_due,
        "a poll on the same account rebuilt"
    );
    std::fs::remove_dir_all(&scratch).ok();
}

/// Set by `load_in_a_child` to the kind of load `load_child` runs, or to
/// `starts` for `starts_in_the_child`.
const LOAD_CHILD: &str = "FLEETZ_TEST_LOAD_CHILD";

/// What `spawn_load` delivers for a fixture home with two clones, `svc`, one
/// commit behind its remote and with the empty `FETCH_HEAD` a failed fetch
/// leaves, and `idle`, fetched since its last push. Run in a child copy of
/// this test binary with the fixture as its `HOME`, as the print mode parity
/// harness does, so the real cache, config and clones stay out of it.
fn load_in_a_child(kind: &str) -> String {
    let scratch = wt_scratch(&format!("load_child_{kind}"));
    let (home, upstream) = (scratch.join("home"), scratch.join("up"));
    id_repo(&upstream, None, false);
    for name in ["svc", "idle"] {
        let clone = home.join("repos").join(name);
        wt_sh(
            &scratch,
            &[
                "git",
                "clone",
                "-q",
                &path_arg(&upstream),
                &path_arg(&clone),
            ],
        );
    }
    wt_sh(
        &upstream,
        &["git", "commit", "-q", "--allow-empty", "-m", "two"],
    );
    std::fs::write(home.join("repos/svc/.git/FETCH_HEAD"), b"").unwrap();
    std::fs::write(home.join("repos/idle/.git/FETCH_HEAD"), b"x").unwrap();
    // Signed out, so the load serves the planted cache and asks nobody.
    let bin = scratch.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join("gh"), "#!/bin/sh\nexit 1\n").unwrap();
    wt_sh(&bin, &["chmod", "+x", "gh"]);
    let path = std::env::var("PATH").unwrap_or_default();
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["load::tests::load_child", "--exact", "--test-threads=1"])
        .env_clear()
        .env("PATH", format!("{}:{path}", bin.display()))
        .env("HOME", &home)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(LOAD_CHILD, kind)
        .current_dir(&scratch)
        .output()
        .expect("run the load");
    let said = std::fs::read_to_string(home.join("loaded")).unwrap_or_else(|_| {
        panic!(
            "no load: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    });
    std::fs::remove_dir_all(&scratch).ok();
    said
}

/// The child half of `load_in_a_child`: a no-op unless it started this
/// process.
#[tokio::test]
async fn load_child() {
    let kind = match std::env::var(LOAD_CHILD).as_deref() {
        Ok("starts") => return starts_in_the_child().await,
        Ok("initial") => LoadKind::Initial,
        Ok("reload") => LoadKind::Reload,
        _ => return,
    };
    let home = dirs::home_dir().unwrap();
    let pushed = chrono::Utc::now() - chrono::Duration::hours(1);
    let node = |name: &str| {
        serde_json::json!({
            "name": name,
            "pushedAt": pushed.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
            "owner": {"__typename": "User", "login": "x"},
            "pullRequests": {"totalCount": 0},
        })
    };
    let day = serde_json::json!({"date": "2026-08-18", "contributionCount": 1});
    let payload = serde_json::json!({"data": {"viewer": {
        "repositories": {"nodes": [node("svc"), node("idle")]},
        "y0": {"contributionCalendar": {"weeks": [{"contributionDays": [day]}]}},
    }}});
    let config = config::Config::default();
    let cache = crate::cache::ApiCache::new(config.repo_limit);
    std::fs::create_dir_all(cache.path().parent().unwrap()).unwrap();
    std::fs::write(cache.path(), payload.to_string()).unwrap();

    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let claims = app::FetchClaims::default();
    spawn_load(
        &tx,
        &Args::parse_from(["fleetz"]),
        &config,
        &home.join("repos"),
        Some(time::TimeWindow::clamped(7, time::WindowUnit::Days)),
        kind,
        false,
        &claims,
        HashSet::new(),
    );
    let spawned = chrono::Local::now();
    let lr = match rx.recv().await {
        Some(AppEvent::Loaded(Ok(lr))) => lr,
        Some(AppEvent::Loaded(Err(e))) => panic!("{}", e.message),
        _ => panic!("no load"),
    };
    assert!(pushed < lr.started && lr.started <= spawned, "stamped late");
    let mut said = format!("stale {:?}", lr.stale);
    for name in ["svc", "idle"] {
        let row = lr.repos.iter().find(|r| r.name == name).expect(name);
        let fetched = row.fetch.last_attempt.is_some();
        said += &format!("; {name} fetched {fetched} behind {}", row.behind);
    }
    let left = std::fs::read(home.join("repos/svc/.git/FETCH_HEAD")).unwrap();
    said += &format!("; baseline moved {}", !left.is_empty());
    std::fs::write(home.join("loaded"), said).unwrap();
}

/// FZ-130 (#187): a launch draws the clones as they are on disk. The load
/// returns its rows with no fetch attempted and names the clone whose remote
/// is due, so a slow or failing remote holds no row.
#[test]
fn the_initial_load_names_its_stale_remotes_and_fetches_none() {
    assert_eq!(
        load_in_a_child("initial"),
        "stale [\"~/repos/svc\"]; svc fetched false behind 0; idle fetched false behind 0; \
         baseline moved false"
    );
}

/// `R` is unchanged: it fetches what is due before it builds the rows, which
/// therefore show the commit the fetch brought.
#[test]
fn r_still_fetches_before_it_draws() {
    assert_eq!(
        load_in_a_child("reload"),
        "stale [\"~/repos/svc\"]; svc fetched true behind 1; idle fetched false behind 0; \
         baseline moved true"
    );
}

/// A load of `rows` over `dataset` that named `stale`.
fn loaded(
    kind: LoadKind,
    rows: Vec<RepoStatus>,
    dataset: Vec<github::GithubRepo>,
    stale: &[String],
) -> Result<Box<LoadResult>, LoadError> {
    Ok(Box::new(LoadResult {
        kind,
        started: chrono::Local::now(),
        repos: rows,
        header: "h".to_string(),
        dataset: Some(dataset),
        github_calendar: None,
        source: app::DatasetSource::Cache { written: None },
        ambiguity: None,
        stale: stale.to_vec(),
        meta: None,
    }))
}

/// FZ-130 (#187): the landing puts the rows up, then plans one batch over the
/// stale paths: a claim for each, none for a row held after a timeout or by
/// the size pre-check the landing itself just ran, and none for a row that was
/// not stale.
#[tokio::test]
async fn a_landed_launch_claims_each_stale_path_and_no_held_one() {
    let rows = missing_paths_app(5, "launch").repos;
    let path = |i: usize| rows[i].path.clone().unwrap();
    let stale = [path(0), path(1), path(2), path(3)];
    let mut app = App::new(Vec::new(), "h".to_string(), 120, 44);
    app.fetch.set_max_bytes(Some(200 * MIB));
    let timed_out = fetch_failed(git::FetchFailureKind::TimedOut);
    app.fetch
        .record_outcome(&path(2), &timed_out, chrono::Local::now());
    let mut landing = rows.clone();
    landing[3].fetch.disk_baseline = Some(1_000);
    let grown = github::GithubRepo {
        disk_usage: Some(1_000 + 300 * 1024),
        ..gh("repo-3", "2026-10-20T11:00:00Z")
    };

    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    land_load(
        &mut app,
        &config::Config::default(),
        loaded(LoadKind::Initial, landing, vec![grown], &stale),
        &tx,
        &None,
    );
    assert_eq!(app.repos.len(), 5, "the rows are not up");
    let claimed: Vec<bool> = (0..5)
        .map(|i| app.fetch.claims().contains_key(&path(i)))
        .collect();
    assert_eq!(claimed, [true, true, false, false, false]);

    // One sweep over the stale rows: each lands once, and nothing else does.
    drop(tx);
    let mut landed: Vec<(String, bool)> = drain(rx)
        .await
        .into_iter()
        .map(|event| match event {
            AppEvent::RepoUpdated { path, claim, .. } => (path, claim.is_some()),
            _ => panic!("something other than a row landed"),
        })
        .collect();
    landed.sort();
    assert_eq!(
        landed,
        [
            (path(0), true),
            (path(1), true),
            (path(2), false),
            (path(3), false)
        ]
    );
}

/// FZ-130 (#187): only a landed launch leaves fetches behind it. A failed
/// load starts none, and neither does any other kind, whatever its list says:
/// `R` ran its own and a window apply never fetches.
#[tokio::test]
async fn a_load_that_does_not_land_or_is_no_launch_starts_no_fetch() {
    let rows = || missing_paths_app(1, "noland").repos;
    let stale = [rows()[0].path.clone().unwrap()];
    let window = time::TimeWindow::clamped(2, time::WindowUnit::Days);
    let launched = loaded(LoadKind::Initial, rows(), Vec::new(), &stale);
    assert_eq!(fetches_after_landing(&launched), stale);
    for kind in [
        LoadKind::Reload,
        LoadKind::FromMemory,
        LoadKind::WindowApply(window),
    ] {
        let result = loaded(kind, rows(), Vec::new(), &stale);
        assert!(fetches_after_landing(&result).is_empty());
    }

    for result in [
        Err(LoadError::from("no such date".to_string())),
        loaded(LoadKind::Reload, rows(), Vec::new(), &stale),
    ] {
        let mut app = missing_paths_app(1, "noland");
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        land_load(&mut app, &config::Config::default(), result, &tx, &None);
        assert!(app.fetch.claims().is_empty(), "a fetch was planned");
        drop(tx);
        assert!(drain(rx).await.is_empty(), "a sweep ran");
    }
}

/// FZ-130 (#187): a window apply or a rebuild can land on either side of a
/// batch result. Either way the row keeps the failure and the claim is over.
#[test]
fn a_batch_failure_survives_a_load_on_either_side_of_it() {
    for load_first in [true, false] {
        let mut app = missing_paths_app(1, "order");
        let path = app.repos[0].path.clone().unwrap();
        let row = app.repos[0].clone();
        let now = std::time::Instant::now();
        let token = app.fetch.claims().reserve(&path, now);
        let rebuild = |app: &mut App| {
            let result = loaded(LoadKind::FromMemory, vec![row.clone()], Vec::new(), &[]);
            apply_load_result(app, &config::Config::default(), result);
        };
        if load_first {
            rebuild(&mut app);
        }
        let failed = fetch_failed(git::FetchFailureKind::Unreachable);
        crate::sweep::land_repo_update(&mut app, &path, row.clone(), failed, token);
        if !load_first {
            rebuild(&mut app);
        }
        assert_eq!(
            app.repos[0].fetch.failure().map(|f| f.kind),
            Some(git::FetchFailureKind::Unreachable),
            "load first: {load_first}"
        );
        assert!(app.fetch.claims().is_empty(), "load first: {load_first}");
    }
}

/// The `starts` half of `load_child`: whether each `spawn_*` stamps its load
/// before the task runs. Nothing it spawned can run until the first `await`
/// here, so a stamp taken by then is older than the load's first probe.
async fn starts_in_the_child() {
    let home = dirs::home_dir().unwrap();
    let (args, config) = (Args::parse_from(["fleetz"]), config::Config::default());
    let repo_dir = home.join("repos");
    let window = time::TimeWindow::clamped(7, time::WindowUnit::Days);
    let mut app = App::new(Vec::new(), "h".to_string(), 120, 44);
    app.window = Some(window);
    let mut said = String::new();
    for name in ["window", "memory"] {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let before = chrono::Local::now();
        match name {
            "window" => spawn_window_apply(&tx, &app, &args, &config, &repo_dir, window),
            _ => spawn_memory_rebuild(&tx, &app, &args, &config, &repo_dir, false),
        }
        let spawned = chrono::Local::now();
        let lr = loop {
            match rx.recv().await {
                Some(AppEvent::Loaded(Ok(lr))) => break lr,
                Some(AppEvent::Progress(_)) => {}
                _ => panic!("no load"),
            }
        };
        let first = before <= lr.started && lr.started <= spawned;
        said += &format!("{name} {first}; ");
    }
    std::fs::write(home.join("loaded"), said).unwrap();
}

/// FZ-130 (#187), ruling 2: the window apply and the rebuild from memory carry
/// the time they were started, not the time they finished. The child asserts
/// it for launch and `R`, in `load_child`.
#[test]
fn every_load_is_stamped_before_its_first_probe() {
    assert_eq!(load_in_a_child("starts"), "window true; memory true; ");
}

/// One clone that fetched the commit its remote was ahead by while a load
/// ran: the app, the row as the load probed it before that fetch, and a time
/// before the load began. The app's row is what the fetch's landing left.
async fn fetched_under_a_load(
    scratch: &Path,
    outcome: git::FetchOutcome,
) -> (App, RepoStatus, chrono::DateTime<chrono::Local>) {
    let (mut app, _) = counted_fleet(scratch, 1);
    wt_sh(
        &scratch.join("up"),
        &["git", "commit", "-q", "--allow-empty", "-m", "two"],
    );
    let path = app.repos[0].path.clone().unwrap();
    let probe = async |row: &RepoStatus| {
        let target = crate::engine::SweepTarget {
            display_path: path.clone(),
            fs_path: path.clone().into(),
            old: Box::new(row.clone()),
        };
        crate::sweep::rebuild_repo_status(&target, None, None).await
    };
    let began = chrono::Local::now();
    let early = probe(&app.repos[0]).await;
    wt_sh(Path::new(&path), &["git", "fetch", "-q"]);
    let late = probe(&app.repos[0]).await;
    assert_eq!((early.behind, late.behind), (0, 1), "premise");
    crate::sweep::land_repo_update(&mut app, &path, late, outcome, None);
    (app, early, began)
}

/// Every kind of load that can replace a fetched row.
fn every_kind() -> [LoadKind; 4] {
    [
        LoadKind::WindowApply(time::TimeWindow::clamped(2, time::WindowUnit::Days)),
        LoadKind::Reload,
        LoadKind::FromMemory,
        LoadKind::Initial,
    ]
}

/// Land `rows` as a load of `kind` begun at `began`, saving any window to
/// `store`.
fn land_begun(
    app: &mut App,
    tx: &tokio::sync::mpsc::UnboundedSender<AppEvent>,
    kind: LoadKind,
    began: chrono::DateTime<chrono::Local>,
    rows: Vec<RepoStatus>,
    stale: &[String],
    store: &window_state::WindowState,
) {
    let mut result = loaded(kind, rows, Vec::new(), stale);
    if let Ok(lr) = &mut result {
        lr.started = began;
    }
    let config = config::Config::default();
    land_load_saving_to(app, &config, result, tx, &None, store);
}

/// FZ-130 (#187), B1: a fetch lands while a load runs, and the load then lands
/// the row as it probed it before that fetch. The row must end with the
/// fetched counts, whatever kind of load it was, when the fetch failed after
/// moving refs, and when a second such load lands while the rebuild runs.
/// Nothing is fetched again, not even by a launch that named the remote stale.
#[tokio::test]
async fn a_row_fetched_while_a_load_ran_ends_with_the_fetched_counts() {
    let [window, ..] = every_kind();
    let failed = fetch_failed(git::FetchFailureKind::Other);
    let mut cases: Vec<_> = every_kind()
        .into_iter()
        .map(|kind| (kind, git::FetchOutcome::Succeeded, 1))
        .collect();
    cases.push((LoadKind::Reload, git::FetchOutcome::Succeeded, 2));
    cases.push((window, failed, 1));
    for (i, (kind, outcome, landings)) in cases.into_iter().enumerate() {
        let case = format!("case {i}");
        let scratch = wt_scratch("fetched_under_load");
        let store = window_state::WindowState::at(scratch.join("window.toml"));
        let (mut app, early, began) = fetched_under_a_load(&scratch, outcome.clone()).await;
        let stale = [early.path.clone().unwrap()];
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        land_begun(
            &mut app,
            &tx,
            kind,
            began,
            vec![early.clone()],
            &stale,
            &store,
        );
        if landings == 2 {
            let again = LoadKind::FromMemory;
            land_begun(&mut app, &tx, again, began, vec![early], &[], &store);
        }
        drop(tx);
        let mut rebuilt = 0;
        for event in drain(rx).await {
            if let AppEvent::RepoUpdated {
                path,
                status,
                fetch,
                claim,
            } = event
            {
                assert_eq!(fetch, git::FetchOutcome::NotAttempted, "{case}");
                crate::sweep::land_repo_update(&mut app, &path, *status, fetch, claim);
                rebuilt += 1;
            }
        }
        assert_eq!(
            app.repos[0].behind, 1,
            "{case}: older probes left on the row"
        );
        assert_eq!(rebuilt, landings, "{case}: one rebuild for each landing");
        assert_eq!(app.repos[0].fetch.outcome, outcome, "{case}");
        assert!(app.fetch.claims().is_empty(), "{case}");
        std::fs::remove_dir_all(&scratch).ok();
    }
}

/// The other side of it: a load rebuilds only what a fetch it did not run
/// landed on since it began. Not a row fetched before that, not the rows an
/// ordinary `R` fetched itself, and nothing at all on a launch, which replaces
/// no row.
#[tokio::test]
async fn a_load_no_fetch_landed_under_rebuilds_nothing() {
    let scratch = wt_scratch("no_rebuild");
    let store = window_state::WindowState::at(scratch.join("window.toml"));
    let began = chrono::Local::now();
    let ms = chrono::Duration::milliseconds;
    let fetched_at = |at| {
        let mut rows = missing_paths_app(2, "norebuild").repos;
        for row in &mut rows {
            row.fetch.record(&git::FetchOutcome::Succeeded, at);
        }
        rows
    };
    let before = || fetched_at(began - ms(1));
    let itself = || fetched_at(began + ms(400));
    let mut cases = vec![
        ("an ordinary R", before(), LoadKind::Reload, itself()),
        ("a launch", Vec::new(), LoadKind::Initial, before()),
    ];
    cases.extend(
        every_kind()
            .into_iter()
            .map(|kind| ("fetched before it began", before(), kind, before())),
    );
    for (case, old, kind, new) in cases {
        let mut app = App::new(old, "h".to_string(), 120, 44);
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        land_begun(&mut app, &tx, kind, began, new, &[], &store);
        drop(tx);
        assert!(drain(rx).await.is_empty(), "{case}: rebuilt a row");
    }
    // The clock can give both the same time: counted as during.
    let path = before()[0].path.clone().unwrap();
    assert!(fetched_during(&fetched_at(began), began).contains(&path));
    std::fs::remove_dir_all(&scratch).ok();
}
