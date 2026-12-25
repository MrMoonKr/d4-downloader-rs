//! The live build of the game.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use cascette_crypto::TactKeyStore;

use crate::archives::Archives;
use crate::asset_type::AssetType;
use crate::cdn::{Cdn, CdnConfig};
use crate::dependencies::{self, Dependencies};
use crate::download::{Download, Locked};
use crate::file::{File, Key};
use crate::layout::Layout;
use crate::list::List;
use crate::names::Names;
use crate::scene_list::SceneList;
use crate::tally::Tally;
use crate::util::{any_glob, check_paths, human, make_room};
use crate::vfs::Vfs;

/// The live build: what the CDN holds, before anything of it is downloaded.
pub struct Game {
    cdn: Cdn,
    config: CdnConfig,
    pub files: Vec<File>,
}

impl Game {
    pub fn open(region: &str, cache: &Path) -> Result<Self> {
        let cdn = Cdn::open(region, cache)?;
        let hosts = cdn.hosts.join(", ");
        eprintln!("Diablo IV {} [{region}] {hosts}", cdn.version);
        let config = cdn.config(&cdn.cdn_key)?;
        let build = cdn.config(&cdn.build_key)?;
        let files = Vfs::load_files(&cdn, &build)?;
        Ok(Self { cdn, config, files })
    }

    /// The names and types of every asset. Encrypted names are read with the keys given.
    pub fn names(&self, keys: &TactKeyStore, jobs: usize) -> Result<Names> {
        let archives = self.archives(jobs);
        let names = Names::load(&archives, &self.files, keys)?;
        Ok(names)
    }

    /// The files any pattern matches (all, with none), of the assets any name and any type matches (likewise).
    pub fn select(&self, patterns: &[String], wanted: &[String], types: &[String], names: &Names) -> Vec<File> {
        Self::select_from(self.files.iter(), patterns, wanted, types, names)
    }

    /// The same, saved under full names, with the files of assets that use the data of another.
    pub fn select_named(&self, patterns: &[String], wanted: &[String], types: &[String], names: &Names) -> Vec<File> {
        let shared = names.shared_files(&self.files);
        let shared_files = shared.iter().map(|s| &s.file);
        let all = self.files.iter().chain(shared_files);
        let layout = Layout::new(names, all.clone());
        let mut files = Self::select_from(all, patterns, wanted, types, names);
        for file in &mut files {
            file.path = layout.full_name(&file.path);
        }
        files
    }

    /// Downloads the files not already in `out`. None when there was nothing to do, or only a dry run.
    pub fn get(
        &self,
        files: &[File],
        out: &Path,
        keys: &TactKeyStore,
        jobs: usize,
        dry_run: bool,
    ) -> Result<Option<(Tally, Locked)>> {
        check_paths(files.iter().map(|f| f.path.as_str()))?;
        let mut todo: Vec<File> = Vec::new();
        for file in files {
            if !Self::is_there(file, out) {
                todo.push(file.clone());
            }
        }

        let count = files.len();
        let there = count - todo.len();
        let to_receive = File::total_packed(&todo);
        let need = File::total_size(&todo);
        eprintln!(
            "{count} files, {there} already there; to download {}, {} on disk, into {}",
            human(to_receive),
            human(need),
            out.display()
        );
        if dry_run || todo.is_empty() {
            return Ok(None);
        }

        make_room(out, need)?;
        let archives = self.archives(jobs);
        let wanted = Self::keys_of(&todo);
        let places = archives.locate(&wanted)?;
        let (tally, locked) = Download::run(&archives, places, &todo, out, keys, jobs)?;

        tally.show_failed();
        for (key, count) in &locked {
            let key_name = key.swap_bytes();
            eprintln!("encrypted, no key {key_name:016x}: {count} files left out");
        }
        let written = tally.files;
        let failed = tally.failed.len();
        let encrypted: usize = locked.values().sum();
        eprintln!("{written} files written, {failed} failed, {encrypted} encrypted");
        Ok(Some((tally, locked)))
    }

