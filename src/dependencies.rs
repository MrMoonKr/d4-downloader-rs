//! Which assets each asset uses, as the game's own table tells it.

use std::collections::{HashMap, HashSet};

use anyhow::{ensure, Context, Result};

/// The path of the table among the files of a build.
pub const TABLE: &str = "base/DependencyTable.dat";

/// (type, SNO id, count, index of the first) of an asset, and (type, SNO id) of one it uses.
const ASSET_SIZE: usize = 16;
const USE_SIZE: usize = 8;

/// An asset, by its type and SNO id.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Link {
    pub group: u32,
    pub id: u32,
}

pub struct Dependencies {
    /// SNO id -> (index of the first, count) in `links`.
    ranges: HashMap<u32, (usize, usize)>,
    links: Vec<Link>,
}

impl Dependencies {
    /// Reads the table: a count and the assets, then a count and what they use. Assets that use the same
    /// share one part of it.
    pub fn parse(data: &[u8]) -> Result<Self> {
        let asset_count = Self::int(data, 0)? as usize;
        let assets_start = 4;
        let link_count_at = assets_start + ASSET_SIZE * asset_count;
        let link_count = Self::int(data, link_count_at)? as usize;
        let links_start = link_count_at + 4;
        let end = links_start + USE_SIZE * link_count;
        ensure!(end == data.len(), "a layout this tool does not know");

        let mut ranges: HashMap<u32, (usize, usize)> = HashMap::with_capacity(asset_count);
        for at in (assets_start..link_count_at).step_by(ASSET_SIZE) {
            let id = Self::int(data, at + 4)?;
            let count = Self::int(data, at + 8)? as usize;
            let first = Self::int(data, at + 12)? as usize;
            ensure!(first + count <= link_count, "asset {id} uses what is past the end");
            ranges.insert(id, (first, count));
        }

        let mut links: Vec<Link> = Vec::with_capacity(link_count);
        for at in (links_start..end).step_by(USE_SIZE) {
            let group = Self::int(data, at)?;
            let id = Self::int(data, at + 4)?;
            links.push(Link { group, id });
        }
        Ok(Self { ranges, links })
    }

    /// What the asset itself uses.
    pub fn of(&self, id: u32) -> &[Link] {
        let Some(&(first, count)) = self.ranges.get(&id) else {
            return &[];
        };
        &self.links[first..first + count]
    }

    /// All the asset needs: what it uses, what that uses, and so on, of the types in `groups`. In order, without itself.
    pub fn all_of(&self, id: u32, groups: &[u32]) -> Vec<Link> {
        let mut seen: HashSet<u32> = HashSet::from([id]);
        let mut found: Vec<Link> = Vec::new();
        let mut waiting: Vec<u32> = vec![id];
        while let Some(user) = waiting.pop() {
            for link in self.of(user) {
                if groups.contains(&link.group) && seen.insert(link.id) {
                    found.push(*link);
                    waiting.push(link.id);
                }
            }
        }
        found.sort();
        found
    }

    fn int(data: &[u8], at: usize) -> Result<u32> {
        let slice = data.get(at..at + 4).context("cut short")?;
        let bytes: [u8; 4] = slice.try_into()?;
        Ok(u32::from_le_bytes(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ints(v: &[u32]) -> Vec<u8> {
        v.iter().flat_map(|n| n.to_le_bytes()).collect()
    }

    #[test]
    fn uses_are_followed_to_the_end() {
        // 1 uses 2 and a sound, 2 uses 3 and 1 again.
        let table = ints(&[2, 33, 1, 2, 0, 9, 2, 2, 2, 4, 9, 2, 40, 5, 57, 3, 33, 1]);
        let dependencies = Dependencies::parse(&table).unwrap();
        let link = |group, id| Link { group, id };
        assert_eq!(dependencies.of(1), [link(9, 2), link(40, 5)]);
        assert!(dependencies.of(3).is_empty());
        assert_eq!(dependencies.all_of(1, &[9, 33, 57]), [link(9, 2), link(57, 3)]);

        assert!(Dependencies::parse(&table[..table.len() - 4]).is_err());
        assert!(Dependencies::parse(&ints(&[1, 33, 1, 2, 0, 1, 9, 2])).is_err());
    }
}
