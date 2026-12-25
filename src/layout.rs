//! Which folder each asset goes to: with those whose names begin alike, and never too many in one.

use std::collections::{HashMap, HashSet};

use crate::asset_type::AssetType;
use crate::file::File;
use crate::names::{Asset, Names};

/// A folder of more files than this is divided by the next word of their names.
const FULL: usize = 1000;
/// Fewer files than this get no folder of their own.
const FEW: usize = 20;

/// Holds what has no folder of its own, by first letter.
const MISC: &str = "_misc";
const ENCRYPTED: &str = "_encrypted";

/// Names Windows keeps for devices.
const RESERVED: [&str; 22] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8", "com9", "lpt1", "lpt2",
    "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// The files under one name in one top folder.
struct Group {
    words: Vec<String>,
    files: usize,
}

pub struct Layout<'a> {
    names: &'a Names,
    /// Path in lower case -> path as shown.
    folders: HashMap<String, String>,
    /// The top folders that are divided.
    divided: HashSet<String>,
}

impl<'a> Layout<'a> {
    /// Takes every file of the build, so that a file has the same place whichever files are asked for.
    pub fn new<'f>(names: &'a Names, files: impl Iterator<Item = &'f File>) -> Self {
        let mut counts: HashMap<(&str, u32), usize> = HashMap::new();
        for file in files {
            let Some((_, id)) = Names::sno(&file.path) else {
                continue;
            };
            let top = Self::top(&file.path);
            *counts.entry((top, id)).or_default() += 1;
        }

        let mut groups_by_top: HashMap<&str, Vec<Group>> = HashMap::new();
        for ((top, id), files) in counts {
            let Some(asset) = names.assets.get(&id) else {
                continue;
            };
            let words = Self::words(asset);
            groups_by_top.entry(top).or_default().push(Group { words, files });
        }

