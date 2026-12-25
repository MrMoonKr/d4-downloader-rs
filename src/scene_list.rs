//! Every scene with the assets it needs, as JSON.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use anyhow::Result;

use crate::asset_type::AssetType;
use crate::dependencies::{Dependencies, Link};
use crate::file::File;
use crate::layout::Layout;
use crate::names::Names;
use crate::util::{json_text, write_whole};

const SCENE: u32 = 33;

/// The types that make up what is seen. Following the others too would lead to sounds, skills, quests and all they use.
#[rustfmt::skip]
const SEEN: [u32; 34] = [
    1, 6, 7, 8, 9, 11, 14, 17, 23, 24, 27, 28, 32, SCENE, 36, 37, 43, 44, 45, 47, 57, 67, 76, 77, 78, 81, 85, 88,
    101, 102, 103, 127, 152, 175,
];

/// The folder whose files are listed; the others hold those of one language.
const TOP: &str = "base/";

pub struct SceneList<'a> {
    pub version: &'a str,
    pub names: &'a Names,
    pub layout: &'a Layout<'a>,
    pub dependencies: &'a Dependencies,
    /// SNO id -> the files of the asset, in the paths of the game.
    paths: HashMap<u32, Vec<&'a str>>,
}

impl<'a> SceneList<'a> {
    pub fn new(
        version: &'a str,
        names: &'a Names,
        layout: &'a Layout<'a>,
        dependencies: &'a Dependencies,
        files: impl Iterator<Item = &'a File>,
    ) -> Self {
        let mut paths: HashMap<u32, Vec<&'a str>> = HashMap::new();
        for file in files {
            if !file.path.starts_with(TOP) {
                continue;
            }
            if let Some((_, id)) = Names::sno(&file.path) {
                paths.entry(id).or_default().push(&file.path);
            }
        }
        Self {
            version,
            names,
            layout,
            dependencies,
            paths,
        }
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let json = self.json();
        write_whole(path, json.as_bytes())
    }

    /// The scenes with the ids of their assets, then each asset once. A line for each scene and each asset.
    fn json(&self) -> String {
        let mut used: BTreeMap<u32, u32> = BTreeMap::new();
        let mut scene_lines: Vec<String> = Vec::new();
        for id in self.scenes() {
            let links = self.dependencies.all_of(id, &SEEN);
            let line = self.scene_line(id, &links);
            scene_lines.push(line);
            used.insert(id, SCENE);
            for link in links {
                used.insert(link.id, link.group);
            }
        }

        let mut asset_lines: Vec<String> = Vec::with_capacity(used.len());
        for (id, group) in used {
            let line = self.asset_line(id, group);
            asset_lines.push(line);
        }

        let version = json_text(self.version);
        let scenes = scene_lines.join(",\n");
        let assets = asset_lines.join(",\n");
        format!("{{\n\"version\": {version},\n\"scenes\": [\n{scenes}\n],\n\"assets\": {{\n{assets}\n}}\n}}\n")
    }

    /// The ids of the scenes that have files, by name.
    fn scenes(&self) -> Vec<u32> {
        let mut scenes: Vec<(&str, u32)> = Vec::new();
        for (&id, asset) in &self.names.assets {
            if asset.group == SCENE && self.paths.contains_key(&id) {
                scenes.push((&asset.name, id));
            }
        }
        scenes.sort();
        scenes.into_iter().map(|(_, id)| id).collect()
    }

    /// {"id": 1, "name": "Cave", "assets": {"Appearance": [2, 3]}}
    fn scene_line(&self, id: u32, links: &[Link]) -> String {
        let mut lists: Vec<String> = Vec::new();
        for same_type in links.chunk_by(|a, b| a.group == b.group) {
            let type_name = AssetType::new(same_type[0].group).name();
            let type_text = json_text(&type_name);
            let ids: Vec<String> = same_type.iter().map(|link| link.id.to_string()).collect();
            let ids_text = ids.join(", ");
            lists.push(format!("{type_text}: [{ids_text}]"));
        }
        let name = json_text(self.name(id));
        let assets = lists.join(", ");
        format!("{{\"id\": {id}, \"name\": {name}, \"assets\": {{{assets}}}}}")
    }

    /// "2": {"type": "Appearance", "name": "Rock", "files": ["base/Rock.app", "base/Rock.app.payload"]}
    fn asset_line(&self, id: u32, group: u32) -> String {
        let mut files: Vec<String> = Vec::new();
        for path in self.paths.get(&id).into_iter().flatten() {
            let full_name = self.layout.full_name(path);
            files.push(json_text(&full_name));
        }
        files.sort();
        let type_name = AssetType::new(group).name();
        let type_text = json_text(&type_name);
        let name = json_text(self.name(id));
        let files_text = files.join(", ");
        format!("\"{id}\": {{\"type\": {type_text}, \"name\": {name}, \"files\": [{files_text}]}}")
    }

    fn name(&self, id: u32) -> &str {
        let asset = self.names.assets.get(&id);
        asset.map_or("", |a| a.name.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::names::Asset;

    #[test]
    fn a_scene_lists_what_it_needs() {
        let asset = |group, name: &str| Asset {
            group,
            name: name.into(),
        };
        let names = Names {
            assets: HashMap::from([
                (1, asset(33, "Cave")),
                (2, asset(9, "Ro\"ck")),
                (4, asset(33, "No files")),
            ]),
            ..Names::default()
        };
        let files = ["base/payload/2", "base/meta/1", "base/meta/2", "zhHM_Base/meta/2"].map(|path| File {
            path: path.into(),
            key: [0; 9],
            size: 1,
            packed: 1,
        });
        // 1 uses 2, a sound, and a texture that has neither a name nor a file.
        let table: Vec<u8> = [1, 33, 1, 3, 0, 3, 9, 2, 40, 5, 44, 3]
            .iter()
            .flat_map(|n: &u32| n.to_le_bytes())
            .collect();
        let dependencies = Dependencies::parse(&table).unwrap();
        let layout = Layout::new(&names, files.iter());
        let list = SceneList::new("1.0", &names, &layout, &dependencies, files.iter());
        let expected = r#"{
"version": "1.0",
"scenes": [
{"id": 1, "name": "Cave", "assets": {"Appearance": [2], "Texture": [3]}}
],
"assets": {
"1": {"type": "Scene", "name": "Cave", "files": ["base/Cave.scn"]},
"2": {"type": "Appearance", "name": "Ro\"ck", "files": ["base/Ro\"ck.app", "base/Ro\"ck.app.payload"]},
"3": {"type": "Texture", "name": "", "files": []}
}
}
"#;
        let expected = expected.replace("Ro\"ck", "Ro\\\"ck");
        assert_eq!(list.json(), expected);
    }
}
