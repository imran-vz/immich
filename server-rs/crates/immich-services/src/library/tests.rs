use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

use chrono::{DateTime, Utc};
use futures::future::BoxFuture;
use immich_core::error::ApiResult;
use immich_db::repos::library::LibraryScanAsset;
use tokio::sync::mpsc;
use uuid::Uuid;

use super::diff::{AssetSource, DiffBatch, DiffSink, FileSource, WalkedFiles, diff_library};
use super::file_watch::{FileWatcher, WatchEvent, WatchOptions};
use super::matcher::{MatchOptions, Matcher};
use super::walk::{WalkOptions, walk_ordered};

fn matcher(
    paths: Option<&[&str]>,
    include_hidden: bool,
    patterns: &[&str],
    extensions: &[&str],
) -> Matcher {
    let result = Matcher::new(&MatchOptions {
        paths: paths.map(|paths| paths.iter().map(|path| (*path).to_owned()).collect()),
        include_hidden,
        exclusion_patterns: patterns
            .iter()
            .map(|pattern| (*pattern).to_owned())
            .collect(),
        extensions: extensions.iter().map(|ext| (*ext).to_owned()).collect(),
    });
    match result {
        Ok(matcher) => matcher,
        Err(error) => panic!("matcher failed: {error}"),
    }
}

fn excludes(pattern: &str, file: &str) -> bool {
    !matcher(None, true, &[pattern], &[]).includes(file)
}

#[test]
fn exclusion_patterns_match_like_walkrs() {
    let cases: &[(&str, &str, bool)] = &[
        ("**/Raw/**", "/foo/Raw/bar.jpg", true),
        ("**/Raw/**", "/foo/bar.jpg", false),
        ("**/abc/*.tif", "/foo/abc/scan.tif", true),
        ("**/abc/*.tif", "/foo/abc/sub/scan.tif", false),
        ("**/*.tif", "/foo/bar.tif", true),
        ("**/*.jp?", "/foo/bar.jpg", true),
        ("**/@eaDir/**", "/foo/@eaDir/thumb.jpg", true),
        ("**/._*", "/foo/._resource", true),
        ("/absolute/path/**", "/absolute/path/photo.jpg", true),
        ("/absolute/path/**", "/absolute/path/2020/photo.jpg", true),
        ("/absolute/path/**", "/other/path/photo.jpg", false),
        ("/path/*.*", "/path/photo.jpg", true),
        ("/path/*.*", "/path/2020/photo.jpg", false),
        ("**/x/**", "/foo/x/y/z.jpg", true),
        ("**/raw/**", "/foo/RAW/bar.jpg", true),
        ("**/*.ARW", "/foo/bar.arw", true),
        ("**/İstanbul/**", "/foo/istanbul/a.jpg", false),
        ("**/ΚΎΠΡΟΣ/**", "/foo/Κύπρος/a.jpg", true),
        ("**/κύπροσ/**", "/foo/ΚΎΠΡΟΣ/a.jpg", true),
        (r"**/a\y/**", "/foo/a/b.jpg", false),
        (r"**/a\k/**", "/foo/ak/b.jpg", true),
        ("**/{a,b}/**", "/foo/b/c.jpg", true),
        ("**/{a,b}/**", "/foo/c/c.jpg", false),
        ("**/[abc].jpg", "/foo/b.jpg", true),
        ("**/[abc].jpg", "/foo/d.jpg", false),
        ("**/Raw/**", "/foo/Raw", true),
        ("**/Raw/**/**", "/foo/Raw", true),
        ("**/{1..3}/**", "/a/2/b.jpg", true),
        ("**/{1..3}/**", "/a/4/b.jpg", false),
        ("**/{8..11}/**", "/a/10/b.jpg", true),
        ("**/{8..11}/**", "/a/1/b.jpg", false),
        ("**/{3..1}/**", "/a/2/b.jpg", true),
        ("**/{a..c}/**", "/x/B/b.jpg", true),
        ("**/{a..c}/**", "/x/d/b.jpg", false),
        ("**/{01..03}/**", "/a/02/b.jpg", false),
        ("**/{01..03}/**", "/a/{01..03}/b.jpg", true),
        ("**/{x,{1..2}}/**", "/a/2/b.jpg", true),
        ("**/*(1).jpg", "/a/IMG(1).jpg", true),
        ("**/*(1).jpg", "/a/IMG1.jpg", false),
        ("**/*(1).jpg", "/a/11.jpg", false),
        ("**/?(a)/**", "/foo/x(a)/b.jpg", true),
        ("**/?(a)/**", "/foo/a/b.jpg", false),
        ("**/!(x)/**", "/foo/!(x)/b.jpg", true),
        ("**/!(x)/**", "/foo/a/b.jpg", false),
        ("**/@(a)/**", "/foo/@(a)/b.jpg", true),
        ("**/@(a)/**", "/foo/a/b.jpg", false),
        ("**/+(a|b)/**", "/foo/+(a|b)/c.jpg", true),
        ("**/+(a|b)/**", "/foo/a/c.jpg", false),
        ("!**/a/**", "/foo/b/c.jpg", false),
        ("!**/a/**", "/foo/a/c.jpg", false),
    ];
    for (pattern, file, excluded) in cases {
        assert_eq!(excludes(pattern, file), *excluded, "{pattern} {file}");
    }
}

