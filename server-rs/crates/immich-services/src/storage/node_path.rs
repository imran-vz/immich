fn normalize_segments(path: &str, allow_above_root: bool) -> String {
    let mut stack: Vec<&str> = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                if stack.last().is_some_and(|last| *last != "..") {
                    stack.pop();
                } else if allow_above_root {
                    stack.push("..");
                }
            }
            other => stack.push(other),
        }
    }
    stack.join("/")
}

pub fn normalize(path: &str) -> String {
    if path.is_empty() {
        return ".".to_owned();
    }
    let is_absolute = path.starts_with('/');
    let trailing_separator = path.ends_with('/');
    let mut normalized = normalize_segments(path, !is_absolute);
    if normalized.is_empty() {
        if is_absolute {
            return "/".to_owned();
        }
        return if trailing_separator { "./" } else { "." }.to_owned();
    }
    if trailing_separator {
        normalized.push('/');
    }
    if is_absolute {
        format!("/{normalized}")
    } else {
        normalized
    }
}

pub fn join<I, S>(parts: I) -> String
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut joined = String::new();
    for part in parts {
        let part = part.as_ref();
        if part.is_empty() {
            continue;
        }
        if !joined.is_empty() {
            joined.push('/');
        }
        joined.push_str(part);
    }
    if joined.is_empty() {
        return ".".to_owned();
    }
    normalize(&joined)
}

pub fn resolve_from(cwd: &str, parts: &[&str]) -> String {
    let mut resolved = String::new();
    let mut absolute = false;
    for part in parts.iter().rev().chain(std::iter::once(&cwd)) {
        if absolute {
            break;
        }
        if part.is_empty() {
            continue;
        }
        resolved = if resolved.is_empty() {
            (*part).to_owned()
        } else {
            format!("{part}/{resolved}")
        };
        absolute = part.starts_with('/');
    }
    let normalized = normalize_segments(&resolved, !absolute);
    if absolute {
        format!("/{normalized}")
    } else if normalized.is_empty() {
        ".".to_owned()
    } else {
        normalized
    }
}

pub fn resolve(parts: &[&str]) -> String {
    let cwd = std::env::current_dir()
        .map(|dir| dir.to_string_lossy().into_owned())
        .unwrap_or_else(|_| "/".to_owned());
    resolve_from(&cwd, parts)
}

pub fn relative(from: &str, to: &str) -> String {
    if from == to {
        return String::new();
    }
    let from = resolve(&[from]);
    let to = resolve(&[to]);
    relative_resolved(&from, &to)
}

fn relative_resolved(from: &str, to: &str) -> String {
    if from == to {
        return String::new();
    }
    let from_bytes = from.as_bytes();
    let to_bytes = to.as_bytes();
    let from_start = 1usize;
    let from_end = from_bytes.len();
    let from_len = from_end.saturating_sub(from_start);
    let to_start = 1usize;
    let to_len = to_bytes.len().saturating_sub(to_start);
    let length = from_len.min(to_len);
    let mut last_common_sep: isize = -1;
    let mut index = 0usize;
    while index < length {
        let from_code = from_bytes[from_start + index];
        if from_code != to_bytes[to_start + index] {
            break;
        }
        if from_code == b'/' {
            last_common_sep = index as isize;
        }
        index += 1;
    }
    if index == length {
        if to_len > length {
            if to_bytes[to_start + index] == b'/' {
                return to[to_start + index + 1..].to_owned();
            }
            if index == 0 {
                return to[to_start + index..].to_owned();
            }
        } else if from_len > length {
            if from_bytes[from_start + index] == b'/' {
                last_common_sep = index as isize;
            } else if index == 0 {
                last_common_sep = 0;
            }
        }
    }
    let mut out = String::new();
    let begin = (from_start as isize + last_common_sep + 1) as usize;
    let separators = from_bytes
        .get(begin..)
        .unwrap_or_default()
        .iter()
        .filter(|byte| **byte == b'/')
        .count();
    for _ in 0..=separators {
        out.push_str(if out.is_empty() { ".." } else { "/.." });
    }
    let tail_start = (to_start as isize + last_common_sep) as usize;
    format!("{out}{}", &to[tail_start.min(to.len())..])
}

pub fn dirname(path: &str) -> String {
    let bytes = path.as_bytes();
    if bytes.is_empty() {
        return ".".to_owned();
    }
    let has_root = bytes[0] == b'/';
    let mut end: Option<usize> = None;
    let mut matched_slash = true;
    for index in (1..bytes.len()).rev() {
        if bytes[index] == b'/' {
            if !matched_slash {
                end = Some(index);
                break;
            }
        } else {
            matched_slash = false;
        }
    }
    match end {
        None => if has_root { "/" } else { "." }.to_owned(),
        Some(1) if has_root => "//".to_owned(),
        Some(end) => path[..end].to_owned(),
    }
}