        let mut layout = Self {
            names,
            folders: HashMap::new(),
            divided: HashSet::new(),
        };
        for (top, groups) in groups_by_top {
            let count: usize = groups.iter().map(|g| g.files).sum();
            if count > FULL {
                layout.divided.insert(top.to_string());
                layout.divide(top, groups, 0);
            }
        }
        layout
    }

    /// "base/Name/Name.tex" of "base/meta/7", and the same with ".payload" or ".child.2" after it for its other files.
    /// A path that is no asset's stays as it is.
    pub fn full_name(&self, path: &str) -> String {
        let Some((kind, id)) = Names::sno(path) else {
            return path.to_string();
        };
        let Some(asset) = self.names.assets.get(&id) else {
            return path.to_string();
        };
        let file_name = path.rsplit('/').next().unwrap_or_default();
        let number = file_name.split_once('-').map(|(_, number)| number);
        let name = if asset.name.is_empty() {
            format!("{ENCRYPTED}_{id}")
        } else {
            asset.name.clone()
        };
        let extension = AssetType::new(asset.group).extension();
        let folder = self.folder(Self::top(path), asset);
        let mut full_name = format!("{folder}/{name}.{extension}");
        if kind != "meta" {
            full_name.push('.');
            full_name.push_str(kind);
        }
        if let Some(number) = number {
            full_name.push('.');
            full_name.push_str(number);
        }
        full_name
    }

    /// Makes folders of the word at `depth`, and divides those that are still too full.
    fn divide(&mut self, folder: &str, groups: Vec<Group>, depth: usize) {
        let mut by_word: HashMap<String, Vec<Group>> = HashMap::new();
        for group in groups {
            if let Some(word) = group.words.get(depth) {
                let key = word.to_lowercase();
                by_word.entry(key).or_default().push(group);
            }
        }
        for (word, groups) in by_word {
            let count: usize = groups.iter().map(|g| g.files).sum();
            if count < FEW {
                continue;
            }
            let mut shown = Self::usual_spelling(&groups, depth);
            if RESERVED.contains(&word.as_str()) {
                shown.push('_');
            }
            let key = format!("{}/{word}", folder.to_lowercase());
            let path = format!("{folder}/{shown}");
            // Keys hold the words alone, without what is added to reserved ones.
            self.folders.insert(key, path);
            if count > FULL {
                let below = format!("{folder}/{word}");
                self.divide(&below, groups, depth + 1);
            }
        }
    }

    /// The deepest folder there is for the words of the name.
    fn folder(&self, top: &str, asset: &Asset) -> String {
        if !self.divided.contains(top) {
            return top.to_string();
        }
        let words = Self::words(asset);
        let mut key = top.to_lowercase();
        let mut shown = top.to_string();
        for (depth, word) in words.iter().enumerate() {
            key.push('/');
            key.push_str(&word.to_lowercase());
            let Some(path) = self.folders.get(&key) else {
                if depth == 0 {
                    let letter = Self::letter(word);
                    return format!("{top}/{MISC}/{letter}");
                }
                break;
            };
            let last = path.rsplit('/').next().unwrap_or_default();
            shown.push('/');
            shown.push_str(last);
        }
        shown
    }

    /// The parts of a name: "Cave", "Sand" and "01" of "Cave_Sand 01". Encrypted ones go by type.
    fn words(asset: &Asset) -> Vec<String> {
        if asset.name.is_empty() {
            let type_name = AssetType::new(asset.group).name();
            return vec![ENCRYPTED.to_string(), type_name.into_owned()];
        }
        let mut words: Vec<String> = Vec::new();
        for word in asset.name.split(|c: char| !c.is_alphanumeric()) {
            if !word.is_empty() {
                words.push(word.to_string());
            }
        }
        if words.is_empty() {
            words.push("_".to_string());
        }
        words
    }

    /// The spelling most files have, as names differ in case.
    fn usual_spelling(groups: &[Group], depth: usize) -> String {
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for group in groups {
            *counts.entry(&group.words[depth]).or_default() += group.files;
        }
        let most = counts.into_iter().max_by(|a, b| (a.1, b.0).cmp(&(b.1, a.0)));
        most.map_or(String::new(), |(word, _)| word.to_string())
    }

    fn letter(word: &str) -> String {
        let first = word.chars().next().unwrap_or('_');
        if first.is_ascii_digit() {
            return "0-9".to_string();
        }
        first.to_uppercase().to_string()
    }

    fn top(path: &str) -> &str {
        path.split('/').next().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: String) -> File {
        File {
            path,
            key: [0; 9],
            size: 1,
            packed: 1,
        }
    }

    /// Names of one asset each, from id 0, all textures with a file in "base/payload".
    fn build(texts: &[String]) -> (Names, Vec<File>) {
        let mut names = Names::default();
        let mut files: Vec<File> = Vec::new();
        for (id, text) in texts.iter().enumerate() {
            let asset = Asset {
                group: 44,
                name: text.clone(),
            };
            names.assets.insert(id as u32, asset);
            files.push(file(format!("base/payload/{id}")));
        }
        (names, files)
    }

    #[test]
    fn few_files_stay_together() {
        let (names, files) = build(&["Tex".into(), String::new()]);
        let layout = Layout::new(&names, files.iter());
        for (path, full) in [
            ("base/payload/0", "base/Tex.tex.payload"),
            ("koKR_Base/child/0-12", "koKR_Base/Tex.tex.child.12"),
            ("base/meta/1", "base/_encrypted_1.tex"),
            ("base/meta/9", "base/meta/9"),
            ("base/other/0", "base/other/0"),
            ("Diablo IV.exe", "Diablo IV.exe"),
        ] {
            assert_eq!(layout.full_name(path), full);
        }
    }

    #[test]
    fn full_folders_are_divided_by_the_next_word() {
        let mut texts: Vec<String> = Vec::new();
        for i in 0..600 {
            texts.push(format!("Cave_Sand_{i}"));
            texts.push(format!("cave_Ice {i}"));
        }
        texts.extend((0..30).map(|i| format!("Aux_{i}")));
        texts.extend(["Cave_Odd".into(), "Lone_1".into(), "7up".into()]);
        texts.extend((0..25).map(|_| String::new()));
        let (names, files) = build(&texts);
        let layout = Layout::new(&names, files.iter());
        let place = |text: &str| {
            let id = texts.iter().position(|t| t == text).unwrap();
            layout.full_name(&format!("base/payload/{id}"))
        };
        assert_eq!(place("Cave_Sand_5"), "base/Cave/Sand/Cave_Sand_5.tex.payload");
        assert_eq!(place("cave_Ice 5"), "base/Cave/Ice/cave_Ice 5.tex.payload");
        assert_eq!(place("Cave_Odd"), "base/Cave/Cave_Odd.tex.payload");
        assert_eq!(place("Aux_1"), "base/Aux_/Aux_1.tex.payload");
        assert_eq!(place("Lone_1"), "base/_misc/L/Lone_1.tex.payload");
        assert_eq!(place("7up"), "base/_misc/0-9/7up.tex.payload");
        assert_eq!(
            place(""),
            format!("base/_encrypted/_encrypted_{}.tex.payload", texts.len() - 25)
        );
    }
}
