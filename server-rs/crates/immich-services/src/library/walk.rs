use std::cmp::Ordering;
use std::fs;
use std::io;
use std::iter::Peekable;
use std::time::{SystemTime, UNIX_EPOCH};
use std::vec;

use tokio::sync::mpsc;

use super::matcher::{MatchOptions, Matcher, Node};

const CHANNEL_CAPACITY: usize = 16;
const BATCH_SIZE: usize = 4096;
const MILLIS_PER_SECOND: f64 = 1e3;
const NANOS_PER_MILLI: f64 = 1e6;
const NANOS_PER_SECOND: u32 = 1_000_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkError {
    pub path: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WalkBatch {
    pub files: Vec<String>,
    pub modified: Vec<i64>,
    pub errors: Vec<WalkError>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WalkOptions {
    pub paths: Vec<String>,
    pub include_hidden: bool,
    pub exclusion_patterns: Vec<String>,
    pub extensions: Vec<String>,
}

#[derive(Debug)]
pub struct WalkOrdered {
    rx: mpsc::Receiver<WalkBatch>,
}

impl WalkOrdered {
    pub async fn next(&mut self) -> Option<WalkBatch> {
        self.rx.recv().await
    }
}

pub fn walk_ordered(options: WalkOptions) -> Result<WalkOrdered, String> {
    let matcher = Matcher::new(&MatchOptions {
        paths: Some(options.paths),
        include_hidden: options.include_hidden,
        exclusion_patterns: options.exclusion_patterns,
        extensions: options.extensions,
    })?;
    let (tx, rx) = mpsc::channel(CHANNEL_CAPACITY);
    std::thread::Builder::new()
        .name("library-walk".to_owned())
        .spawn(move || {
            let mut sender = BatchSender::new(tx);
            if emit(&matcher, &mut sender).is_ok() {
                let _ = sender.flush();
            }
        })
        .map_err(|error| format!("Failed to spawn walker thread: {error}"))?;
    Ok(WalkOrdered { rx })
}

trait Sink {
    fn file(&mut self, path: &str, modified: i64) -> Result<(), ()>;
    fn error(&mut self, error: WalkError) -> Result<(), ()>;
}

struct BatchSender {
    batch: WalkBatch,
    tx: mpsc::Sender<WalkBatch>,
}

impl BatchSender {
    fn new(tx: mpsc::Sender<WalkBatch>) -> Self {
        Self {
            batch: WalkBatch::default(),
            tx,
        }
    }

    fn maybe_flush(&mut self) -> Result<(), ()> {
        if self.batch.files.len() + self.batch.errors.len() >= BATCH_SIZE {
            self.flush()?;
        }
        Ok(())
    }

    fn flush(&mut self) -> Result<(), ()> {
        if self.batch.files.is_empty() && self.batch.errors.is_empty() {
            return Ok(());
        }
        let batch = std::mem::take(&mut self.batch);
        self.tx.blocking_send(batch).map_err(|_| ())
    }
}

impl Sink for BatchSender {
    fn file(&mut self, path: &str, modified: i64) -> Result<(), ()> {
        self.batch.files.push(path.to_owned());
        self.batch.modified.push(modified);
        self.maybe_flush()
    }

    fn error(&mut self, error: WalkError) -> Result<(), ()> {
        self.batch.errors.push(error);
        self.maybe_flush()
    }
}

#[derive(Debug)]
enum EntryKind {
    File { modified: i64 },
    Directory,
}

#[derive(Debug)]
struct Entry {
    name: Box<str>,
    kind: EntryKind,
}

impl Entry {
    fn sort_key(&self) -> impl Iterator<Item = u8> + '_ {
        self.sort_key_from(0)
    }

    fn sort_key_from(&self, start: usize) -> impl Iterator<Item = u8> + '_ {
        let separator = (matches!(self.kind, EntryKind::Directory) && !self.name.ends_with('/'))
            .then_some(b'/');
        self.name.as_bytes()[start..]
            .iter()
            .copied()
            .chain(separator)
    }
}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        let common = self.name.len().min(other.name.len());
        self.name.as_bytes()[..common]
            .cmp(&other.name.as_bytes()[..common])
            .then_with(|| self.sort_key_from(common).cmp(other.sort_key_from(common)))
    }
}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Entry {}

