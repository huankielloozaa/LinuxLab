//! Deterministic Linux command simulator used by Linux Lab.
//!
//! This crate never starts a real shell and never reads the host file system.

pub mod command;
pub mod lesson;
pub mod parser;
pub mod virtual_fs;

use command::CommandOutput;
use lesson::{Lesson, lesson_one, lesson_two};
use parser::parse;
use virtual_fs::VirtualFs;

/// A self-contained exercise session.
#[derive(Debug, Clone)]
pub struct Session {
    fs: VirtualFs,
    lesson: Lesson,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    #[must_use]
    pub fn new() -> Self {
        let lesson = lesson_one();
        Self {
            fs: (lesson.initial_state)(),
            lesson,
        }
    }

    pub fn execute(&mut self, input: &str) -> CommandOutput {
        match parse(input) {
            Ok(command) => self.fs.execute(command),
            Err(message) => CommandOutput::failure(message),
        }
    }

    #[must_use]
    pub fn is_complete(&self) -> bool {
        (self.lesson.completion)(&self.fs)
    }

    pub fn reset(&mut self) {
        self.fs = (self.lesson.initial_state)();
    }

    /// Select a lesson by ID and start it with a fresh file system.
    pub fn select_lesson(&mut self, id: &str) -> bool {
        let Some(lesson) = [lesson_one(), lesson_two()]
            .into_iter()
            .find(|lesson| lesson.id == id)
        else {
            return false;
        };
        self.lesson = lesson;
        self.reset();
        true
    }

    #[must_use]
    pub const fn lesson(&self) -> &Lesson {
        &self.lesson
    }

    #[must_use]
    pub fn file_system(&self) -> &VirtualFs {
        &self.fs
    }

    #[must_use]
    pub fn current_dir(&self) -> &str {
        self.fs.current_dir()
    }
}

#[cfg(test)]
mod tests {
    use super::Session;

    fn run(session: &mut Session, commands: &[&str]) {
        for command in commands {
            let result = session.execute(command);
            assert_eq!(result.exit_code, 0, "{command}: {}", result.stderr);
        }
    }

    #[test]
    fn accepts_different_valid_sequences() {
        let mut direct = Session::new();
        run(&mut direct, &["mkdir notatki", "touch notatki/linux.txt"]);
        assert!(direct.is_complete());

        let mut via_directory = Session::new();
        run(
            &mut via_directory,
            &[
                "mkdir ./notatki",
                "cd notatki",
                "touch ../notatki/linux.txt",
            ],
        );
        assert!(via_directory.is_complete());

        let mut absolute = Session::new();
        run(
            &mut absolute,
            &[
                "mkdir /home/learner/notatki",
                "touch /home/learner/notatki/linux.txt",
            ],
        );
        assert!(absolute.is_complete());
    }

    #[test]
    fn rejects_wrong_path() {
        let mut session = Session::new();
        run(&mut session, &["mkdir notatki", "touch linux.txt"]);
        assert!(!session.is_complete());
    }

    #[test]
    fn reset_restores_initial_state() {
        let mut session = Session::new();
        run(&mut session, &["mkdir notatki", "touch notatki/linux.txt"]);
        assert!(session.is_complete());

        session.reset();
        assert!(!session.is_complete());
        assert!(!session.file_system().exists("/home/learner/notatki"));
        assert_eq!(session.execute("pwd").stdout, "/home/learner\n");
    }

    #[test]
    fn copy_lesson_checks_the_contents_and_resets_independently() {
        let mut session = Session::new();
        assert!(session.select_lesson("copy-linux-notes"));
        let original = session.execute("cat linux.txt").stdout;
        assert_ne!(original, "");

        run(
            &mut session,
            &["touch linux-kopia.txt", "cp linux.txt inna.txt"],
        );
        assert!(!session.is_complete());
        run(&mut session, &["cp linux.txt ./linux-kopia.txt"]);
        assert!(session.is_complete());
        assert_eq!(session.execute("cat linux-kopia.txt").stdout, original);
        assert_eq!(session.execute("cat linux.txt").stdout, original);

        run(&mut session, &["touch pusty.txt", "cp pusty.txt linux.txt"]);
        assert!(!session.is_complete());

        session.reset();
        assert!(!session.is_complete());
        assert_eq!(session.execute("cat linux.txt").stdout, original);
        assert!(session.select_lesson("create-linux-notes"));
        assert!(!session.file_system().exists("linux.txt"));
        assert!(!session.select_lesson("unknown"));
        assert_eq!(session.lesson().id, "create-linux-notes");
    }

    #[test]
    fn copy_accepts_directory_destinations_and_rejects_bad_paths() {
        let mut session = Session::new();
        assert!(session.select_lesson("copy-linux-notes"));
        run(
            &mut session,
            &[
                "mkdir backup",
                "cp /home/learner/linux.txt backup/",
                "cd backup",
                "cp linux.txt ../linux-kopia.txt",
            ],
        );
        assert!(session.is_complete());

        run(
            &mut session,
            &["mkdir occupied", "mkdir occupied/linux.txt"],
        );
        for command in [
            "cp linux.txt ./linux.txt",
            "cp linux.txt .",
            "cp ../backup ignored",
            "cp missing ../linux-kopia.txt",
            "cp linux.txt missing/copy.txt",
            "cp linux.txt missing/",
            "cp linux.txt/ ../linux-kopia.txt",
            "cp linux.txt occupied",
        ] {
            let result = session.execute(command);
            assert_ne!(result.exit_code, 0, "{command}");
            assert!(!result.stderr.is_empty(), "{command}");
            assert!(session.is_complete(), "{command}");
        }
        assert!(!session.file_system().exists("missing"));
        assert!(!session.file_system().exists("ignored"));
    }
}