#[test]
fn literal_folder_names_are_excluded_literally() {
    for name in [
        "a@b",
        "#recycle",
        "$RECYCLE.BIN",
        "100%",
        "a^b",
        "rock & roll",
        "a=b",
        "my photos",
        "a,b",
        "(2020)",
        "a(b",
        "{x}",
        "{}",
        "a{b",
        "a}b",
        "a[b",
    ] {
        let pattern = format!("**/{name}/**");
        assert!(excludes(&pattern, &format!("/foo/{name}/a.jpg")), "{name}");
        assert!(!excludes(&pattern, "/foo/x/a.jpg"), "{name}");
    }
}

#[test]
fn rejects_oversized_brace_ranges_and_relative_paths() {
    for pattern in ["**/{1..1001}/**", "**/{0..5000}/**"] {
        let result = Matcher::new(&MatchOptions {
            exclusion_patterns: vec![pattern.to_owned()],
            ..MatchOptions::default()
        });
        assert!(result.is_err(), "{pattern}");
    }
    assert!(
        Matcher::new(&MatchOptions {
            exclusion_patterns: vec!["**/[[:alpha:]]/**".to_owned()],
            ..MatchOptions::default()
        })
        .is_ok()
    );
    for root in ["", "lib", "lib/a.jpg"] {
        let result = Matcher::new(&MatchOptions {
            paths: Some(vec!["/lib".to_owned(), root.to_owned()]),
            ..MatchOptions::default()
        });
        assert!(result.is_err_and(|error| error.contains(&format!("'{root}'"))));
    }
}

#[test]
fn matcher_paths_and_hidden_rules() {
    let lib = matcher(Some(&["/lib"]), false, &[], &[]);
    assert!(lib.includes("/lib/a.jpg"));
    assert!(!lib.includes("/library/a.jpg"));
    assert!(!lib.includes("/lib/.hidden/a.jpg"));
    assert!(!lib.includes("/lib/sub/.a.jpg"));
    for file in [
        "",
        "lib/a.jpg",
        "a.jpg",
        "/",
        "/lib/",
        "/lib//a.jpg",
        "/lib/./a.jpg",
        "/lib/x/../a.jpg",
        "/lib/a.jpg/",
    ] {
        assert!(!lib.includes(file), "{file}");
    }
    for root in ["/lib/", "/lib//", "/lib/sub/..", "/./lib"] {
        let normalized = matcher(Some(&[root]), false, &[], &[]);
        assert!(normalized.includes("/lib/a.jpg"));
        assert!(!normalized.includes("/other/a.jpg"));
    }
    assert!(!matcher(Some(&[]), false, &[], &[]).includes("/lib/a.jpg"));

    let hidden = matcher(Some(&["/lib"]), true, &[], &[]);
    assert!(hidden.includes("/lib/.hidden/a.jpg"));
    assert!(hidden.includes("/lib/sub/.a.jpg"));

    let hidden_root = matcher(Some(&["/home/.config/.lib"]), false, &[], &[]);
    assert!(hidden_root.includes("/home/.config/.lib/a.jpg"));
    assert!(!hidden_root.includes("/home/.config/.lib/.b.jpg"));

    let nested = matcher(Some(&["/lib", "/lib/.hidden"]), false, &[], &[]);
    assert!(nested.includes("/lib/.hidden/sub/b.jpg"));
    assert!(!nested.includes("/lib/.hidden/.x/b.jpg"));
    assert!(!nested.includes("/lib/.other/b.jpg"));

    let raw = matcher(Some(&["/lib"]), false, &["**/Raw"], &[]);
    assert!(!raw.includes("/lib/Raw/a.jpg"));
    assert!(!raw.includes("/lib/sub/raw/deep/a.jpg"));
    assert!(raw.includes("/lib/Rawr/a.jpg"));

    let raw_root = matcher(Some(&["/lib/Raw", "/lib/sub"]), false, &["**/Raw"], &[]);
    assert!(!raw_root.includes("/lib/Raw/a.jpg"));
    assert!(raw_root.includes("/lib/sub/a.jpg"));

    assert!(matcher(Some(&["/lib"]), false, &[], &[]).includes("/lib"));
    assert!(matcher(Some(&["/lib/.a.jpg"]), false, &[], &[]).includes("/lib/.a.jpg"));
    assert!(!matcher(Some(&["/lib/a.jpg"]), false, &[], &[".png"]).includes("/lib/a.jpg"));

    let extensions = matcher(Some(&["/lib"]), false, &[], &[".jpg"]);
    assert!(extensions.includes("/lib/a.JPG"));
    assert!(!extensions.includes("/lib/a.png"));
    assert!(!extensions.includes("/lib/jpg"));

    let everywhere = matcher(None, false, &["**/Raw"], &[]);
    assert!(everywhere.includes("/home/user/a.jpg"));
    assert!(!everywhere.includes("/home/.config/a.jpg"));
    assert!(!everywhere.includes("/Raw/user/a.jpg"));
}

