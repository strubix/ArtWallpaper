//! Tests de la purge de cache : conservation des N récentes, plafond Mo, temporaires.

use artwallpaper_core::cache::prune;
use filetime::{set_file_mtime, FileTime};
use std::path::Path;

/// Crée un fichier de `size` octets avec un mtime = epoch + `age_secs`.
fn make_file(dir: &Path, name: &str, size: usize, age_secs: i64) {
    let path = dir.join(name);
    std::fs::write(&path, vec![0u8; size]).unwrap();
    // Plus `age_secs` est grand, plus le fichier est récent.
    set_file_mtime(&path, FileTime::from_unix_time(1_000_000 + age_secs, 0)).unwrap();
}

fn exists(dir: &Path, name: &str) -> bool {
    dir.join(name).exists()
}

#[test]
fn keeps_only_n_most_recent() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    make_file(d, "old.jpg", 10, 1);
    make_file(d, "mid.jpg", 10, 2);
    make_file(d, "new.jpg", 10, 3);

    let stats = prune(d, 2, 10_000_000).unwrap();

    assert_eq!(stats.deleted_files, 1);
    assert!(exists(d, "new.jpg"));
    assert!(exists(d, "mid.jpg"));
    assert!(!exists(d, "old.jpg"));
}

#[test]
fn enforces_max_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    // 3 fichiers de 100 octets, plafond 250 => on garde les 2 plus récents.
    make_file(d, "a.jpg", 100, 1);
    make_file(d, "b.jpg", 100, 2);
    make_file(d, "c.jpg", 100, 3);

    let stats = prune(d, 100, 250).unwrap();

    assert_eq!(stats.deleted_files, 1);
    assert!(exists(d, "c.jpg"));
    assert!(exists(d, "b.jpg"));
    assert!(!exists(d, "a.jpg"));
}

#[test]
fn always_keeps_current_even_if_over_budget() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    // Le fichier le plus récent dépasse à lui seul le plafond : on le garde.
    make_file(d, "huge.jpg", 1000, 5);
    make_file(d, "small.jpg", 10, 1);

    prune(d, 10, 100).unwrap();
    assert!(exists(d, "huge.jpg"));
}

#[test]
fn removes_temp_files() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    make_file(d, "keep.jpg", 10, 1);
    make_file(d, "partial.part", 10, 2);
    make_file(d, "scratch.tmp", 10, 3);

    let stats = prune(d, 10, 10_000).unwrap();

    assert!(exists(d, "keep.jpg"));
    assert!(!exists(d, "partial.part"));
    assert!(!exists(d, "scratch.tmp"));
    assert_eq!(stats.deleted_files, 2);
}

#[test]
fn missing_dir_is_noop() {
    let stats = prune(Path::new("/nonexistent/artwallpaper/cache"), 10, 1000).unwrap();
    assert_eq!(stats.deleted_files, 0);
}
