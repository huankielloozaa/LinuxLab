//! Deterministic Linux command simulator used by Linux Lab.
//!
//! This crate never starts a real shell and never reads the host file system.

pub mod command;
pub mod lesson;
pub mod parser;
mod practice;
pub mod virtual_fs;

use command::CommandOutput;
use lesson::{Completion, Lesson, lesson_one, lessons};
use parser::parse;
use virtual_fs::VirtualFs;

/// A self-contained exercise session.
#[derive(Debug, Clone)]
pub struct Session {
    fs: VirtualFs,
    lesson: Lesson,
    matched_steps: usize,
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
            matched_steps: 0,
        }
    }

    pub fn execute(&mut self, input: &str) -> CommandOutput {
        let command = match parse(input) {
            Ok(command) => command,
            Err(message) => return CommandOutput::failure(message),
        };
        let output = self.fs.execute(&command);
        if output.exit_code == 0 {
            match self.lesson.completion {
                Completion::Output {
                    command: matches,
                    stdout,
                } if matches(&command) && output.stdout == stdout => {
                    self.matched_steps = 1;
                }
                Completion::Steps(steps) => {
                    if let Some(check) = steps.get(self.matched_steps)
                        && check(&self.fs, &command, &output.stdout)
                    {
                        self.matched_steps += 1;
                    }
                }
                _ => {}
            }
        }
        output
    }

    #[must_use]
    pub fn is_complete(&self) -> bool {
        match self.lesson.completion {
            Completion::FileSystem(check) => check(&self.fs),
            Completion::Output { .. } => self.matched_steps > 0,
            Completion::Steps(steps) => self.matched_steps == steps.len(),
        }
    }

    pub fn reset(&mut self) {
        self.fs = (self.lesson.initial_state)();
        self.matched_steps = 0;
    }

    /// Select a lesson by ID and start it with a fresh file system.
    pub fn select_lesson(&mut self, id: &str) -> bool {
        let Some(lesson) = lessons().into_iter().find(|lesson| lesson.id == id) else {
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

    #[test]
    fn grep_lesson_requires_all_and_only_matching_lines() {
        let mut session = Session::new();
        assert!(session.select_lesson("search-error-log"));
        run(
            &mut session,
            &[
                "cat dziennik.txt",
                "grep dostępu dziennik.txt",
                "grep INFO dziennik.txt",
            ],
        );
        assert!(!session.is_complete());

        let result = session.execute("grep ERROR ./dziennik.txt");
        assert_eq!(result.exit_code, 0);
        assert_eq!(
            result.stdout,
            "ERROR Brak dostępu do pliku\nERROR Nie zapisano raportu\n"
        );
        assert!(session.is_complete());
        session.execute("pwd");
        assert!(session.is_complete());

        session.reset();
        assert!(!session.is_complete());
        run(
            &mut session,
            &["cd /home", "grep ERR /home/learner/dziennik.txt"],
        );
        assert!(session.is_complete());
        assert!(session.select_lesson("create-linux-notes"));
        assert!(!session.is_complete());
    }

    #[test]
    fn grep_distinguishes_no_match_from_a_file_error() {
        let mut session = Session::new();
        assert!(session.select_lesson("search-error-log"));
        for command in ["grep error dziennik.txt", "grep . dziennik.txt"] {
            let result = session.execute(command);
            assert_eq!(result.exit_code, 1, "{command}");
            assert_eq!(result.stdout, "");
            assert_eq!(result.stderr, "");
        }
        for command in [
            "grep ERROR missing",
            "grep ERROR .",
            "grep ERROR dziennik.txt/",
        ] {
            let result = session.execute(command);
            assert_eq!(result.exit_code, 2, "{command}");
            assert_eq!(result.stdout, "");
            assert_ne!(result.stderr, "");
        }
        assert!(!session.is_complete());
    }

    #[test]
    fn new_lessons_check_progress_and_restore_their_initial_state() {
        let cases: [(&str, &[&str], &str); 5] = [
            (
                "navigate-to-archive",
                &["cd projekty", "pwd"],
                "cd archiwum",
            ),
            ("list-documents", &["ls", "cd dokumenty"], "ls"),
            (
                "read-instructions",
                &["ls start", "grep Sprawdź start/instrukcja.txt"],
                "cat /home/learner/start/instrukcja.txt",
            ),
            (
                "organize-course-notes",
                &[
                    "mkdir kurs",
                    "mkdir kurs/lekcje",
                    "touch kurs/lekcje/terminal.txt",
                    "touch pliki.txt",
                ],
                "touch kurs/lekcje/pliki.txt",
            ),
            (
                "archive-a-report",
                &["touch archiwum/raport.txt", "cp raport.txt inny.txt"],
                "cp raport.txt archiwum/",
            ),
        ];

        let mut session = Session::new();
        for (id, preparation, solution) in cases {
            assert!(session.select_lesson(id), "{id}");
            assert!(!session.is_complete(), "{id}");
            run(&mut session, preparation);
            assert!(!session.is_complete(), "{id}");
            run(&mut session, &[solution]);
            assert!(session.is_complete(), "{id}");
            session.reset();
            assert!(!session.is_complete(), "{id}");
            assert_eq!(session.current_dir(), "/home/learner", "{id}");
            run(&mut session, preparation);
            run(&mut session, &[solution]);
            assert!(session.is_complete(), "{id}");
        }
    }

    #[test]
    fn parent_path_task_rejects_leaving_and_returning_to_the_initial_directory() {
        let mut session = Session::new();
        assert!(session.select_lesson("file-one-level-up"));
        assert_eq!(session.current_dir(), "/home/learner/projekt/dane");
        run(&mut session, &["cd ..", "touch README.txt", "cd dane"]);
        assert!(!session.is_complete());

        session.reset();
        assert_ne!(session.execute("cd missing").exit_code, 0);
        run(
            &mut session,
            &["cd .", "touch /home/learner/projekt/README.txt"],
        );
        assert!(session.is_complete());
        session.reset();
        run(&mut session, &["touch ../README.txt"]);
        assert!(session.is_complete());
    }

    #[test]
    fn hidden_config_requires_preserved_content_and_an_actual_listing() {
        let mut session = Session::new();
        assert!(session.select_lesson("hide-configuration"));
        run(
            &mut session,
            &["cp ustawienia.ini .ustawienia.ini", "ls -a"],
        );
        assert!(!session.is_complete());
        session.reset();
        assert_ne!(
            session
                .execute("mv ustawienia.ini absent/.ustawienia.ini")
                .exit_code,
            0
        );
        assert!(session.file_system().is_file("ustawienia.ini"));
        run(
            &mut session,
            &["mv ./ustawienia.ini /home/learner/.ustawienia.ini"],
        );
        assert!(!session.is_complete());
        assert_eq!(session.execute("ls").stdout, "");
        assert_eq!(
            session.execute("ls -a .").stdout,
            ".  ..  .ustawienia.ini\n"
        );
        assert!(session.is_complete());

        session.reset();
        run(
            &mut session,
            &[
                "mv ustawienia.ini .ustawienia.ini",
                "touch pusty",
                "cp pusty .ustawienia.ini",
                "ls -a",
            ],
        );
        assert!(!session.is_complete());
    }

    #[test]
    fn find_task_compares_all_paths_and_excludes_directories() {
        let mut session = Session::new();
        assert!(session.select_lesson("find-log-files"));
        assert!(
            session
                .execute("find projekty -name '*.log'")
                .stdout
                .contains("projekty/cache.log\n")
        );
        assert!(!session.is_complete());
        run(&mut session, &["find projekty/api -type f -name '*.log'"]);
        assert!(!session.is_complete());
        run(&mut session, &["cd projekty"]);
        assert_eq!(
            session.execute("find . -name '*.log' -type f").stdout,
            "./api/build.log\n./app.log\n"
        );
        assert!(session.is_complete());
    }

    #[test]
    fn final_mission_requires_discovery_and_all_errors_from_the_original_log() {
        let mut session = Session::new();
        assert!(session.select_lesson("why-build-failed"));
        run(&mut session, &["grep ERROR logs/ci/ostatni/build.log"]);
        assert!(!session.is_complete());
        run(
            &mut session,
            &[
                "find logs -type f -name build.log",
                "cp logs/ci/ostatni/build.log kopia.log",
                "grep ERROR kopia.log",
                "grep modułu logs/ci/ostatni/build.log",
            ],
        );
        assert!(!session.is_complete());
        run(
            &mut session,
            &["grep ERROR /home/learner/logs/ci/ostatni/build.log"],
        );
        assert!(session.is_complete());
        session.reset();
        assert!(!session.is_complete());
        run(
            &mut session,
            &["ls logs/ci/ostatni", "grep ERROR logs/ci/ostatni/build.log"],
        );
        assert!(session.is_complete());
    }
}