struct TempDir(std::path::PathBuf);

impl TempDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("immich-library-test-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&path).expect("test step failed");
        Self(std::fs::canonicalize(&path).expect("test step failed"))
    }

    fn path(&self, relative: &str) -> String {
        format!("{}/{relative}", self.0.display())
    }

    fn file(&self, relative: &str) -> String {
        let path = self.path(relative);
        std::fs::create_dir_all(Path::new(&path).parent().expect("test step failed"))
            .expect("test step failed");
        std::fs::write(&path, b"x").expect("test step failed");
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn list_files(root: &str) -> BTreeSet<String> {
    let mut files = BTreeSet::new();
    let mut stack = vec![root.trim_end_matches('/').to_owned()];
    while let Some(directory) = stack.pop() {
        for entry in std::fs::read_dir(&directory)
            .expect("test step failed")
            .flatten()
        {
            let path = format!(
                "{directory}/{}",
                entry.file_name().to_str().expect("test step failed")
            );
            let file_type = entry.file_type().expect("test step failed");
            if file_type.is_dir() {
                stack.push(path);
            } else if file_type.is_file() {
                files.insert(path);
            }
        }
    }
    files
}

async fn walk_all(options: WalkOptions) -> Vec<String> {
    let mut walk = walk_ordered(options).expect("test step failed");
    let mut files = Vec::new();
    while let Some(batch) = walk.next().await {
        files.extend(batch.files);
    }
    files
}

#[tokio::test]
async fn ordered_walk_sorts_by_bytes_and_skips_links_hidden_and_excluded() {
    let dir = TempDir::new();
    for file in [
        "lib/b-c.jpg",
        "lib/b/x.jpg",
        "lib/b0.jpg",
        "lib/B.JPG",
        "lib/.hidden/a.jpg",
        "lib/.a.jpg",
        "lib/@eaDir/a.jpg",
        "lib/notes.txt",
        "lib/sub/deep/clip.mp4",
        "lib/sub/a.xmp",
        "lib/Κύπρος/a.heic",
    ] {
        dir.file(file);
    }
    std::os::unix::fs::symlink(dir.path("lib/b0.jpg"), dir.path("lib/link.jpg"))
        .expect("test step failed");
    std::os::unix::fs::symlink(dir.path("lib/sub"), dir.path("lib/linkdir"))
        .expect("test step failed");

    let files = walk_all(WalkOptions {
        paths: vec![dir.path("lib"), dir.path("lib/sub")],
        include_hidden: false,
        exclusion_patterns: vec!["**/@eaDir/**".to_owned()],
        extensions: immich_core::mime_types::get_supported_file_extensions(),
    })
    .await;

    let expected: Vec<String> = [
        "lib/B.JPG",
        "lib/b-c.jpg",
        "lib/b/x.jpg",
        "lib/b0.jpg",
        "lib/sub/deep/clip.mp4",
        "lib/Κύπρος/a.heic",
    ]
    .iter()
    .map(|file| dir.path(file))
    .collect();
    assert_eq!(files, expected);
    let mut sorted = files.clone();
    sorted.sort();
    assert_eq!(files, sorted);
}

#[tokio::test]
async fn ordered_walk_agrees_with_matcher() {
    let dir = TempDir::new();
    let names = [
        "a",
        "B",
        "Raw",
        "raw",
        "@eaDir",
        ".hidden",
        "1",
        "10",
        "Κύπρος",
        "{x}",
        "a,b",
    ];
    let files = [
        "IMG_1.jpg",
        "b.JPG",
        "._x.jpg",
        ".x.png",
        "photo (1).tif",
        "Raw.arw",
        "c.txt",
    ];
    let mut seed: u32 = 7;
    let mut next = |max: usize| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed as usize) % max
    };
    for _ in 0..150 {
        let depth = 1 + next(3);
        let mut parts = vec![["lib", "library", "other"][next(3)].to_owned()];
        for _ in 0..depth {
            parts.push(names[next(names.len())].to_owned());
        }
        parts.push(files[next(files.len())].to_owned());
        dir.file(&parts.join("/"));
    }
    let created = list_files(&dir.path(""));
    let option_sets = [
        (vec![dir.path("")], false, vec![], vec![]),
        (
            vec![dir.path("lib"), dir.path("library")],
            true,
            vec![],
            vec![],
        ),
        (
            vec![dir.path("lib"), dir.path("lib/.hidden"), dir.path("other")],
            false,
            vec![
                "**/Raw".to_owned(),
                "**/@eaDir/**".to_owned(),
                "**/*.tif".to_owned(),
                "**/._*".to_owned(),
            ],
            vec![".jpg".to_owned(), ".arw".to_owned()],
        ),
        (
            vec![dir.path(""), dir.path("other/a")],
            false,
            vec![
                "**/{1..3}/**".to_owned(),
                "**/ΚΎΠΡΟΣ/**".to_owned(),
                "**/{x}/**".to_owned(),
            ],
            vec![],
        ),
    ];
    for (paths, include_hidden, patterns, extensions) in option_sets {
        let walked = walk_all(WalkOptions {
            paths: paths.clone(),
            include_hidden,
            exclusion_patterns: patterns.clone(),
            extensions: extensions.clone(),
        })
        .await;
        let sut = Matcher::new(&MatchOptions {
            paths: Some(paths),
            include_hidden,
            exclusion_patterns: patterns,
            extensions,
        })
        .expect("test step failed");
        let matched: BTreeSet<String> = created
            .iter()
            .filter(|file| sut.includes(file))
            .cloned()
            .collect();
        let walked_set: BTreeSet<String> = walked.iter().cloned().collect();
        assert_eq!(walked_set.len(), walked.len());
        let only_walked: Vec<&String> = walked_set.difference(&matched).collect();
        let only_matched: Vec<&String> = matched.difference(&walked_set).collect();
        assert!(only_walked.is_empty(), "only walked: {only_walked:?}");
        assert!(only_matched.is_empty(), "only matched: {only_matched:?}");
        assert!(!walked.is_empty());
    }
}

