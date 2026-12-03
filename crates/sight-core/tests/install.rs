//! Installing puts two names on the path, and reports what it actually did.
//!
//! The app bundle keeps `sight` and `sight-app` in one folder, so a person who
//! installs from inside the app should end up able to run either. A test that
//! only checked the first name would have passed while `sight app` stayed
//! broken.

use std::path::{Path, PathBuf};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("sight-install-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn touch(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, b"binary").unwrap();
}

#[test]
fn a_bundle_puts_the_window_beside_the_command() {
    let source = scratch("bundle");
    let bin = source.join("MacOS");
    touch(&bin.join("sight"));
    touch(&bin.join("sight-app"));

    let target = scratch("bundle-target");
    let status = sight_core::install::install(&bin.join("sight"), &target).unwrap();

    assert!(status.linked, "the link it just wrote is at its own target");
    assert!(target.join("sight").exists());
    assert!(target.join("sight-app").exists(), "the window comes too");
    assert_eq!(
        status.window,
        Some(target.join("sight-app").display().to_string())
    );
}

#[test]
fn a_lone_command_installs_without_a_window() {
    let source = scratch("alone");
    touch(&source.join("sight"));

    let target = scratch("alone-target");
    let status = sight_core::install::install(&source.join("sight"), &target).unwrap();

    assert!(status.linked);
    assert!(target.join("sight").exists());
    assert!(!target.join("sight-app").exists());
    assert_eq!(status.window, None);
    assert_eq!(
        status.target,
        target.join("sight").display().to_string(),
        "the report describes the folder it was asked about"
    );
}

#[test]
fn a_second_install_replaces_the_link() {
    let first = scratch("first");
    touch(&first.join("sight"));
    let second = scratch("second");
    touch(&second.join("sight"));

    let target = scratch("replace-target");
    sight_core::install::install(&first.join("sight"), &target).unwrap();
    sight_core::install::install(&second.join("sight"), &target).unwrap();

    let link = std::fs::read_link(target.join("sight")).unwrap();
    assert_eq!(link, second.join("sight"), "the newest install wins");
}
