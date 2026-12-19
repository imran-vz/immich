use std::cmp::Ordering;

fn primary_weight(c: char) -> u32 {
    match c {
        '_' => 1,
        '-' => 2,
        ',' => 3,
        ';' => 4,
        ':' => 5,
        '!' => 6,
        '?' => 7,
        '.' => 8,
        '0'..='9' => 100 + u32::from(c) - u32::from('0'),
        'a'..='z' => 200 + u32::from(c) - u32::from('a'),
        'A'..='Z' => 200 + u32::from(c) - u32::from('A'),
        other => 1000 + u32::from(other),
    }
}

pub fn locale_compare(a: &str, b: &str) -> Ordering {
    let primary = a
        .chars()
        .map(primary_weight)
        .cmp(b.chars().map(primary_weight));
    if primary != Ordering::Equal {
        return primary;
    }
    a.chars()
        .map(|c| c.is_ascii_uppercase())
        .cmp(b.chars().map(|c| c.is_ascii_uppercase()))
}

fn compare_backups(a: &str, b: &str) -> i32 {
    if a.starts_with("uploaded-") == b.starts_with("uploaded-") {
        match locale_compare(a, b) {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        }
    } else {
        1
    }
}

fn count_and_make_run<T, F: Fn(&T, &T) -> i32>(
    items: &mut [T],
    low_arg: usize,
    high: usize,
    compare: &F,
) -> usize {
    let low = low_arg + 1;
    if low == high {
        return 1;
    }
    let mut run_length = 2;
    let is_descending = compare(&items[low], &items[low - 1]) < 0;
    let mut previous = low;
    for index in low + 1..high {
        let order = compare(&items[index], &items[previous]);
        if is_descending {
            if order >= 0 {
                break;
            }
        } else if order < 0 {
            break;
        }
        previous = index;
        run_length += 1;
    }
    if is_descending {
        items[low_arg..low_arg + run_length].reverse();
    }
    run_length
}

fn binary_insertion_sort<T, F: Fn(&T, &T) -> i32>(
    items: &mut [T],
    low: usize,
    start_arg: usize,
    high: usize,
    compare: &F,
) {
    let mut start = if low == start_arg {
        start_arg + 1
    } else {
        start_arg
    };
    while start < high {
        let mut left = low;
        let mut right = start;
        while left < right {
            let mid = left + ((right - left) >> 1);
            if compare(&items[start], &items[mid]) < 0 {
                right = mid;
            } else {
                left = mid + 1;
            }
        }
        items[left..=start].rotate_right(1);
        start += 1;
    }
}

fn min_run_length(mut n: usize) -> usize {
    let mut r = 0;
    while n >= 64 {
        r |= n & 1;
        n >>= 1;
    }
    n + r
}

fn merge<T: Clone, F: Fn(&T, &T) -> i32>(items: &mut [T], mid: usize, compare: &F) {
    let left: Vec<T> = items[..mid].to_vec();
    let right: Vec<T> = items[mid..].to_vec();
    let (mut i, mut j) = (0, 0);
    for slot in items.iter_mut() {
        let take_right = j < right.len() && (i >= left.len() || compare(&right[j], &left[i]) < 0);
        if take_right {
            *slot = right[j].clone();
            j += 1;
        } else {
            *slot = left[i].clone();
            i += 1;
        }
    }
}

pub fn v8_sort<T: Clone, F: Fn(&T, &T) -> i32>(items: &mut [T], compare: F) {
    let length = items.len();
    if length < 2 {
        return;
    }
    let min_run = min_run_length(length);
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut low = 0;
    let mut remaining = length;
    while remaining != 0 {
        let mut run = count_and_make_run(items, low, low + remaining, &compare);
        if run < min_run {
            let forced = min_run.min(remaining);
            binary_insertion_sort(items, low, low + run, low + forced, &compare);
            run = forced;
        }
        runs.push((low, run));
        low += run;
        remaining -= run;
    }
    while runs.len() > 1 {
        let mut merged = Vec::with_capacity(runs.len().div_ceil(2));
        for pair in runs.chunks(2) {
            match pair {
                [(start, first), (_, second)] => {
                    merge(&mut items[*start..start + first + second], *first, &compare);
                    merged.push((*start, first + second));
                }
                [single] => merged.push(*single),
                _ => {}
            }
        }
        runs = merged;
    }
}

pub fn sort_backups_for_listing(files: &mut [String]) {
    v8_sort(files, |a, b| compare_backups(a, b));
    files.reverse();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listing(input: &[&str]) -> Vec<String> {
        let mut files: Vec<String> = input.iter().map(|value| (*value).to_owned()).collect();
        sort_backups_for_listing(&mut files);
        files
    }

    #[test]
    fn collates_like_icu_root() {
        assert_eq!(locale_compare("a-b", "ab"), Ordering::Less);
        assert_eq!(locale_compare("a_b", "a-b"), Ordering::Less);
        assert_eq!(locale_compare("a.b", "a-b"), Ordering::Greater);
        assert_eq!(locale_compare("a1", "aa"), Ordering::Less);
        assert_eq!(locale_compare("B", "a"), Ordering::Greater);
        assert_eq!(locale_compare("a", "A"), Ordering::Less);
        assert_eq!(locale_compare("Ab", "aC"), Ordering::Less);
    }

    #[test]
    fn sorts_like_node_to_sorted() {
        assert_eq!(
            listing(&[
                "immich-db-backup-20260101T000000-v2.5.0-pg19.0.sql.gz",
                "immich-db-backup-20260102T000000-v2.5.0-pg19.0.sql.gz",
                "uploaded-a.sql",
            ]),
            vec![
                "uploaded-a.sql",
                "immich-db-backup-20260102T000000-v2.5.0-pg19.0.sql.gz",
                "immich-db-backup-20260101T000000-v2.5.0-pg19.0.sql.gz",
            ]
        );
        assert_eq!(
            listing(&["b.sql", "uploaded-a.sql", "uploaded-c.sql", "a.sql"]),
            vec!["a.sql", "uploaded-c.sql", "uploaded-a.sql", "b.sql"]
        );
        assert_eq!(
            listing(&["a.sql", "b.sql", "uploaded-a.sql", "uploaded-c.sql"]),
            vec!["uploaded-c.sql", "uploaded-a.sql", "b.sql", "a.sql"]
        );
    }

    #[test]
    fn handles_long_inputs() {
        let mut values: Vec<u32> = (0..200).rev().collect();
        v8_sort(&mut values, |a, b| match a.cmp(b) {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        });
        assert_eq!(values, (0..200).collect::<Vec<_>>());
    }
}
