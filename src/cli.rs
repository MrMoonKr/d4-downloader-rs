//! The command line.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

use anyhow::{bail, ensure, Context, Result};
use cascette_crypto::TactKeyStore;

use crate::asset_type::AssetType;
use crate::config::{Config, CONFIG_FILE};
use crate::file::File;
use crate::game::Game;
use crate::keys::load_keys;
use crate::names::Names;
use crate::util::human;

const USAGE: &str = "usage: d4-downloader init
       d4-downloader info
       d4-downloader list [PATTERN...] [--name NAME]... [--type TYPE]...
       d4-downloader get [PATTERN... | --name NAME... | --type TYPE... | --all] [--ids] [--dry-run] [--keys FILE] [-o DIR]
       d4-downloader scenes
options: --region us|eu|kr (default us)   --jobs N (default 8)   --cache DIR (default .cache)
get saves under names, such as base/<word>/<name>.tex.payload; --ids saves under ids, as the game has them
list also saves the whole list to <cache>/<version>/file.csv
scenes saves every scene and the assets it needs to <cache>/<version>/scene.json
init writes config.ini, which sets the defaults of these options and what a bare `get` takes";

/// A command, and what it is to work on.
#[derive(Default)]
pub struct Cli {
    command: String,
    patterns: Vec<String>,
    names: Vec<String>,
    types: Vec<String>,
    all: bool,
    dry_run: bool,
    /// Save under ids in place of names.
    ids: bool,
    config: Config,
}

impl Cli {
    /// Runs the command line, given without the program's name.
    pub fn run(args: impl IntoIterator<Item = String>) -> Result<()> {
        let args: Vec<String> = args.into_iter().collect();
        let config_path = Path::new(CONFIG_FILE);
        if args == ["init"] {
            Config::create(config_path)?;
            println!("{CONFIG_FILE}");
            return Ok(());
        }

        let config = Config::load(config_path)?;
        let cli = Self::parse(args, config)?;
        let keys = load_keys(cli.config.keys.as_deref())?;
        let game = Game::open(&cli.config.region, &cli.config.cache)?;
        if cli.command == "info" {
            Self::show_info(&game.files);
            return Ok(());
        }

        let names = cli.load_names(&game, &keys)?;
        if cli.command == "scenes" {
            let path = game.save_scenes(&names, &keys, cli.config.jobs)?;
            println!("{}", path.display());
            return Ok(());
        }

        let files = cli.select(&game, &names);
        if cli.command == "list" {
            cli.list(&game, &names, &files)
        } else {
            cli.get(&game, &files, &keys)
        }
    }

    /// Reads the command line, over the settings of the file.
    fn parse(args: impl IntoIterator<Item = String>, config: Config) -> Result<Self> {
        let mut args = args.into_iter();
        let command = args.next().unwrap_or_default();
        ensure!(
            matches!(command.as_str(), "info" | "list" | "get" | "scenes"),
            "{USAGE}"
        );

        let mut cli = Self {
            command,
            config,
            ..Self::default()
        };
        while let Some(arg) = args.next() {
            let mut value = || args.next().with_context(|| format!("{arg} needs a value\n{USAGE}"));
            match arg.as_str() {
                "--name" => cli.names.push(value()?),
                "--type" => cli.types.push(value()?),
                "--all" => cli.all = true,
                "--ids" => cli.ids = true,
                "--dry-run" => cli.dry_run = true,
                "--region" | "--jobs" | "--keys" | "--cache" => {
                    let setting = &arg[2..];
                    let text = value()?;
                    cli.config.set(setting, &text)?;
                }
                "-o" | "--out-dir" => {
                    let text = value()?;
                    cli.config.set("out", &text)?;
                }
                _ if arg.starts_with('-') => bail!("unknown option {arg}\n{USAGE}"),
                _ => cli.patterns.push(arg),
            }
        }

        let is_get = cli.command == "get";
        ensure!(!cli.ids || is_get, "--ids is for get");
        let chosen = !cli.patterns.is_empty() || !cli.names.is_empty() || !cli.types.is_empty();
        ensure!(
            cli.command != "scenes" || !chosen,
            "scenes takes every scene, and no patterns"
        );
        ensure!(
            !(cli.all && chosen),
            "--all takes everything: leave out the patterns, --name and --type"
        );
        if is_get && !chosen && !cli.all {
            cli.patterns = cli.config.patterns.clone();
            cli.names = cli.config.names.clone();
            let chosen = !cli.patterns.is_empty() || !cli.names.is_empty();
            ensure!(
                chosen,
                "get needs a pattern, --name, --type or --all, or patterns or names in {CONFIG_FILE}"
            );
        }
        Ok(cli)
    }

