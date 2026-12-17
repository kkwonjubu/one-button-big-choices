//! Stored scores (G6 section 2): one key in the browser's local storage holds every finished
//! match as a line of name, score, seed and time. Pure: the store is a trait, so the rules of
//! the two modes are tested with stores that work, fail to get, or fail to set.

use std::collections::BTreeMap;

/// The one local storage key of Gold Keeper.
pub const KEY: &str = "gold-keeper.v1.board";
/// The header line (without its LF).
pub const HEADER: &str = "name\tscore\tseed\tms";
/// The name of a match stored before a name was given.
pub const NO_NAME: &str = "---";
/// A name has 1 to this many letters and digits.
pub const NAME_MAX: usize = 8;

/// What getting a key answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Got {
    /// The stored string.
    Value(String),
    /// The key is not there.
    NoKey,
    /// Storage is blocked or getting failed.
    Failed,
}

/// Local storage as the game sees it.
pub trait Store {
    fn get(&mut self, key: &str) -> Got;
    /// Set a string; does nothing when storage is blocked or full.
    fn set(&mut self, key: &str, value: &str);
}

/// A store in memory where getting and setting both work (the native game and tests).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MapStore {
    map: BTreeMap<String, String>,
}

impl MapStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// The value of a key, if set.
    pub fn value(&self, key: &str) -> Option<&str> {
        self.map.get(key).map(String::as_str)
    }

    /// Put a value in directly (as another tab or the board page would).
    pub fn put(&mut self, key: &str, value: &str) {
        self.map.insert(key.to_string(), value.to_string());
    }

    /// Take a key out directly.
    pub fn remove(&mut self, key: &str) {
        self.map.remove(key);
    }
}

impl Store for MapStore {
    fn get(&mut self, key: &str) -> Got {
        match self.map.get(key) {
            Some(v) => Got::Value(v.clone()),
            None => Got::NoKey,
        }
    }

    fn set(&mut self, key: &str, value: &str) {
        self.map.insert(key.to_string(), value.to_string());
    }
}

/// One finished match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    pub score: u64,
    pub seed: u64,
    /// The browser's time in milliseconds when the match ended.
    pub ms: u64,
}

impl Row {
    /// The row as its line, without the LF.
    pub fn line(&self) -> String {
        format!("{}\t{}\t{}\t{}", self.name, self.score, self.seed, self.ms)
    }
}

fn whole(s: &str) -> Option<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// One line as a row; `None` when it does not parse (not four columns, a number that is not a
/// whole number, an empty name). The header does not parse.
pub fn parse_line(line: &str) -> Option<Row> {
    let cols: Vec<&str> = line.split('\t').collect();
    if cols.len() != 4 || cols[0].is_empty() {
        return None;
    }
    Some(Row {
        name: cols[0].to_string(),
        score: whole(cols[1])?,
        seed: whole(cols[2])?,
        ms: whole(cols[3])?,
    })
}

/// The rows of a stored value, in their order; lines that do not parse are skipped.
pub fn parse(value: &str) -> Vec<Row> {
    value.split('\n').filter_map(parse_line).collect()
}

/// The stored form of a list: the header line, then one line per row, each ending with LF.
pub fn format(rows: &[Row]) -> String {
    let mut out = String::with_capacity(32 * (rows.len() + 1));
    out.push_str(HEADER);
    out.push('\n');
    for r in rows {
        out.push_str(&r.line());
        out.push('\n');
    }
    out
}

/// Whether a name is 1 to 8 upper-case letters A-Z and digits 0-9.
pub fn valid_name(name: &str) -> bool {
    (1..=NAME_MAX).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

/// Where the list lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The stored list is got again before every write, and checked after it.
    Storage,
    /// This page keeps its own list in memory.
    Memory,
}

/// The list of finished matches of this page, and its mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    mode: Mode,
    rows: Vec<Row>,
}

impl Board {
    /// The list when the page starts: the stored list; "no such key" is an empty list; "could
    /// not get" starts empty in memory mode.
    pub fn open(store: &mut impl Store) -> Board {
        match store.get(KEY) {
            Got::Value(v) => Board { mode: Mode::Storage, rows: parse(&v) },
            Got::NoKey => Board { mode: Mode::Storage, rows: Vec::new() },
            Got::Failed => Board { mode: Mode::Memory, rows: Vec::new() },
        }
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// In storage mode, get the stored list again before a write. "Could not get" keeps the
    /// current list and goes to memory mode at once.
    fn get_again(&mut self, store: &mut impl Store) {
        if self.mode != Mode::Storage {
            return;
        }
        match store.get(KEY) {
            Got::Value(v) => self.rows = parse(&v),
            Got::NoKey => self.rows.clear(),
            Got::Failed => self.mode = Mode::Memory,
        }
    }

    /// Write the whole list, then get the key again; whether it holds what was written.
    fn write(&self, store: &mut impl Store) -> bool {
        let value = format(&self.rows);
        store.set(KEY, &value);
        store.get(KEY) == Got::Value(value)
    }

    /// The highest score stored for a seed.
    pub fn best(&self, seed: u64) -> Option<u64> {
        self.rows.iter().filter(|r| r.seed == seed).map(|r| r.score).max()
    }

    /// The end of a match: get the list again (storage mode), note the best for its seed
    /// before it, add the row and write. In storage mode a failed check enters memory mode; in
    /// memory mode the whole memory list is written once here, and storage mode comes back
    /// when the check passes. Returns the best before this row.
    pub fn match_end(&mut self, store: &mut impl Store, row: Row) -> Option<u64> {
        self.get_again(store);
        let best = self.best(row.seed);
        self.rows.push(row);
        self.mode = if self.write(store) { Mode::Storage } else { Mode::Memory };
        best
    }

    /// Give the row `row` the name `name`: only that row (the first with the same full line),
    /// found again after getting the list again in storage mode, or in the memory list. If it
    /// is gone, nothing is added back. Returns the renamed row when it was found.
    pub fn rename(&mut self, store: &mut impl Store, row: &Row, name: &str) -> Option<Row> {
        self.get_again(store);
        let i = self.rows.iter().position(|r| r == row)?;
        self.rows[i].name = name.to_string();
        let renamed = self.rows[i].clone();
        if self.mode == Mode::Storage && !self.write(store) {
            self.mode = Mode::Memory;
        }
        Some(renamed)
    }

    /// The rank of a seed: its rows, score high to low, equal scores in list order.
    pub fn rank(&self, seed: u64) -> Vec<&Row> {
        let mut rows: Vec<&Row> = self.rows.iter().filter(|r| r.seed == seed).collect();
        rows.sort_by(|a, b| b.score.cmp(&a.score));
        rows
    }

    /// The place (1 = first) of `row` in the rank of its seed, if it is in the list.
    pub fn place(&self, row: &Row) -> Option<usize> {
        self.rank(row.seed).iter().position(|r| *r == row).map(|i| i + 1)
    }
}
