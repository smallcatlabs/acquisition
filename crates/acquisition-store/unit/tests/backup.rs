use super::*;

/// A drive without hard links answers a link with whatever error its
/// system has (Windows on exFAT, "Incorrect function", which std gives no
/// kind of its own): the copy is renamed into place all the same, and
/// never over a file that stands there.
#[test]
fn a_copy_is_published_on_a_drive_without_hard_links() {
    let dir = std::env::temp_dir().join(format!("acq-publish-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (partial, dest) = (dir.join("a.partial"), dir.join("a.db"));
    let refused = || Err(std::io::Error::other("Incorrect function. (os error 1)"));
    let exists = |_: &Path| std::io::Error::from(std::io::ErrorKind::AlreadyExists);
    std::fs::write(&partial, "one").unwrap();
    publish(refused(), &partial, &dest, &exists).unwrap();
    assert_eq!(std::fs::read(&dest).unwrap(), b"one");
    std::fs::write(&partial, "two").unwrap();
    let err = publish(refused(), &partial, &dest, &exists).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::AlreadyExists);
    assert_eq!(std::fs::read(&dest).unwrap(), b"one");
    std::fs::remove_dir_all(&dir).unwrap();
}
