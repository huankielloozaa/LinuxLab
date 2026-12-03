use std::{
    borrow::Borrow,
    collections::{BTreeMap, BTreeSet},
};

use crate::command::{Command, CommandOutput};

/// Deterministic, in-memory Unix-like file system.
#[derive(Debug, Clone)]
pub struct VirtualFs {
    directories: BTreeSet<String>,
    files: BTreeMap<String, String>,
    cwd: String,
    changed_directory: bool,
}

impl VirtualFs {
    #[must_use]
    pub fn new(cwd: &str) -> Self {
        let mut directories = BTreeSet::from(["/".into(), "/home".into()]);
        directories.insert(cwd.into());
        Self {
            directories,
            files: BTreeMap::new(),
            cwd: cwd.into(),
            changed_directory: false,
        }
    }

    pub fn execute(&mut self, command: impl Borrow<Command>) -> CommandOutput {
        match command.borrow() {
            Command::Pwd => CommandOutput::success(format!("{}\n", self.cwd)),
            Command::Ls(path) => self.ls(path.as_deref().unwrap_or("."), false),
            Command::LsAll(path) => self.ls(path.as_deref().unwrap_or("."), true),
            Command::Cd(path) => self.cd(path),
            Command::Mkdir(path) => self.mkdir(path),
            Command::Touch(path) => self.touch(path),
            Command::Cat(path) => self.cat(path),
            Command::Cp(source, target) => self.cp(source, target),
            Command::Mv(source, target) => self.mv(source, target),
            Command::Grep(pattern, path) => self.grep(pattern, path),
            Command::Find {
                path,
                files_only,
                name,
            } => self.find(path, *files_only, name.as_deref()),
        }
    }

    #[must_use]
    pub fn exists(&self, path: &str) -> bool {
        let path = self.resolve(path);
        self.directories.contains(&path) || self.files.contains_key(&path)
    }

    #[must_use]
    pub fn is_file(&self, path: &str) -> bool {
        self.file_contents(path).is_some()
    }

    #[must_use]
    pub fn file_contents(&self, path: &str) -> Option<&str> {
        self.files.get(&self.resolve(path)).map(String::as_str)
    }

    pub(crate) fn with_home_file(mut self, name: &str, contents: &str) -> Self {
        self.files.insert(self.resolve(name), contents.into());
        self
    }

    pub(crate) fn with_home_directory(mut self, path: &str) -> Self {
        let result = self.mkdir(path);
        assert_eq!(result.exit_code, 0, "{}", result.stderr);
        self
    }

    pub(crate) fn starting_in(mut self, path: &str) -> Self {
        self.cwd = self.resolve(path);
        assert!(self.directories.contains(&self.cwd));
        self
    }

    pub(crate) const fn changed_directory(&self) -> bool {
        self.changed_directory
    }

    #[must_use]
    pub fn current_dir(&self) -> &str {
        &self.cwd
    }

