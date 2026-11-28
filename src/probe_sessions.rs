//! The session files that Claude Code leaves behind when the limits are
//! read from its `/usage` panel, and their removal.
//!
//! Claude Code keeps a session file for every start, in
//! `<config>/projects/<folder name>/<session id>.jsonl`, where the folder
//! name is made from the working folder (see `project_folder.rs`). The
//! panel is read in OTTY's working folder of hidden terminals, so every
//! session file in its project folder was left by a reading. As in
//! CodexBar (MIT licence),
//! <https://github.com/steipete/CodexBar/blob/main/Sources/CodexBarCore/Providers/Claude/ClaudeProbeSessionArtifactCleaner.swift>,
//! only the `*.jsonl` files directly in that folder are removed, then the
//! folder itself when nothing else is left in it. Nothing else is ever
//! removed: a plugin has full access, so this code is what keeps the
//! removal to the project folder of the probe, whose name ends with
//! `-otty-agent-probe`.

use otty_plugin_sdk::files;

use crate::glob::escaped;
use crate::project_folder::{project_folder_name, projects_folder};

/// The end of the name of the project folder of OTTY's working folder of
/// hidden terminals, `<cache>/otty/agent-probe`, as Claude Code names it.
const PROBE_PROJECT_END: &str = "-otty-agent-probe";

/// Removes the session files that Claude Code left in the project folder
/// of each of `working_folders`, in the profile in `folder`. Only the
/// project folder of OTTY's working folder of hidden terminals is ever
/// emptied, so the sessions of a real project are never removed; a file
/// that can not be removed is left as it is.
pub(crate) fn remove_probe_sessions(folder: &str, working_folders: &[String]) {
    for working_folder in working_folders {
        let Some(name) = project_folder_name(working_folder) else {
            continue;
        };
        if !name.ends_with(PROBE_PROJECT_END) {
            continue;
        }
        let project = format!("{}/{name}", projects_folder(folder));

        let found = files::list(&format!("{}/*.jsonl", escaped(&project)))
            .unwrap_or_default();
        for file in found {
            let _ = files::remove(&file.path);
        }

        // OTTY removes the folder only when it is empty.
        let _ = files::remove(&project);
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::testing::{as_provider, host, path};

    const PROBE_FOLDER: &str = "/home/dev/.cache/otty/agent-probe";
    const PROJECT: &str =
        ".claudeprobe/projects/-home-dev--cache-otty-agent-probe";

    #[test]
    fn only_the_session_files_of_the_probe_folder_are_removed() {
        let host = host();
        let folder = path(&host, ".claudeprobe");

        as_provider(&host, || {
            remove_probe_sessions(&folder, &[PROBE_FOLDER.to_string()]);
        });

        let mut removed = host.removed();
        removed.sort();
        assert_eq!(
            removed,
            [
                PathBuf::from(path(&host, &format!("{PROJECT}/a1.jsonl"))),
                PathBuf::from(path(&host, &format!("{PROJECT}/b2.jsonl"))),
            ]
        );
    }

    /// The sessions of a real project are never removed: only those of
    /// the folders of the probe are.
    #[test]
    fn the_sessions_of_another_folder_are_never_removed() {
        let host = host();
        let folder = path(&host, ".claudeprobe");

        as_provider(&host, || {
            remove_probe_sessions(&folder, &["/home/dev/shop".to_string()]);
        });

        assert!(host.removed().is_empty());
    }

    #[test]
    fn a_profile_with_no_probe_folder_is_left_alone() {
        let host = host();
        let folder = path(&host, ".claude-work");

        as_provider(&host, || {
            remove_probe_sessions(&folder, &[PROBE_FOLDER.to_string()]);
        });

        assert!(host.removed().is_empty());
    }
}
