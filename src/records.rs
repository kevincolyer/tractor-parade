// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

//! The top ten sums raised, kept as plain text in the user's data directory, or by
//! the browser.

#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

/// Rows in the table, and the longest name in it.
pub const ROWS: usize = 10;
pub const NAME: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Score {
    pub name: String,
    pub pounds: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Records {
    /// Most raised first.
    pub scores: Vec<Score>,
    /// Where to save; `None` keeps them in memory only.
    #[cfg(not(target_arch = "wasm32"))]
    path: Option<PathBuf>,
}

impl Records {
    /// Nothing recorded, and nothing saved: for tests and screenshots.
    pub fn in_memory() -> Self {
        Self {
            scores: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            path: None,
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn load() -> Self {
        Self::load_from(dirs::data_dir().map(|d| d.join("tractor-parade").join("records.txt")))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn load_from(path: Option<PathBuf>) -> Self {
        let text = path.as_ref().and_then(|p| std::fs::read_to_string(p).ok());
        Self { path, ..Self::parse(&text.unwrap_or_default()) }
    }

    /// Read saved text; lines that make no sense are skipped.
    pub fn parse(text: &str) -> Self {
        let mut records = Self::in_memory();
        for line in text.lines() {
            if let Some((pounds, name)) = line.split_once('\t')
                && let Ok(pounds) = pounds.parse()
            {
                records.scores.push(Score { name: name.chars().take(NAME).collect(), pounds });
            }
        }
        records.scores.sort_by_key(|s| std::cmp::Reverse(s.pounds));
        records.scores.truncate(ROWS);
        records
    }

    /// The place a sum would take in the table, from 0.
    pub fn rank(&self, pounds: u32) -> Option<usize> {
        let rank = self.scores.iter().position(|s| pounds > s.pounds).unwrap_or(self.scores.len());
        (pounds > 0 && rank < ROWS).then_some(rank)
    }

    pub fn add(&mut self, score: Score) {
        if let Some(rank) = self.rank(score.pounds) {
            self.scores.insert(rank, score);
            self.scores.truncate(ROWS);
            self.save();
        }
    }

    fn text(&self) -> String {
        self.scores.iter().map(|s| format!("{}\t{}\n", s.pounds, s.name)).collect()
    }

    #[cfg(target_arch = "wasm32")]
    fn save(&self) {
        crate::web::save(&self.text());
    }

    /// Write to a temporary file first, so a failure cannot lose old records.
    #[cfg(not(target_arch = "wasm32"))]
    fn save(&self) {
        let Some(path) = &self.path else { return };
        let text = self.text();
        let write = || -> std::io::Result<()> {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            let next = path.with_extension("new");
            std::fs::write(&next, &text)?;
            std::fs::rename(next, path)
        };
        if let Err(e) = write() {
            eprintln!("records not saved: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn score(name: &str, pounds: u32) -> Score {
        Score { name: name.into(), pounds }
    }

    #[test]
    fn the_table_keeps_the_ten_largest() {
        let mut r = Records::in_memory();
        for n in 1..=12 {
            r.add(score("A", n * 100));
        }
        assert_eq!(r.scores.len(), ROWS);
        assert_eq!((r.scores[0].pounds, r.scores[9].pounds), (1200, 300));
        assert_eq!((r.rank(5000), r.rank(10), r.rank(0)), (Some(0), None, None));
    }

    #[test]
    fn saved_scores_load_again_and_rubbish_is_skipped() {
        let dir = std::env::temp_dir().join(format!("tractor-test-{}", std::process::id()));
        let path = dir.join("records.txt");
        let mut r = Records::load_from(Some(path.clone()));
        r.add(score("MO", 70));
        r.add(score("JO", 90));
        let back = Records::load_from(Some(path.clone()));
        assert_eq!(back, r);
        std::fs::write(&path, "rubbish\nx\ty\n5\tAL\n").unwrap();
        assert_eq!(Records::load_from(Some(path)).scores, [score("AL", 5)]);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
