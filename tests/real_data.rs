//! Against the live build. These use the CDN, so they run only when asked for:
//!
//!     cargo test --test real_data -- --ignored --nocapture

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use d4_downloader::{load_keys, Config, Game, TactKeyStore, CONFIG_FILE};

/// The settings of the package's config.ini, if it has one: cargo runs tests in the package's directory.
fn config() -> Config {
    Config::load(Path::new(CONFIG_FILE)).unwrap()
}

fn live() -> Game {
    let config = config();
    Game::open(&config.region, &config.cache).unwrap()
}

#[test]
#[ignore = "uses the CDN"]
fn files_real_data() {
    let game = live();
    let paths: HashSet<String> = game.files.iter().map(|f| f.path.to_lowercase()).collect();
    println!("{} files", paths.len());
    assert_eq!(paths.len(), game.files.len(), "two paths differ only in case");
    assert!(paths.contains("base/coretoc.dat") && paths.contains("diablo iv.exe"));
}

#[test]
#[ignore = "uses the CDN"]
fn names_real_data() {
    let game = live();
    let names = game.names(&TactKeyStore::empty(), 8).unwrap();
    let files = game.select(&["base/meta/*".into()], &["*barbarian*".into()], &[], &names);
    for f in files.iter().take(20) {
        println!("{}\t{}\t{}", f.size, f.path, names.sno_name(&f.path));
    }
    println!("{} files, of {} names", files.len(), names.assets.len());
    assert!(files.len() > 1000);
    let named = game.select_named(&[], &[], &[], &names);
    let full: HashSet<String> = named.iter().map(|f| f.path.to_lowercase()).collect();
    println!("{} full names", full.len());
    assert!(full.len() > game.files.len(), "no asset shares the data of another");
    assert_eq!(full.len(), named.len(), "two files have the same full name");
    assert!(
        game.select(&["base/payload/*".into()], &[], &["texture".into()], &names)
            .len()
            > 1000
    );
}

/// Downloads what a bare `get` would, to the same place; a small set if config.ini names nothing.
#[test]
#[ignore = "downloads from the CDN"]
fn get_real_data() {
    let game = live();
    let mut config = config();
    if config.patterns.is_empty() && config.names.is_empty() {
        config.patterns = vec!["base/CoreTOC.dat".into(), "koKR_Text/*".into()];
    }
    let keys = load_keys(config.keys.as_deref()).unwrap();
    let names = game.names(&keys, config.jobs).unwrap();
    let files = game.select_named(&config.patterns, &config.names, &[], &names);
    assert!(
        !files.is_empty(),
        "nothing matches {:?} {:?}",
        config.patterns,
        config.names
    );
    let out = config.out.unwrap_or_else(|| game.out_dir());
    let done = game.get(&files, &out, &keys, config.jobs, false).unwrap();
    let (failed, locked) = done.map_or((Vec::new(), 0), |(tally, locked)| (tally.failed, locked.values().sum()));
    assert!(failed.is_empty(), "{:?}", failed.first());
    let there = files
        .iter()
        .filter(|f| fs::metadata(out.join(&f.path)).is_ok_and(|m| m.len() == f.size))
        .count();
    assert_eq!(there + locked, files.len());
}