    /// The names of assets, when the command has a use for them.
    fn load_names(&self, game: &Game, keys: &TactKeyStore) -> Result<Names> {
        let shows_names = self.command == "list" || !self.ids;
        let asks_names = !self.names.is_empty() || !self.types.is_empty();
        if !shows_names && !asks_names {
            return Ok(Names::default());
        }
        let names = game.names(keys, self.config.jobs)?;
        Ok(names)
    }

    fn select(&self, game: &Game, names: &Names) -> Vec<File> {
        // The list shows the paths of the game, which are what patterns are matched with.
        if self.command == "list" || self.ids {
            game.select(&self.patterns, &self.names, &self.types, names)
        } else {
            game.select_named(&self.patterns, &self.names, &self.types, names)
        }
    }

    fn list(&self, game: &Game, names: &Names, files: &[File]) -> Result<()> {
        let stdout = std::io::stdout().lock();
        let mut out = std::io::BufWriter::new(stdout);
        for file in files {
            let size = file.size;
            let path = &file.path;
            let asset = names.asset(path);
            let name = asset.map_or("", |a| a.name.as_str());
            let type_name = asset.map_or("".into(), |a| AssetType::new(a.group).name());
            writeln!(out, "{size}\t{path}\t{name}\t{type_name}")?;
        }
        out.flush()?;

        let total_size = File::total_size(files);
        eprintln!("{} files, {}", files.len(), human(total_size));
        // The list was shown all the same: another program may hold the old file open.
        let saved = game.save_list(names, self.config.jobs);
        match saved {
            Ok(path) => eprintln!("whole list: {}", path.display()),
            Err(e) => eprintln!("{e:#}"),
        }
        Ok(())
    }

    fn get(&self, game: &Game, files: &[File], keys: &TactKeyStore) -> Result<()> {
        ensure!(!files.is_empty(), "nothing matches");
        let default_out = if self.ids { game.ids_dir() } else { game.out_dir() };
        let out = self.config.out.clone().unwrap_or(default_out);
        let done = game.get(files, &out, keys, self.config.jobs, self.dry_run)?;
        let failed = done.map_or(0, |(tally, _)| tally.failed.len());
        ensure!(
            failed == 0,
            "{failed} files failed; run the same command again to retry them"
        );
        println!("{}", out.display());
        Ok(())
    }

    fn show_info(files: &[File]) {
        let mut groups: BTreeMap<String, Vec<File>> = BTreeMap::new();
        for file in files {
            let parts: Vec<&str> = file.path.split('/').collect();
            let group = match parts.len() {
                1 => "(root)".to_string(),
                2 => format!("{}/", parts[0]),
                _ => format!("{}/{}/", parts[0], parts[1]),
            };
            groups.entry(group).or_default().push(file.clone());
        }

        println!("{:>9}  {:>9}  {:>9}", "files", "download", "on disk");
        for (name, files) in &groups {
            Self::show_info_row(name, files);
        }
        Self::show_info_row("total", files);
    }

    fn show_info_row(name: &str, files: &[File]) {
        let count = files.len();
        let packed = human(File::total_packed(files));
        let size = human(File::total_size(files));
        println!("{count:>9}  {packed:>9}  {size:>9}  {name}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments() {
        let parse = |line: &str| Cli::parse(line.split(' ').map(String::from), Config::default());
        let args = parse("get base/* --name x --jobs 3 -o out --dry-run --ids").unwrap();
        assert_eq!((args.patterns.len(), args.names.len(), args.config.jobs), (1, 1, 3));
        assert!(args.dry_run && args.ids);
        assert!(!parse("get --all").unwrap().ids, "names are the default");
        for bad in [
            "get",
            "get a --all",
            "get --type x --all",
            "list --type",
            "fly",
            "list --name",
            "get a --jobs 0",
            "get a --region cn",
            "list --what",
            "list --ids",
            "get a --named",
            "scenes a",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_command_line_wins_over_the_file() {
        let config = Config {
            region: "kr".into(),
            jobs: 2,
            patterns: vec!["a".into()],
            ..Config::default()
        };
        let parse = |line: &str| Cli::parse(line.split(' ').map(String::from), config.clone()).unwrap();
        let args = parse("get --jobs 5");
        assert_eq!((args.config.region.as_str(), args.config.jobs), ("kr", 5));
        assert_eq!(args.patterns, ["a"]);
        assert_eq!(parse("get b").patterns, ["b"]);
        assert!(parse("get --name x").patterns.is_empty());
        assert!(parse("get --type x").patterns.is_empty());
        assert!(parse("get --all").patterns.is_empty());
        assert!(parse("list").patterns.is_empty());
    }
}
