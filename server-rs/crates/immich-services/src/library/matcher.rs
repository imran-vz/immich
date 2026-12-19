use std::collections::BTreeSet;
use std::path::Path;

use globset::{Candidate, GlobSet, GlobSetBuilder};

use super::pattern;

pub const ROOT: &str = "/";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Node {
    File,
    Directory,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MatchOptions {
    pub paths: Option<Vec<String>>,
    pub include_hidden: bool,
    pub exclusion_patterns: Vec<String>,
    pub extensions: Vec<String>,
}

#[derive(Debug, Clone)]
struct EntryFilter {
    exclusion_set: GlobSet,
    pruning_set: GlobSet,
    extensions: Vec<String>,
}

impl EntryFilter {
    fn new(exclusion_patterns: &[String], extensions: &[String]) -> Result<Self, String> {
        let directory_patterns = exclusion_patterns
            .iter()
            .filter_map(|pattern| directory_pattern(pattern).map(String::from));
        let pruning_patterns: Vec<String> = exclusion_patterns
            .iter()
            .cloned()
            .chain(directory_patterns)
            .collect();
        let mut extensions: Vec<String> = extensions
            .iter()
            .map(|ext| ext.strip_prefix('.').unwrap_or(ext).to_lowercase())
            .collect();
        extensions.sort();
        extensions.dedup();
        Ok(Self {
            exclusion_set: build_set(exclusion_patterns)?,
            pruning_set: build_set(&pruning_patterns)?,
            extensions,
        })
    }

    fn skips_root(&self, path: &str) -> bool {
        self.exclusion_set
            .is_match_candidate(&Candidate::new(Path::new(
                pattern::fold_case(path).as_ref(),
            )))
    }

    fn skips_directory(&self, path: &str) -> bool {
        self.pruning_set
            .is_match_candidate(&Candidate::new(Path::new(
                pattern::fold_case(path).as_ref(),
            )))
    }

    fn includes_file(&self, path: &str) -> bool {
        self.extension_matches(path) && !self.skips_directory(path)
    }

    fn extension_matches(&self, path: &str) -> bool {
        if self.extensions.is_empty() {
            return true;
        }
        let Some(extension) = Path::new(path).extension().and_then(|ext| ext.to_str()) else {
            return false;
        };
        if extension.len() > 16 {
            return false;
        }
        let lowered = extension.to_ascii_lowercase();
        self.extensions
            .binary_search_by(|candidate| candidate.as_str().cmp(lowered.as_str()))
            .is_ok()
    }
}

fn directory_pattern(pattern: &str) -> Option<&str> {
    let directory = pattern.strip_suffix("/**")?;
    Some(directory_pattern(directory).unwrap_or(directory))
}

fn build_set(patterns: &[String]) -> Result<GlobSet, String> {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        builder.add(pattern::compile(pattern)?);
    }
    builder
        .build()
        .map_err(|error| format!("Failed to build exclusion patterns: {error}"))
}

#[derive(Debug, Clone)]
pub struct Matcher {
    paths: BTreeSet<String>,
    filter: EntryFilter,
    include_hidden: bool,
}

impl Matcher {
    pub fn new(options: &MatchOptions) -> Result<Self, String> {
        let paths = match &options.paths {
            Some(paths) => absolute_paths(paths)?,
            None => BTreeSet::from([ROOT.to_owned()]),
        };
        Ok(Self {
            paths,
            filter: EntryFilter::new(&options.exclusion_patterns, &options.extensions)?,
            include_hidden: options.include_hidden,
        })
    }

    pub fn roots(&self) -> &BTreeSet<String> {
        &self.paths
    }

    pub fn includes(&self, path: &str) -> bool {
        if !is_normalized(path) {
            return false;
        }

        let mut current = path;
        let mut node = Node::File;
        loop {
            if self.paths.contains(current) && self.includes_root(current, node) {
                return true;
            }
            let Some((parent, name)) = current.rsplit_once('/') else {
                return false;
            };
            if name.is_empty()
                || !self.includes_name(name.as_bytes())
                || !self.includes_child(current, node)
            {
                return false;
            }
            current = if parent.is_empty() { ROOT } else { parent };
            node = Node::Directory;
        }
    }

    pub fn includes_root(&self, path: &str, node: Node) -> bool {
        match node {
            Node::File => self.filter.includes_file(path),
            Node::Directory => !self.filter.skips_root(path),
        }
    }

    pub fn includes_name(&self, name: &[u8]) -> bool {
        self.include_hidden || !name.starts_with(b".")
    }

    pub fn includes_child(&self, path: &str, node: Node) -> bool {
        match node {
            Node::File => self.filter.includes_file(path),
            Node::Directory => !self.filter.skips_directory(path),
        }
    }
}

fn absolute_paths(paths: &[String]) -> Result<BTreeSet<String>, String> {
    paths
        .iter()
        .map(|path| {
            if path.starts_with('/') {
                Ok(normalize(path))
            } else {
                Err(format!("Path must be absolute: '{path}'"))
            }
        })
        .collect()
}

pub fn normalize(path: &str) -> String {
    let mut components: Vec<&str> = Vec::new();
    for component in path.split('/') {
        match component {
            "" | "." => {}
            ".." => {
                components.pop();
            }
            component => components.push(component),
        }
    }
    format!("/{}", components.join("/"))
}

fn is_normalized(path: &str) -> bool {
    path.strip_prefix('/').is_some_and(|relative| {
        relative
            .split('/')
            .all(|name| !matches!(name, "" | "." | ".."))
    })
}