    /// Writes the list of every file of the build, and tells where.
    pub fn save_list(&self, names: &Names, jobs: usize) -> Result<PathBuf> {
        let path = self.version_dir().join("file.csv");
        let wanted = Self::keys_of(&self.files);
        let places = self.archives(jobs).locate(&wanted)?;
        let shared = names.shared_files(&self.files);
        let all = self.files.iter().chain(shared.iter().map(|s| &s.file));
        let layout = Layout::new(names, all);
        let list = List {
            files: &self.files,
            shared: &shared,
            names,
            layout: &layout,
            places: &places,
        };
        list.save(&path)
            .with_context(|| format!("cannot save {}", path.display()))?;
        Ok(path)
    }

    /// Writes the list of every scene and the assets it needs, and tells where.
    pub fn save_scenes(&self, names: &Names, keys: &TactKeyStore, jobs: usize) -> Result<PathBuf> {
        let dependencies = self.dependencies(keys, jobs)?;
        let shared = names.shared_files(&self.files);
        let all = self.files.iter().chain(shared.iter().map(|s| &s.file));
        let layout = Layout::new(names, all.clone());
        let list = SceneList::new(&self.cdn.version, names, &layout, &dependencies, all);
        let path = self.version_dir().join("scene.json");
        list.save(&path)
            .with_context(|| format!("cannot save {}", path.display()))?;
        Ok(path)
    }

    /// Where files go unless told otherwise.
    pub fn out_dir(&self) -> PathBuf {
        self.version_dir().join("named")
    }

    /// The same for files under ids, which are kept apart from those under full names.
    pub fn ids_dir(&self) -> PathBuf {
        self.version_dir().join("files")
    }

    fn version_dir(&self) -> PathBuf {
        self.cdn.cache.join(&self.cdn.version)
    }

    /// Reads the table of what each asset uses, which is kept unpacked among the files under ids.
    fn dependencies(&self, keys: &TactKeyStore, jobs: usize) -> Result<Dependencies> {
        let table = self.files.iter().find(|f| f.path == dependencies::TABLE);
        let table = table.with_context(|| format!("the build has no {}", dependencies::TABLE))?;
        let out = self.ids_dir();
        self.get(std::slice::from_ref(table), &out, keys, jobs, false)?;
        let path = out.join(&table.path);
        let data = fs::read(&path).with_context(|| format!("cannot read {}", path.display()))?;
        let dependencies = Dependencies::parse(&data).with_context(|| table.path.clone())?;
        Ok(dependencies)
    }

    fn archives(&self, jobs: usize) -> Archives<'_> {
        Archives::new(&self.cdn, &self.config, jobs)
    }

    fn select_from<'a>(
        files: impl Iterator<Item = &'a File>,
        patterns: &[String],
        wanted: &[String],
        types: &[String],
        names: &Names,
    ) -> Vec<File> {
        let patterns: Vec<String> = patterns.iter().map(|p| p.replace('\\', "/")).collect();
        let mut chosen: Vec<File> = Vec::new();
        for file in files {
            if !any_glob(&patterns, &file.path) {
                continue;
            }
            let asset = names.asset(&file.path);
            let name = asset.map_or("", |a| a.name.as_str());
            let group = asset.map(|a| a.group);
            if any_glob(wanted, name) && AssetType::is_wanted(group, types) {
                chosen.push(file.clone());
            }
        }
        chosen
    }

    /// Whether `out` has the file already, by its size.
    fn is_there(file: &File, out: &Path) -> bool {
        let path = out.join(&file.path);
        let Ok(metadata) = fs::metadata(path) else {
            return false;
        };
        metadata.is_file() && metadata.len() == file.size
    }

    fn keys_of(files: &[File]) -> HashSet<Key> {
        files.iter().map(|f| f.key).collect()
    }
}