#[derive(Default)]
struct Listing {
    entries: Vec<Entry>,
    errors: Vec<WalkError>,
}

struct Level {
    directory: String,
    entries: vec::IntoIter<Entry>,
}

impl Level {
    fn peek_key(&self) -> Option<impl Iterator<Item = u8> + '_> {
        let entry = self.entries.as_slice().first()?;
        Some(self.directory.bytes().chain(entry.sort_key()))
    }
}

struct OrderedWalk {
    roots: Peekable<vec::IntoIter<Entry>>,
    stack: Vec<Level>,
    path: String,
}

impl OrderedWalk {
    fn next(&mut self) -> Option<EntryKind> {
        while self
            .stack
            .last()
            .is_some_and(|level| level.entries.len() == 0)
        {
            self.stack.pop();
        }

        let listed = self.stack.last().and_then(Level::peek_key);
        let order = self
            .roots
            .peek()
            .map(|root| listed.map(|listed| root.sort_key().cmp(listed)));
        match order {
            Some(None | Some(Ordering::Less)) => self.next_root(),
            Some(Some(Ordering::Equal)) => {
                self.roots.next();
                self.next_listed()
            }
            None | Some(Some(Ordering::Greater)) => self.next_listed(),
        }
    }

    fn next_root(&mut self) -> Option<EntryKind> {
        let root = self.roots.next()?;
        self.path.clear();
        self.path.push_str(&root.name);
        Some(root.kind)
    }

    fn next_listed(&mut self) -> Option<EntryKind> {
        let level = self.stack.last_mut()?;
        let entry = level.entries.next()?;
        self.path.clear();
        self.path.push_str(&level.directory);
        self.path.push_str(&entry.name);
        Some(entry.kind)
    }
}

fn emit(matcher: &Matcher, sink: &mut impl Sink) -> Result<(), ()> {
    let mut roots = Vec::new();
    for path in matcher.roots() {
        match read_root(matcher, path) {
            Ok(Some(root)) => roots.push(root),
            Ok(None) => {}
            Err(error) => sink.error(error)?,
        }
    }
    roots.sort_unstable();

    let mut walk = OrderedWalk {
        roots: roots.into_iter().peekable(),
        stack: Vec::new(),
        path: String::new(),
    };

    while let Some(kind) = walk.next() {
        match kind {
            EntryKind::File { modified } => sink.file(&walk.path, modified)?,
            EntryKind::Directory => {
                let directory = dir_path(&walk.path);
                let listing = read_directory(matcher, &directory);
                for error in listing.errors {
                    sink.error(error)?;
                }
                walk.stack.push(Level {
                    directory,
                    entries: listing.entries.into_iter(),
                });
            }
        }
    }
    Ok(())
}

fn dir_path(path: &str) -> String {
    if path.ends_with('/') {
        path.to_owned()
    } else {
        [path, "/"].concat()
    }
}

fn fs_path(directory: &str) -> &str {
    match directory.len() {
        1 => directory,
        len => &directory[..len - 1],
    }
}

fn read_root(matcher: &Matcher, path: &str) -> Result<Option<Entry>, WalkError> {
    let metadata = fs::metadata(path).map_err(|error| walk_error(path, &error))?;

    if metadata.is_file() {
        if !matcher.includes_root(path, Node::File) {
            return Ok(None);
        }
        let modified = metadata
            .modified()
            .map_err(|error| walk_error(path, &error))?;
        return Ok(Some(Entry {
            name: path.into(),
            kind: EntryKind::File {
                modified: epoch_millis(modified),
            },
        }));
    }

    Ok(
        (metadata.is_dir() && matcher.includes_root(path, Node::Directory)).then(|| Entry {
            name: path.into(),
            kind: EntryKind::Directory,
        }),
    )
}

