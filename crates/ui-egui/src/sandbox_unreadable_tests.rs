//! The message for a file the Flatpak can't see names folders it can see (#3824), and is given
//! only where the file's folder is hidden.

use crate::services::{hidden_in_sandbox, sandbox_unreadable};

#[test]
fn the_message_names_the_folders_a_hidden_file_can_be_moved_to() {
    let message = sandbox_unreadable("a.png");
    for folder in ["Pictures", "Documents", "Downloads"] {
        assert!(message.contains(folder), "the message names {folder}: {message}");
    }
}

#[test]
fn a_missing_file_is_blamed_on_the_sandbox_only_where_its_folder_is_hidden() {
    let dir = std::env::temp_dir().join(format!("figcraft-hidden-by-sandbox-{}", std::process::id()));
    let (shown, home) = (dir.join("Pictures"), dir.join("home"));
    std::fs::create_dir_all(&shown).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(home.join("there.png"), b"png").unwrap();
    let stub_folders = [home.as_path()];
    let hidden = |p: std::path::PathBuf| hidden_in_sandbox(&p, &stub_folders);
    // A folder the sandbox doesn't have (the Desktop, a screenshot tool's folder under /tmp).
    assert!(hidden(dir.join("Desktop/shot.png")));
    // Directly in a folder the sandbox has without the host's files in it (home, /tmp).
    assert!(hidden(home.join("shot.png")));
    // Missing from a folder the sandbox shows: deleted or renamed, not hidden.
    assert!(!hidden(shown.join("gone.png")));
    // There, or not a path on the host.
    assert!(!hidden(home.join("there.png")));
    assert!(!hidden(std::path::PathBuf::from("Desktop/shot.png")));
    // Home reached through a link, as `/home` to `/var/home`.
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&home, dir.join("linked-home")).unwrap();
        assert!(hidden(dir.join("linked-home/shot.png")));
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