    pub(crate) fn resolve(&self, path: &str) -> String {
        let mut components: Vec<&str> = if path.starts_with('/') {
            Vec::new()
        } else {
            self.cwd
                .split('/')
                .filter(|part| !part.is_empty())
                .collect()
        };

        for part in path.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    components.pop();
                }
                name => components.push(name),
            }
        }

        if components.is_empty() {
            "/".into()
        } else {
            format!("/{}", components.join("/"))
        }
    }

    fn parent(path: &str) -> &str {
        match path.rsplit_once('/') {
            Some(("", _)) | None => "/",
            Some((parent, _)) => parent,
        }
    }

    fn name(path: &str) -> &str {
        path.rsplit('/').next().unwrap_or(path)
    }

    fn ls(&self, input: &str, show_hidden: bool) -> CommandOutput {
        let path = self.resolve(input);
        if self.files.contains_key(&path) {
            return CommandOutput::success(format!("{}\n", Self::name(&path)));
        }
        if !self.directories.contains(&path) {
            return CommandOutput::failure(format!("ls: brak takiego pliku lub katalogu: {input}"));
        }

        let mut names = if show_hidden {
            BTreeSet::from([".", ".."])
        } else {
            BTreeSet::new()
        };
        for directory in &self.directories {
            if directory != &path
                && Self::parent(directory) == path
                && (show_hidden || !Self::name(directory).starts_with('.'))
            {
                names.insert(Self::name(directory));
            }
        }
        for file in self.files.keys() {
            if Self::parent(file) == path && (show_hidden || !Self::name(file).starts_with('.')) {
                names.insert(Self::name(file));
            }
        }
        let output = names.into_iter().collect::<Vec<_>>().join("  ");
        CommandOutput::success(if output.is_empty() {
            String::new()
        } else {
            format!("{output}\n")
        })
    }

    fn cd(&mut self, input: &str) -> CommandOutput {
        let path = self.resolve(input);
        if self.files.contains_key(&path) {
            return CommandOutput::failure(format!("cd: to nie jest katalog: {input}"));
        }
        if !self.directories.contains(&path) {
            return CommandOutput::failure(format!("cd: brak takiego katalogu: {input}"));
        }
        if self.cwd != path {
            self.changed_directory = true;
            self.cwd = path;
        }
        CommandOutput::success(String::new())
    }

    fn mkdir(&mut self, input: &str) -> CommandOutput {
        let path = self.resolve(input);
        if path == "/" || self.exists(&path) {
            return CommandOutput::failure(format!(
                "mkdir: plik lub katalog już istnieje: {input}"
            ));
        }
        if !self.directories.contains(Self::parent(&path)) {
            return CommandOutput::failure(format!("mkdir: brak katalogu nadrzędnego: {input}"));
        }
        self.directories.insert(path);
        CommandOutput::success(String::new())
    }

    fn touch(&mut self, input: &str) -> CommandOutput {
        let path = self.resolve(input);
        if self.directories.contains(&path) {
            return CommandOutput::failure(format!("touch: ścieżka jest katalogiem: {input}"));
        }
        if !self.directories.contains(Self::parent(&path)) {
            return CommandOutput::failure(format!("touch: brak katalogu nadrzędnego: {input}"));
        }
        self.files.entry(path).or_default();
        CommandOutput::success(String::new())
    }

    fn cat(&self, input: &str) -> CommandOutput {
        let path = self.resolve(input);
        if self.directories.contains(&path) {
            return CommandOutput::failure(format!("cat: ścieżka jest katalogiem: {input}"));
        }
        match self.files.get(&path) {
            Some(contents) => CommandOutput::success(contents.clone()),
            None => CommandOutput::failure(format!("cat: brak takiego pliku: {input}")),
        }
    }

    fn cp(&mut self, source_input: &str, target_input: &str) -> CommandOutput {
        let source = self.resolve(source_input);
        if self.directories.contains(&source) {
            return CommandOutput::failure(format!(
                "cp: kopiowanie katalogów nie jest obsługiwane: {source_input}"
            ));
        }
        let Some(contents) = self
            .files
            .get(&source)
            .filter(|_| !source_input.ends_with('/'))
        else {
            return CommandOutput::failure(format!("cp: brak takiego pliku: {source_input}"));
        };

        let mut target = self.resolve(target_input);
        if self.directories.contains(&target) {
            let directory = target.trim_end_matches('/');
            target = format!("{directory}/{}", Self::name(&source));
        } else if target_input.ends_with('/') {
            return CommandOutput::failure(format!("cp: brak takiego katalogu: {target_input}"));
        }
        if source == target {
            return CommandOutput::failure("cp: źródło i cel to ten sam plik");
        }
        if self.directories.contains(&target) {
            return CommandOutput::failure(format!("cp: cel jest katalogiem: {target}"));
        }
        if !self.directories.contains(Self::parent(&target)) {
            return CommandOutput::failure(format!(
                "cp: brak katalogu nadrzędnego: {target_input}"
            ));
        }

        self.files.insert(target, contents.clone());
        CommandOutput::success(String::new())
    }

    fn mv(&mut self, source_input: &str, target_input: &str) -> CommandOutput {
        let source = self.resolve(source_input);
        if source_input.ends_with('/') || !self.files.contains_key(&source) {
            return CommandOutput::failure(format!(
                "mv: źródło musi być zwykłym plikiem: {source_input}"
            ));
        }
        let mut target = self.resolve(target_input);
        if self.directories.contains(&target) {
            target = format!("{}/{}", target.trim_end_matches('/'), Self::name(&source));
        } else if target_input.ends_with('/') {
            return CommandOutput::failure(format!("mv: brak takiego katalogu: {target_input}"));
        }
        if source == target
            || self.directories.contains(&target)
            || !self.directories.contains(Self::parent(&target))
        {
            return CommandOutput::failure(format!("mv: nieprawidłowy cel: {target_input}"));
        }
        let contents = self.files.remove(&source).expect("source file was checked");
        self.files.insert(target, contents);
        CommandOutput::success(String::new())
    }

    fn find(&self, input: &str, files_only: bool, pattern: Option<&str>) -> CommandOutput {
        let start = self.resolve(input);
        if !(self.directories.contains(&start) || self.files.contains_key(&start)) {
            return CommandOutput::failure(format!(
                "find: brak takiego pliku lub katalogu: {input}"
            ));
        }
        let descendant_prefix = format!("{}/", start.trim_end_matches('/'));
        let candidates = self
            .files
            .keys()
            .chain(self.directories.iter().filter(|_| !files_only));
        let matches: BTreeSet<_> = candidates
            .filter_map(|path| {
                let name = Self::name(path);
                if let Some(pattern) = pattern {
                    let matches = pattern
                        .strip_prefix('*')
                        .map_or(name == pattern, |suffix| name.ends_with(suffix));
                    if !matches {
                        return None;
                    }
                }
                if *path == start {
                    Some(input.to_owned())
                } else {
                    let suffix = path.strip_prefix(&descendant_prefix)?;
                    Some(format!("{}/{suffix}", input.trim_end_matches('/')))
                }
            })
            .collect();
        let mut stdout = String::new();
        for path in matches {
            stdout.push_str(&path);
            stdout.push('\n');
        }
        CommandOutput::success(stdout)
    }

    fn grep(&self, pattern: &str, input: &str) -> CommandOutput {
        let Some(contents) = self.file_contents(input).filter(|_| !input.ends_with('/')) else {
            return CommandOutput {
                exit_code: 2,
                ..CommandOutput::failure(format!("grep: ścieżka nie wskazuje pliku: {input}"))
            };
        };

        let mut stdout = String::new();
        for line in contents
            .split_terminator('\n')
            .filter(|line| line.contains(pattern))
        {
            stdout.push_str(line);
            stdout.push('\n');
        }
        CommandOutput {
            exit_code: i32::from(stdout.is_empty()),
            stdout,
            stderr: String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::VirtualFs;
    use crate::command::Command;

    #[test]
    fn normalizes_absolute_relative_dot_and_parent_paths() {
        let mut fs = VirtualFs::new("/home/learner");
        assert_eq!(fs.execute(Command::Mkdir("./notes".into())).exit_code, 0);
        assert_eq!(fs.execute(Command::Cd("notes".into())).exit_code, 0);
        assert_eq!(
            fs.execute(Command::Touch("../notes/a.txt".into()))
                .exit_code,
            0
        );
        assert!(fs.is_file("/home/learner/notes/a.txt"));
        assert_eq!(fs.execute(Command::Cd("/home/learner".into())).exit_code, 0);
    }

    #[test]
    fn reports_invalid_operations_without_mutating_state() {
        let mut fs = VirtualFs::new("/home/learner");
        assert_eq!(fs.execute(Command::Cd("missing".into())).exit_code, 1);
        assert_eq!(fs.execute(Command::Touch("missing/a".into())).exit_code, 1);
        assert!(!fs.exists("missing/a"));
    }

    #[test]
    fn lists_entries_deterministically_and_cats_files() {
        let mut fs = VirtualFs::new("/home/learner");
        fs.execute(Command::Mkdir("zeta".into()));
        fs.execute(Command::Touch("alpha".into()));
        assert_eq!(fs.execute(Command::Ls(None)).stdout, "alpha  zeta\n");
        assert_eq!(
            fs.execute(Command::Ls(Some("./alpha".into()))).stdout,
            "alpha\n"
        );
        assert_eq!(fs.execute(Command::Cat("alpha".into())).stdout, "");
    }
}
