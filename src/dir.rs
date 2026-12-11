//! The images next to an opened one, in natural order.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

pub const EXTENSIONS: [&str; 7] = ["png", "jpg", "jpeg", "webp", "gif", "bmp", "svg"];

/// The supported images in `path`'s directory, `path` included, in natural order.
pub fn images_beside(path: &Path) -> Vec<PathBuf> {
    let dir = path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|p| p.is_file() && is_image(p))
        .collect();
    if !files.iter().any(|f| f.file_name() == path.file_name()) {
        files.push(path.to_path_buf());
    }
    files.sort_by(|a, b| natural_cmp(&name(a), &name(b)));
    files
}

fn is_image(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| EXTENSIONS.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

fn name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Case-insensitive, with runs of digits compared as numbers: `img2` before `img10`.
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (la, lb) = (a.to_lowercase(), b.to_lowercase());
    let (mut x, mut y) = (la.chars().peekable(), lb.chars().peekable());
    while let (Some(&p), Some(&q)) = (x.peek(), y.peek()) {
        let order = if p.is_ascii_digit() && q.is_ascii_digit() {
            let (n, m) = (digits(&mut x), digits(&mut y));
            let (n, m) = (n.trim_start_matches('0'), m.trim_start_matches('0'));
            n.len().cmp(&m.len()).then_with(|| n.cmp(m))
        } else {
            x.next();
            y.next();
            p.cmp(&q)
        };
        if order != Ordering::Equal {
            return order;
        }
    }
    // One is a prefix of the other, or they match; the original text decides, so the order is total
    x.count().cmp(&y.count()).then_with(|| a.cmp(b))
}

fn digits(chars: &mut std::iter::Peekable<std::str::Chars>) -> String {
    let mut run = String::new();
    while let Some(c) = chars.next_if(char::is_ascii_digit) {
        run.push(c);
    }
    run
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(names: &[&str]) -> Vec<String> {
        let mut v: Vec<String> = names.iter().map(|s| s.to_string()).collect();
        v.sort_by(|a, b| natural_cmp(a, b));
        v
    }

    #[test]
    fn numbers_compare_as_numbers() {
        assert_eq!(
            sorted(&["img10.png", "img2.png", "img1.png"]),
            ["img1.png", "img2.png", "img10.png"]
        );
    }

    #[test]
    fn case_does_not_matter_and_prefixes_come_first() {
        assert_eq!(
            sorted(&["b.png", "A.png", "a2.png", "a.png"]),
            ["A.png", "a.png", "a2.png", "b.png"]
        );
    }

    #[test]
    fn leading_zeros_are_ignored_but_not_lost() {
        assert_eq!(sorted(&["a02", "a1", "a002"]), ["a1", "a002", "a02"]);
    }

    #[test]
    fn only_supported_extensions_count() {
        assert!(is_image(Path::new("x.JPG")) && is_image(Path::new("x.svg")));
        assert!(!is_image(Path::new("x.txt")) && !is_image(Path::new("jpg")));
    }
}
