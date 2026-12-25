//! The live build, and objects of the CDN by their key.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::http::Http;
use crate::util::write_whole;

/// Diablo IV, as the patch servers name it.
const PRODUCT: &str = "fenris";

/// A config of the CDN: the values of each name.
pub type CdnConfig = HashMap<String, Vec<String>>;

pub struct Cdn {
    http: Http,
    /// Where configs, manifests, indexes and downloaded files are kept.
    pub cache: PathBuf,
    pub version: String,
    pub build_key: String,
    pub cdn_key: String,
    pub path: String,
    pub hosts: Vec<String>,
}

impl Cdn {
    pub fn open(region: &str, cache: &Path) -> Result<Self> {
        let http = Http::new()?;
        let versions = Self::fetch_patch_row(&http, region, "versions", "Region")?;
        let cdns = Self::fetch_patch_row(&http, region, "cdns", "Name")?;

        let version = Self::field(&versions, "VersionsName")?;
        let build_key = Self::field(&versions, "BuildConfig")?;
        let cdn_key = Self::field(&versions, "CDNConfig")?;
        let path = Self::field(&cdns, "Path")?;
        let hosts_text = Self::field(&cdns, "Hosts")?;
        let hosts: Vec<String> = hosts_text.split_whitespace().map(String::from).collect();
        let cache = cache.to_path_buf();

        let cdn = Self {
            http,
            cache,
            version,
            build_key,
            cdn_key,
            path,
            hosts,
        };
        Ok(cdn)
    }

    /// The object, or the (start, size) part of it, from whichever host has it.
    pub fn get(&self, kind: &str, key: &str, part: Option<(u64, u64)>) -> Result<Vec<u8>> {
        let dir1 = &key[..2];
        let dir2 = &key[2..4];
        let object_path = format!("{}/{kind}/{dir1}/{dir2}/{key}", self.path);

        let mut urls: Vec<String> = Vec::with_capacity(self.hosts.len());
        for host in &self.hosts {
            let url = format!("http://{host}/{object_path}");
            urls.push(url);
        }

        let data = self.http.get(&urls, part)?;
        Ok(data)
    }

    pub fn cached_path(&self, key: &str) -> PathBuf {
        let dir = &key[..2];
        self.cache.join("data").join(dir).join(key)
    }

    /// The object, kept in the cache from then on.
    pub fn cached(&self, kind: &str, key: &str) -> Result<Vec<u8>> {
        let path = self.cached_path(key);
        if let Ok(data) = fs::read(&path) {
            return Ok(data);
        }
        let data = self.get(kind, key, None)?;
        write_whole(&path, &data)?;
        Ok(data)
    }

    pub fn config(&self, key: &str) -> Result<CdnConfig> {
        let data = self.cached("config", key)?;
        let text = String::from_utf8_lossy(&data);

        let mut config = CdnConfig::new();
        for line in text.lines() {
            let Some((name, values_text)) = line.split_once(" = ") else {
                continue;
            };
            let values: Vec<String> = values_text.split_whitespace().map(String::from).collect();
            config.insert(name.to_string(), values);
        }
        Ok(config)
    }

    /// The region's row of the patch server's table `what`, where `column` holds the region.
    fn fetch_patch_row(http: &Http, region: &str, what: &str, column: &str) -> Result<HashMap<String, String>> {
        let url = format!("http://{region}.patch.battle.net:1119/{PRODUCT}/{what}");
        let text = http.get_text(&url)?;
        let row = Self::patch_row(&text, column, region);
        row.with_context(|| format!("no {what} for region {region}"))
    }

    /// The row of a patch server's table whose `column` is `value`.
    fn patch_row(text: &str, column: &str, value: &str) -> Option<HashMap<String, String>> {
        let mut lines = text.lines().filter(|line| !line.is_empty() && !line.starts_with('#'));

        // Each column is named as "Region!STRING:0": its name, then its type.
        let header = lines.next()?;
        let mut names: Vec<&str> = Vec::new();
        for title in header.split('|') {
            let name = title.split('!').next().unwrap_or(title);
            names.push(name);
        }

        for line in lines {
            let mut row: HashMap<String, String> = HashMap::new();
            for (name, cell) in names.iter().zip(line.split('|')) {
                row.insert(name.to_string(), cell.to_string());
            }
            let found = row.get(column);
            if found.is_some_and(|cell| cell == value) {
                return Some(row);
            }
        }
        None
    }

    fn field(row: &HashMap<String, String>, name: &str) -> Result<String> {
        let value = row.get(name).with_context(|| format!("no {name}"))?;
        Ok(value.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_patch_table_gives_the_row_of_a_region() {
        let text = "Region!STRING:0|VersionsName!String:0\n## seqn = 1\nus|1.0\nkr|2.0\n";
        let row = Cdn::patch_row(text, "Region", "kr").unwrap();
        assert_eq!(row["VersionsName"], "2.0");
        assert!(Cdn::patch_row(text, "Region", "cn").is_none());
    }
}
