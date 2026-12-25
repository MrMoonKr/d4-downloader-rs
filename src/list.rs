//! The list of every file of a build, as a table: what each is, and where on the CDN its data is.

use std::borrow::Cow;
use std::collections::HashMap;
use std::path::Path;

use anyhow::Result;

use crate::archives::Place;
use crate::asset_type::AssetType;
use crate::file::{File, Key};
use crate::layout::Layout;
use crate::names::{Names, Shared};
use crate::util::{hex, write_whole};

const COLUMNS: [&str; 10] = [
    "id",
    "full_name",
    "type",
    "payload_from",
    "path",
    "size",
    "key",
    "archive",
    "offset",
    "packed",
];
const SEPARATOR: &str = " , ";

struct Row<'a> {
    /// None for a file of no asset.
    id: Option<u32>,
    full_name: String,
    file: &'a File,
    /// The path that holds the data, when it is another asset's.
    source: Option<&'a str>,
}

pub struct List<'a> {
    pub files: &'a [File],
    pub shared: &'a [Shared],
    pub names: &'a Names,
    pub layout: &'a Layout<'a>,
    pub places: &'a HashMap<Key, Place>,
}

impl<'a> List<'a> {
    pub fn save(&self, path: &Path) -> Result<()> {
        let table = self.table();
        write_whole(path, table.as_bytes())
    }

    fn table(&self) -> String {
        let rows = self.rows();
        let mut out = String::new();
        Self::write_line(&mut out, COLUMNS);
        for row in &rows {
            self.write_row(&mut out, row);
        }
        out
    }

    /// Rows in the order of id, those of no asset first.
    fn rows(&self) -> Vec<Row<'a>> {
        let count = self.files.len() + self.shared.len();
        let mut rows: Vec<Row<'a>> = Vec::with_capacity(count);
        for file in self.files {
            let row = self.row(file, None);
            rows.push(row);
        }
        for shared in self.shared {
            let row = self.row(&shared.file, Some(&shared.source));
            rows.push(row);
        }
        rows.sort_by(|a, b| (a.id, &a.full_name).cmp(&(b.id, &b.full_name)));
        rows
    }

    fn row(&self, file: &'a File, source: Option<&'a str>) -> Row<'a> {
        let id = Names::sno(&file.path).map(|(_, id)| id);
        let full_name = self.layout.full_name(&file.path);
        Row {
            id,
            full_name,
            file,
            source,
        }
    }

    fn write_row(&self, out: &mut String, row: &Row) {
        let file = row.file;
        let id = Self::id_text(row.id);
        let asset = self.names.asset(&file.path);
        let type_name = asset.map_or("".into(), |a| AssetType::new(a.group).name());
        let source_id = row.source.and_then(Names::sno).map(|(_, id)| id);
        let from = Self::id_text(source_id);
        let path = row.source.unwrap_or(&file.path);
        let size = file.size.to_string();

        let place = self.places.get(&file.key);
        let key = place.map_or_else(|| hex(&file.key), |p| hex(&p.key));
        // A blob in no archive is an object of its own, named by its key.
        let archive = place.map_or("", |p| p.archive.as_ref().unwrap_or(&key));
        let offset = place.map_or(String::new(), |p| p.offset.to_string());
        let packed = place.map_or(file.packed, |p| p.size).to_string();
        let cells = [
            &id,
            &row.full_name,
            &*type_name,
            &from,
            path,
            &size,
            &key,
            archive,
            &offset,
            &packed,
        ];
        Self::write_line(out, cells);
    }

    fn write_line(out: &mut String, cells: [&str; COLUMNS.len()]) {
        for (i, cell) in cells.into_iter().enumerate() {
            if i > 0 {
                out.push_str(SEPARATOR);
            }
            let text = Self::quoted(cell);
            out.push_str(&text);
        }
        out.push('\n');
    }

    /// In quotes when it holds what would end the cell. No name in build 3.3.1.74542 does.
    fn quoted(cell: &str) -> Cow<'_, str> {
        if cell.contains([',', '"', '\n', '\r']) {
            let doubled = cell.replace('"', "\"\"");
            return format!("\"{doubled}\"").into();
        }
        cell.into()
    }

    fn id_text(id: Option<u32>) -> String {
        id.map_or(String::new(), |id| id.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::names::Asset;

    #[test]
    fn a_row_tells_what_a_file_is_and_where() {
        let file = |path: &str, key: u8| File {
            path: path.into(),
            key: [key; 9],
            size: 20,
            packed: 10,
        };
        let place = |key: u8, archive: Option<&str>, offset| {
            let place = Place {
                key: [key; 16],
                archive: archive.map(Into::into),
                offset,
                size: 10,
            };
            ([key; 9], place)
        };
        let asset = |name: &str| Asset {
            group: 44,
            name: name.into(),
        };
        let names = Names {
            assets: HashMap::from([(7, asset("T,ex")), (10, asset("Twin"))]),
            ..Names::default()
        };
        let files = [file("base/payload/7", 1), file("base/meta/8", 2), file("a.exe", 3)];
        let shared = [Shared {
            file: file("base/payload/10", 1),
            source: "base/payload/7".into(),
        }];
        let places = HashMap::from([place(1, Some("arc"), 5), place(2, None, 0)]);
        let (one, two, three) = ("01".repeat(16), "02".repeat(16), "03".repeat(9));
        let expected = [
            "id , full_name , type , payload_from , path , size , key , archive , offset , packed".to_string(),
            format!(" , a.exe ,  ,  , a.exe , 20 , {three} ,  ,  , 10"),
            format!("7 , \"base/T,ex.tex.payload\" , Texture ,  , base/payload/7 , 20 , {one} , arc , 5 , 10"),
            format!("8 , base/meta/8 ,  ,  , base/meta/8 , 20 , {two} , {two} , 0 , 10"),
            format!("10 , base/Twin.tex.payload , Texture , 7 , base/payload/7 , 20 , {one} , arc , 5 , 10"),
        ];
        let layout = Layout::new(&names, files.iter());
        let list = List {
            files: &files,
            shared: &shared,
            names: &names,
            layout: &layout,
            places: &places,
        };
        let table = list.table();
        let lines: Vec<&str> = table.lines().collect();
        assert_eq!(lines, expected);
    }
}
