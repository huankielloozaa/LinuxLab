//! Deterministic Linux command simulator used by Linux Lab.
//!
//! This crate never starts a real shell and never reads the host file system.

pub mod command;
pub mod lesson;
pub mod parser;
pub mod virtual_fs;

use command::CommandOutput;
use lesson::{Lesson, lesson_one};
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
}