struct VecFiles(Vec<WalkedFiles>);

impl FileSource for VecFiles {
    fn next_files(&mut self) -> BoxFuture<'_, ApiResult<Option<WalkedFiles>>> {
        Box::pin(async move { Ok((!self.0.is_empty()).then(|| self.0.remove(0))) })
    }
}

struct VecAssets(Vec<Vec<LibraryScanAsset>>);

impl AssetSource for VecAssets {
    fn next_assets(&mut self) -> BoxFuture<'_, ApiResult<Vec<LibraryScanAsset>>> {
        Box::pin(async move {
            Ok(if self.0.is_empty() {
                Vec::new()
            } else {
                self.0.remove(0)
            })
        })
    }
}

#[derive(Default)]
struct Collect(Vec<DiffBatch>);

impl DiffSink for Collect {
    fn handle(&mut self, batch: DiffBatch) -> BoxFuture<'_, ApiResult<()>> {
        self.0.push(batch);
        Box::pin(async { Ok(()) })
    }
}

fn asset(n: u128, path: &str, offline: bool, status: &str, modified: i64) -> LibraryScanAsset {
    LibraryScanAsset {
        id: Uuid::from_u128(n),
        original_path: path.to_owned(),
        is_offline: offline,
        status: status.to_owned(),
        file_modified_at: DateTime::<Utc>::from_timestamp_millis(modified)
            .expect("test step failed"),
    }
}

fn walked(files: &[(&str, i64)]) -> WalkedFiles {
    WalkedFiles {
        files: files.iter().map(|(file, _)| (*file).to_owned()).collect(),
        modified: files.iter().map(|(_, modified)| *modified).collect(),
    }
}

