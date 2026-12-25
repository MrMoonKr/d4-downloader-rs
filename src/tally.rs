//! The account of a download.

use std::time::{Duration, Instant};

use crate::util::human;

const REPORT_EVERY: Duration = Duration::from_secs(2);
const FAILED_SHOWN: usize = 20;

/// What a download has done so far, said every two seconds.
pub struct Tally {
    pub files: usize,
    pub received: u64,
    pub failed: Vec<String>,
    started: Instant,
    said: Instant,
}

impl Tally {
    pub(crate) fn new() -> Self {
        let now = Instant::now();
        Self {
            files: 0,
            received: 0,
            failed: Vec::new(),
            started: now,
            said: now,
        }
    }

    /// Of `count` files and `total` bytes to receive.
    pub(crate) fn report(&mut self, count: usize, total: u64) {
        if self.said.elapsed() < REPORT_EVERY {
            return;
        }
        self.said = Instant::now();

        let seconds = self.started.elapsed().as_secs_f64();
        let rate = self.received as f64 / seconds;
        let left_bytes = total.saturating_sub(self.received);
        let left_seconds = left_bytes as f64 / rate.max(1.0);
        let left_minutes = left_seconds / 60.0;

        let files = self.files;
        let received = human(self.received);
        let total = human(total);
        let rate = human(rate as u64);
        let failed = self.failed.len();
        eprintln!("  {received}/{total}  {files}/{count} files  {rate}/s  {left_minutes:.0} min left  failed={failed}");
    }

    pub(crate) fn show_failed(&self) {
        for line in self.failed.iter().take(FAILED_SHOWN) {
            eprintln!("FAIL {line}");
        }
        let more = self.failed.len().saturating_sub(FAILED_SHOWN);
        if more > 0 {
            eprintln!("... and {more} more");
        }
    }
}
