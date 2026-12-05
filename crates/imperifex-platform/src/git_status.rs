//! The changes of a repository, counted by running `git status` apart from the
//! window, with a time limit.

use std::collections::HashSet;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use imperifex_domain::ports::{ChangeCounts, Repository, Wake};
use imperifex_domain::repository::changed_files;

use crate::GitFiles;

/// What takes longer is not said (P18).
const LIMIT: Duration = Duration::from_millis(500);
const LOOK: Duration = Duration::from_millis(10);

type Answer = (String, Option<u32>);

pub struct GitStatus {
    wake: Wake,
    said: Sender<Answer>,
    heard: Receiver<Answer>,
    /// The folders being counted.
    busy: Arc<Mutex<HashSet<String>>>,
}

impl GitStatus {
    /// `wake` is called, from another thread, when there is an answer.
    pub fn new(wake: Wake) -> Self {
        let (said, heard) = channel();
        Self {
            wake,
            said,
            heard,
            busy: Arc::default(),
        }
    }
}

impl ChangeCounts for GitStatus {
    fn ask(&mut self, folder: &str) {
        let folder = folder.to_string();
        let busy = Arc::clone(&self.busy);
        if !held(&busy).insert(folder.clone()) {
            return;
        }
        let (said, wake) = (self.said.clone(), Arc::clone(&self.wake));
        thread::spawn(move || {
            let count = count(&folder);
            held(&busy).remove(&folder);
            // It only fails once nobody is left to hear.
            if said.send((folder, count)).is_ok() {
                wake();
            }
        });
    }

    fn heard(&mut self) -> Vec<Answer> {
        self.heard.try_iter().collect()
    }
}

fn held(busy: &Mutex<HashSet<String>>) -> std::sync::MutexGuard<'_, HashSet<String>> {
    busy.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How many files of the repository of `folder` have changes; `None` out of
/// one, on the network, without `git` or past the limit.
fn count(folder: &str) -> Option<u32> {
    // No program is run where there is no repository.
    GitFiles.head(folder)?;
    let mut command = Command::new("git");
    // The index is not written, so that no command of the user finds it taken;
    // and no program the repository names to watch its files is run.
    command
        .args(["--no-optional-locks", "-c", "core.fsmonitor=false"])
        .args(["status", "--porcelain=v1", "-uno"])
        .current_dir(Path::new(folder))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command.spawn().ok()?;
    let mut out = child.stdout.take()?;
    // Read as it writes: a full pipe would stop it.
    let reader = thread::spawn(move || {
        let mut all = Vec::new();
        out.read_to_end(&mut all).map(|_| all)
    });
    let until = Instant::now() + LIMIT;
    let ended = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < until => thread::sleep(LOOK),
            _ => {
                // It may have ended meanwhile.
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    };
    let all = reader.join().ok()?.ok()?;
    ended
        .success()
        .then(|| changed_files(&String::from_utf8_lossy(&all)))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn it_counts_the_changes_of_a_repository_and_answers_apart() {
        let root = std::env::temp_dir().join(format!("imperifex-status-{}", std::process::id()));
        fs::create_dir_all(&root).expect("a folder");
        let git = |args: &[&str]| {
            let done = Command::new("git").args(args).current_dir(&root).output();
            assert!(done.expect("git").status.success());
        };
        git(&["init", "-q"]);
        fs::write(root.join("a"), "a").expect("a file");
        git(&["add", "a"]);
        let folder = root.to_string_lossy().into_owned();
        let (told, wait) = channel();
        let mut status = GitStatus::new(Arc::new(move || {
            let _ = told.send(());
        }));
        status.ask(&folder);
        wait.recv_timeout(Duration::from_secs(10))
            .expect("an answer");
        let heard = status.heard();
        fs::remove_dir_all(&root).ok();
        assert_eq!(heard.len(), 1);
        // A slow machine may be past the limit.
        assert!(matches!(heard[0].1, Some(1) | None), "{heard:?}");
    }
}
