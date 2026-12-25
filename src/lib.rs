//! Download Diablo IV's files from Blizzard's CDN, without the game or Battle.net installed.
//!
//! ```no_run
//! # fn main() -> anyhow::Result<()> {
//! use d4_downloader::{Game, TactKeyStore};
//!
//! let game = Game::open("us", ".cache".as_ref())?;
//! let keys = TactKeyStore::empty();
//! let names = game.names(&keys, 8)?;
//! let files = game.select_named(&["koKR_Text/*".into()], &[], &[], &names);
//! game.get(&files, &game.out_dir(), &keys, 8, false)?;
//! # Ok(())
//! # }
//! ```

mod archives;
mod asset_type;
mod blte;
mod cdn;
mod cli;
mod config;
mod dependencies;
mod download;
mod file;
mod game;
mod http;
mod keys;
mod layout;
mod list;
mod names;
mod scene_list;
mod tally;
mod util;
mod vfs;

pub use cascette_crypto::TactKeyStore;
pub use cli::Cli;
pub use config::{Config, CONFIG_FILE};
pub use download::Locked;
pub use file::File;
pub use game::Game;
pub use keys::load_keys;
pub use names::{Asset, Names};
pub use tally::Tally;
