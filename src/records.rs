//! Best times, the Marathon table and the caves reached, kept as plain text in
//! the user's data directory.

use std::path::PathBuf;

use crate::cave::CAVES;

/// Rows in the Marathon table, and the longest name in it.
pub const ROWS: usize = 10;
pub const NAME: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub name: String,
    pub ticks: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Records {
    /// Best Practice time for each cave, in ticks.
    pub best: [Option<u32>; CAVES.len()],
    /// How many caves can be chosen in Practice.
    pub unlocked: usize,
    /// Completed Marathon runs, quickest first.
    pub runs: Vec<Run>,
    /// Show where a jump would go, in Practice.
    pub guide: bool,
    /// Where to save; `None` keeps them in memory only.
    path: Option<PathBuf>,
}

impl Records {
    /// Nothing recorded, and nothing saved: for tests and screenshots.
    pub fn in_memory() -> Self {
        Self {
            best: [None; CAVES.len()],
            unlocked: 1,
            runs: Vec::new(),
            guide: false,
            path: None,
        }
    }

    pub fn load() -> Self {
        let path = dirs::data_dir().map(|d| d.join("boogaloo-la-puce").join("records.txt"));
        Self::load_from(path)
    }

    fn load_from(path: Option<PathBuf>) -> Self {
        let text = path.as_ref().and_then(|p| std::fs::read_to_string(p).ok());
        let mut records = Self { path, ..Self::in_memory() };
        records.read(&text.unwrap_or_default());
        records
    }

    /// Take in saved lines, skipping any that make no sense.
    fn read(&mut self, text: &str) {
        for line in text.lines() {
            match line.split('\t').collect::<Vec<_>>()[..] {
                ["best", cave, ticks] => {
                    if let (Ok(cave), Ok(ticks)) = (cave.parse::<usize>(), ticks.parse())
                        && let Some(slot) = self.best.get_mut(cave)
                    {
                        *slot = Some(ticks);
                    }
                }
                ["guide", on] => self.guide = on == "1",
                ["unlocked", n] => {
                    if let Ok(n) = n.parse::<usize>() {
                        self.unlocked = n.clamp(1, CAVES.len());
                    }
                }
                ["run", ticks, name] => {
                    if let Ok(ticks) = ticks.parse() {
                        let name = name.chars().take(NAME).collect();
                        self.runs.push(Run { name, ticks });
                    }
                }
                _ => {}
            }
        }
        self.runs.sort_by_key(|r| r.ticks);
        self.runs.truncate(ROWS);
    }

    fn text(&self) -> String {
        let mut out = format!("unlocked\t{}\n", self.unlocked);
        out += &format!("guide\t{}\n", u8::from(self.guide));
        for (cave, best) in self.best.iter().enumerate() {
            if let Some(ticks) = best {
                out += &format!("best\t{cave}\t{ticks}\n");
            }
        }
        for r in &self.runs {
            out += &format!("run\t{}\t{}\n", r.ticks, r.name);
        }
        out
    }

    /// Write to a temporary file first, so a failure cannot lose old records.
    fn save(&self) {
        let Some(path) = &self.path else { return };
        let write = || -> std::io::Result<()> {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            let next = path.with_extension("new");
            std::fs::write(&next, self.text())?;
            std::fs::rename(next, path)
        };
        if let Err(e) = write() {
            eprintln!("records not saved: {e}");
        }
    }

    /// The directory records are saved in, if they are.
    pub fn dir(&self) -> Option<PathBuf> {
        Some(self.path.as_ref()?.parent()?.to_path_buf())
    }

    pub fn toggle_guide(&mut self) {
        self.guide = !self.guide;
        self.save();
    }

    /// Let a cave be chosen in Practice.
    pub fn reach(&mut self, cave: usize) {
        let unlocked = self.unlocked.max((cave + 1).min(CAVES.len()));
        if unlocked != self.unlocked {
            self.unlocked = unlocked;
            self.save();
        }
    }

    /// Record a Practice time. True if it is a new best.
    pub fn practice(&mut self, cave: usize, ticks: u32) -> bool {
        let better = self.best[cave].is_none_or(|best| ticks < best);
        if better {
            self.best[cave] = Some(ticks);
            self.save();
        }
        better
    }

    /// The place a Marathon time would take in the table, from 0.
    pub fn rank(&self, ticks: u32) -> Option<usize> {
        let rank = self.runs.iter().position(|r| ticks < r.ticks).unwrap_or(self.runs.len());
        (rank < ROWS).then_some(rank)
    }

    pub fn add_run(&mut self, run: Run) {
        if let Some(rank) = self.rank(run.ticks) {
            self.runs.insert(rank, run);
            self.runs.truncate(ROWS);
            self.save();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(name: &str, ticks: u32) -> Run {
        Run { name: name.into(), ticks }
    }

    #[test]
    fn only_quicker_times_replace_the_best() {
        let mut r = Records::in_memory();
        assert!(r.practice(0, 500));
        assert!(!r.practice(0, 600));
        assert!(!r.practice(0, 500));
        assert!(r.practice(0, 400));
        assert_eq!(r.best[0], Some(400));
    }

    #[test]
    fn the_table_keeps_the_ten_quickest() {
        let mut r = Records::in_memory();
        for t in (1..=12).rev() {
            r.add_run(run("A", t * 100));
        }
        assert_eq!(r.runs.len(), ROWS);
        assert_eq!((r.runs[0].ticks, r.runs[9].ticks), (100, 1000));
        assert_eq!(r.rank(50), Some(0));
        assert_eq!(r.rank(5000), None);
    }

    #[test]
    fn saved_records_load_again() {
        let dir = std::env::temp_dir().join(format!("boogaloo-test-{}", std::process::id()));
        let path = dir.join("records.txt");
        let mut r = Records::load_from(Some(path.clone()));
        r.reach(2);
        r.toggle_guide();
        r.practice(1, 900);
        r.add_run(run("MO", 7000));
        let back = Records::load_from(Some(path));
        std::fs::remove_dir_all(dir).unwrap();
        assert_eq!(back, r);
        assert_eq!(back.unlocked, 3);
    }

    #[test]
    fn damaged_lines_are_skipped() {
        let mut r = Records::in_memory();
        r.read("best\t99\t5\nunlocked\t0\nrubbish\nrun\tx\ty\nbest\t0\t30\n");
        assert_eq!((r.best[0], r.unlocked, r.runs.len()), (Some(30), 1, 0));
    }
}