#[tokio::test]
async fn diff_classifies_changes() {
    let mut files = VecFiles(vec![
        walked(&[("/l/a.jpg", 1), ("/l/b.jpg", 2)]),
        walked(&[("/l/c.jpg", 3), ("/l/e.jpg", 5), ("/l/g.jpg", 7)]),
    ]);
    let mut assets = VecAssets(vec![
        vec![
            asset(1, "/l/a.jpg", false, "active", 1),
            asset(2, "/l/b.jpg", false, "active", 9),
            asset(3, "/l/bb.jpg", false, "active", 1),
        ],
        vec![
            asset(4, "/l/c.jpg", true, "trashed", 3),
            asset(5, "/l/d.jpg", true, "active", 3),
            asset(6, "/l/e.jpg", true, "deleted", 5),
            asset(7, "/l/z.jpg", false, "active", 3),
        ],
    ]);
    let mut sink = Collect::default();
    diff_library(&mut files, &mut assets, &mut sink, 10_000)
        .await
        .expect("test step failed");
    assert_eq!(
        sink.0,
        vec![
            DiffBatch::Import(vec!["/l/g.jpg".to_owned()]),
            DiffBatch::Offline(vec![Uuid::from_u128(3), Uuid::from_u128(7)]),
            DiffBatch::Online(vec![Uuid::from_u128(4)]),
            DiffBatch::Refresh(vec![Uuid::from_u128(2)]),
        ]
    );
}

#[tokio::test]
async fn diff_flushes_full_batches_and_rejects_unsorted_input() {
    let mut files = VecFiles(vec![walked(&[("/a", 0), ("/b", 0), ("/c", 0)])]);
    let mut assets = VecAssets(vec![]);
    let mut sink = Collect::default();
    diff_library(&mut files, &mut assets, &mut sink, 2)
        .await
        .expect("test step failed");
    assert_eq!(
        sink.0,
        vec![
            DiffBatch::Import(vec!["/a".to_owned(), "/b".to_owned()]),
            DiffBatch::Import(vec!["/c".to_owned()]),
        ]
    );

    let mut files = VecFiles(vec![walked(&[("/b", 0)]), walked(&[("/a", 0)])]);
    let mut assets = VecAssets(vec![]);
    let mut sink = Collect::default();
    let error = diff_library(&mut files, &mut assets, &mut sink, 10).await;
    assert!(error.is_err());
}

async fn next_event(receiver: &mut mpsc::UnboundedReceiver<WatchEvent>) -> Option<WatchEvent> {
    tokio::time::timeout(Duration::from_secs(10), receiver.recv())
        .await
        .ok()
        .flatten()
}

#[tokio::test]
async fn file_watcher_reports_add_change_and_unlink_after_writes_settle() {
    let dir = TempDir::new();
    let existing = dir.file("lib/existing.jpg");
    let album = dir.file("lib/album/one.jpg");
    dir.file("lib/@eaDir/ignored.jpg");
    let (sender, mut receiver) = mpsc::unbounded_channel();
    let watcher = FileWatcher::start(
        &[dir.path("lib")],
        WatchOptions {
            ignored: vec!["**/@eaDir/**".to_owned()],
            stability_threshold: Duration::from_millis(300),
            poll_interval: Duration::from_millis(100),
        },
        sender,
    )
    .await
    .expect("test step failed");

    tokio::time::sleep(Duration::from_millis(200)).await;
    let added = dir.file("lib/sub/new.jpg");
    dir.file("lib/@eaDir/other.jpg");
    assert_eq!(
        next_event(&mut receiver).await,
        Some(WatchEvent::Add(added.clone()))
    );

    std::fs::write(&existing, b"changed").expect("test step failed");
    assert_eq!(
        next_event(&mut receiver).await,
        Some(WatchEvent::Change(existing.clone()))
    );

    std::fs::remove_file(&added).expect("test step failed");
    assert_eq!(
        next_event(&mut receiver).await,
        Some(WatchEvent::Unlink(added))
    );

    std::fs::rename(dir.path("lib/album"), dir.path("outside")).expect("test step failed");
    assert_eq!(
        next_event(&mut receiver).await,
        Some(WatchEvent::Unlink(album))
    );

    std::fs::create_dir_all(dir.path("incoming")).expect("test step failed");
    std::fs::write(dir.path("incoming/two.jpg"), b"x").expect("test step failed");
    std::fs::rename(dir.path("incoming"), dir.path("lib/incoming")).expect("test step failed");
    assert_eq!(
        next_event(&mut receiver).await,
        Some(WatchEvent::Add(dir.path("lib/incoming/two.jpg")))
    );

    watcher.close().await;
}
