//! Settings, from config.ini and then the command line.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use anyhow::{bail, ensure, Context, Result};

/// The settings file, looked for in the current directory.
pub const CONFIG_FILE: &str = "config.ini";
const TEMPLATE: &str = include_str!("../config.example.ini");

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub region: String,
    pub jobs: usize,
    pub cache: PathBuf,
    pub out: Option<PathBuf>,
    pub keys: Option<PathBuf>,
    /// What `get` takes when the command line does not say.
    pub patterns: Vec<String>,
    pub names: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            region: "us".into(),
            jobs: 8,
            cache: ".cache".into(),
            out: None,
            keys: None,
            patterns: Vec::new(),
            names: Vec::new(),
        }
    }
}

impl Config {
    /// Reads a settings file; without one, everything has its default.
    pub fn load(path: &Path) -> Result<Self> {
        match fs::read_to_string(path) {
            Ok(text) => Self::parse(&text).with_context(|| format!("in {}", path.display())),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e).with_context(|| format!("cannot read {}", path.display())),
        }
    }

    /// Writes a settings file that explains every setting. Never replaces one.
    pub fn create(path: &Path) -> Result<()> {
        let mut file = fs::File::create_new(path).with_context(|| format!("cannot create {}", path.display()))?;
        file.write_all(TEMPLATE.as_bytes())?;
        Ok(())
    }

    fn parse(text: &str) -> Result<Self> {
        let mut config = Self::default();
        // Notepad may start a file with a byte order mark.
        let text = text.trim_start_matches('\u{feff}');
        for (i, line) in text.lines().enumerate() {
            let number = i + 1;
            let line = line.trim();
            if line.is_empty() || line.starts_with(['#', ';']) || line == "[download]" {
                continue;
            }
            let at = || format!("line {number}: {line}");
            let (key, value) = line.split_once('=').context("expected key = value").with_context(at)?;
            let key = key.trim();
            let value = value.trim();
            if !value.is_empty() {
                config.set(key, value).with_context(at)?;
            }
        }
        Ok(config)
    }

    /// Changes one setting, named as in the file.
    pub(crate) fn set(&mut self, key: &str, value: &str) -> Result<()> {
        match key {
            "region" => {
                ensure!(matches!(value, "us" | "eu" | "kr"), "region is us, eu or kr");
                self.region = value.into();
            }
            "jobs" => {
                self.jobs = value.parse().context("jobs needs a number")?;
                ensure!(self.jobs > 0, "jobs must be at least 1");
            }
            "cache" => self.cache = value.into(),
            "out" => self.out = Some(value.into()),
            "keys" => self.keys = Some(value.into()),
            "patterns" => self.patterns = Self::list(value),
            "names" => self.names = Self::list(value),
            _ => bail!("unknown setting {key}"),
        }
        Ok(())
    }

    /// The parts of a value between semicolons.
    fn list(value: &str) -> Vec<String> {
        let mut parts: Vec<String> = Vec::new();
        for part in value.split(';') {
            let part = part.trim();
            if !part.is_empty() {
                parts.push(part.to_string());
            }
        }
        parts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_template_holds_the_defaults() {
        assert_eq!(Config::parse(TEMPLATE).unwrap(), Config::default());
    }

    #[test]
    fn settings() {
        let text = "\u{feff}[download]\r\n; note\r\nregion = kr\r\njobs=3\r\nout = D:\\D4 #1\r\npatterns = a/*; b ;\r\nkeys =\r\n";
        let config = Config::parse(text).unwrap();
        assert_eq!((config.region.as_str(), config.jobs, config.keys), ("kr", 3, None));
        assert_eq!(config.out, Some("D:\\D4 #1".into()));
        assert_eq!(config.patterns, ["a/*", "b"]);
        for bad in ["region = cn", "jobs = 0", "jobs = x", "speed = 1", "region", "[other]"] {
            assert!(Config::parse(bad).is_err(), "{bad}");
        }
    }
}