fn read_directory(matcher: &Matcher, directory: &str) -> Listing {
    let mut listing = Listing::default();
    let target = fs_path(directory);
    match open(matcher, target) {
        Ok(Some(entries)) => {
            let mut path = directory.to_owned();
            for dir_entry in entries {
                let dir_entry = match dir_entry {
                    Ok(dir_entry) => dir_entry,
                    Err(error) => {
                        listing.errors.push(walk_error(target, &error));
                        continue;
                    }
                };
                path.truncate(directory.len());
                match read_entry(matcher, &mut path, &dir_entry) {
                    Ok(Some(entry)) => listing.entries.push(entry),
                    Ok(None) => {}
                    Err(error) => listing.errors.push(error),
                }
            }
        }
        Ok(None) => {}
        Err(error) => listing.errors.push(walk_error(target, &error)),
    }
    listing.entries.sort_unstable();
    listing.entries.dedup();
    listing
}

fn open(matcher: &Matcher, directory: &str) -> io::Result<Option<fs::ReadDir>> {
    if matcher.roots().contains(directory) {
        return fs::read_dir(directory).map(Some);
    }
    if !fs::symlink_metadata(directory)?.is_dir() {
        return Ok(None);
    }
    fs::read_dir(directory).map(Some)
}

fn read_entry(
    matcher: &Matcher,
    path: &mut String,
    dir_entry: &fs::DirEntry,
) -> Result<Option<Entry>, WalkError> {
    let file_name = dir_entry.file_name();
    if !matcher.includes_name(file_name.as_encoded_bytes()) {
        return Ok(None);
    }

    let lossy = file_name.to_string_lossy();
    path.push_str(&lossy);
    let file_type = dir_entry
        .file_type()
        .map_err(|error| walk_error(path, &error))?;

    let node = match (file_type.is_dir(), file_type.is_file()) {
        (true, _) => Node::Directory,
        (_, true) => Node::File,
        _ => return Ok(None),
    };
    if !matcher.includes_child(path, node) {
        return Ok(None);
    }

    let Some(name) = file_name.to_str() else {
        return Err(WalkError {
            path: Some(path.clone()),
            message: "Path is not valid UTF-8".to_owned(),
        });
    };

    if node == Node::Directory {
        return Ok(Some(Entry {
            name: name.into(),
            kind: EntryKind::Directory,
        }));
    }

    let modified = dir_entry
        .metadata()
        .and_then(|metadata| metadata.modified())
        .map_err(|error| walk_error(path, &error))?;
    Ok(Some(Entry {
        name: name.into(),
        kind: EntryKind::File {
            modified: epoch_millis(modified),
        },
    }))
}

fn walk_error(path: &str, error: &io::Error) -> WalkError {
    WalkError {
        path: Some(path.to_owned()),
        message: error.to_string(),
    }
}

pub fn epoch_millis(time: SystemTime) -> i64 {
    let (seconds, nanos) = match time.duration_since(UNIX_EPOCH) {
        Ok(after) => (after.as_secs() as f64, after.subsec_nanos()),
        Err(error) => match error.duration() {
            before if before.subsec_nanos() == 0 => (-(before.as_secs() as f64), 0),
            before => (
                -(before.as_secs() as f64) - 1.0,
                NANOS_PER_SECOND - before.subsec_nanos(),
            ),
        },
    };
    round_half_up(seconds * MILLIS_PER_SECOND + f64::from(nanos) / NANOS_PER_MILLI) as i64
}

fn round_half_up(value: f64) -> f64 {
    let ceil = value.ceil();
    if ceil - 0.5 > value { ceil - 1.0 } else { ceil }
}