pub fn basename(path: &str) -> &str {
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return "";
    }
    match trimmed.rfind('/') {
        Some(index) => &trimmed[index + 1..],
        None => trimmed,
    }
}

pub fn basename_without(path: &str, ext: &str) -> String {
    if path == ext {
        return String::new();
    }
    let base = basename(path);
    if !ext.is_empty()
        && base != ext
        && let Some(stripped) = base.strip_suffix(ext)
    {
        return stripped.to_owned();
    }
    base.to_owned()
}

pub fn extname(path: &str) -> &str {
    let bytes = path.as_bytes();
    let mut start_dot: Option<usize> = None;
    let mut start_part = 0usize;
    let mut end: Option<usize> = None;
    let mut matched_slash = true;
    let mut pre_dot_state = 0i8;
    for index in (0..bytes.len()).rev() {
        let byte = bytes[index];
        if byte == b'/' {
            if !matched_slash {
                start_part = index + 1;
                break;
            }
            continue;
        }
        if end.is_none() {
            matched_slash = false;
            end = Some(index + 1);
        }
        if byte == b'.' {
            if start_dot.is_none() {
                start_dot = Some(index);
            } else if pre_dot_state != 1 {
                pre_dot_state = 1;
            }
        } else if start_dot.is_some() {
            pre_dot_state = -1;
        }
    }
    match (start_dot, end) {
        (Some(dot), Some(end))
            if pre_dot_state != 0
                && !(pre_dot_state == 1 && dot + 1 == end && dot == start_part + 1) =>
        {
            &path[dot..end]
        }
        _ => "",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedPath {
    pub dir: String,
    pub base: String,
    pub ext: String,
    pub name: String,
}

pub fn parse(path: &str) -> ParsedPath {
    let base = basename(path).to_owned();
    let ext = extname(&base).to_owned();
    let name = base[..base.len() - ext.len()].to_owned();
    let dir = if path.contains('/') {
        dirname(path)
    } else {
        String::new()
    };
    ParsedPath {
        dir,
        base,
        ext,
        name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_matches_node() {
        assert_eq!(join(["/data", "thumbs", "u"]), "/data/thumbs/u");
        assert_eq!(join(["/data/", "/thumbs//", "u/"]), "/data/thumbs/u/");
        assert_eq!(join(["upload", "../x"]), "x");
        assert_eq!(join(["..", "a"]), "../a");
        assert_eq!(join(["/", ".."]), "/");
        assert_eq!(join(["", ""]), ".");
        assert_eq!(join(["a", "."]), "a");
    }

    #[test]
    fn resolve_matches_node() {
        assert_eq!(resolve_from("/cwd", &["a/b", "../c"]), "/cwd/a/c");
        assert_eq!(resolve_from("/cwd", &["/x/", "y/"]), "/x/y");
        assert_eq!(resolve_from("/cwd", &["/"]), "/");
    }

    #[test]
    fn relative_matches_node() {
        assert_eq!(
            relative_resolved("/data/library/admin", "/data/library/admin/2022/x"),
            "2022/x"
        );
        assert_eq!(
            relative_resolved("/data/library/admin", "/data/library/admin"),
            ""
        );
        assert_eq!(
            relative_resolved("/data/library/admin", "/data/library"),
            ".."
        );
        assert_eq!(
            relative_resolved("/data/library/admin", "/data/library/adminx/y"),
            "../adminx/y"
        );
        assert_eq!(
            relative_resolved("/data/library/admin", "/etc"),
            "../../../etc"
        );
        assert_eq!(relative_resolved("/", "/a"), "a");
        assert_eq!(relative_resolved("/a", "/"), "..");
    }

    #[test]
    fn dirname_ext_match_node() {
        assert_eq!(dirname("/a/b/c.jpg"), "/a/b");
        assert_eq!(dirname("/a"), "/");
        assert_eq!(dirname("a"), ".");
        assert_eq!(dirname("//a"), "//");
        assert_eq!(dirname("a/b/"), "a");
        assert_eq!(extname("a.b.jpg"), ".jpg");
        assert_eq!(extname(".hidden"), "");
        assert_eq!(extname("a."), ".");
        assert_eq!(extname("..."), ".");
        assert_eq!(extname("/x.y/z"), "");
        assert_eq!(extname("file.JPG/"), ".JPG");
        assert_eq!(parse("/a/IMG_1.HEIC").name, "IMG_1");
        assert_eq!(parse("IMG.x.jpg").name, "IMG.x");
    }
}
