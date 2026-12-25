//! Downloads that move on to the next host when one fails.

use std::collections::HashSet;
use std::time::Duration;

use anyhow::{anyhow, ensure, Result};
use reqwest::blocking::Client;
use reqwest::StatusCode;

const TRIES: usize = 5;

pub struct Http {
    client: Client,
}

impl Http {
    pub fn new() -> Result<Self> {
        let connect_timeout = Duration::from_secs(20);
        let timeout = Duration::from_secs(300);
        let builder = Client::builder().connect_timeout(connect_timeout).timeout(timeout);
        let client = builder.build()?;
        Ok(Self { client })
    }

    pub fn get_text(&self, url: &str) -> Result<String> {
        let response = self.client.get(url).send()?;
        let response = response.error_for_status()?;
        let text = response.text()?;
        Ok(text)
    }

    /// The object at any of the urls, or the (start, size) part of it. Moves on to the next url when one fails.
    pub fn get(&self, urls: &[String], part: Option<(u64, u64)>) -> Result<Vec<u8>> {
        let mut last_error = anyhow!("no address to download from");
        let mut missing: HashSet<&String> = HashSet::new();
        let tries = TRIES.max(urls.len());
        for (attempt, url) in urls.iter().cycle().take(tries).enumerate() {
            if missing.contains(url) {
                continue;
            }
            let result = self.get_from(url, part);
            match result {
                Ok(Some(data)) => return Ok(data),
                Ok(None) => {
                    last_error = anyhow!("404 {url}");
                    missing.insert(url);
                    if missing.len() == urls.len() {
                        break;
                    }
                }
                Err(e) => {
                    last_error = e.context(url.clone());
                    let wait = Duration::from_secs(1 + attempt as u64);
                    std::thread::sleep(wait);
                }
            }
        }
        Err(last_error)
    }

    /// None when the host does not have it.
    fn get_from(&self, url: &str, part: Option<(u64, u64)>) -> Result<Option<Vec<u8>>> {
        let mut request = self.client.get(url);
        if let Some((start, size)) = part {
            let last = start + size - 1;
            let range = format!("bytes={start}-{last}");
            request = request.header("Range", range);
        }

        let response = request.send()?;
        let status = response.status();
        if status == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let response = response.error_for_status()?;
        let is_partial = status == StatusCode::PARTIAL_CONTENT;
        ensure!(part.is_none() || is_partial, "the range was ignored (HTTP {status})");

        let body = response.bytes()?;
        let data = body.to_vec();
        if let Some((_, size)) = part {
            let received = data.len() as u64;
            ensure!(received == size, "asked for {size} bytes, got {received}");
        }
        Ok(Some(data))
    }
}
