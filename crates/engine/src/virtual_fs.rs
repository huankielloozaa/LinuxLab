use std::collections::{BTreeMap, BTreeSet};

use crate::command::{Command, CommandOutput};

/// Deterministic, in-memory Unix-like file system.
#[derive(Debug, Clone)]
pub struct VirtualFs {
    directories: BTreeSet<String>,
    files: BTreeMap<String, String>,
    cwd: String,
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
        }
    }

    pub fn execute(&mut self, command: Command) -> CommandOutput {
        match command {
            Command::Pwd => CommandOutput::success(format!("{}\n", self.cwd)),
            Command::Ls(path) => self.ls(path.as_deref().unwrap_or(".")),
            Command::Cd(path) => self.cd(&path),
            Command::Mkdir(path) => self.mkdir(&path),
            Command::Touch(path) => self.touch(&path),
            Command::Cat(path) => self.cat(&path),
        }
    }

    #[must_use]
    pub fn exists(&self, path: &str) -> bool {
        let path = self.resolve(path);
        self.directories.contains(&path) || self.files.contains_key(&path)
    }

    #[must_use]
    pub fn is_file(&self, path: &str) -> bool {
        self.files.contains_key(&self.resolve(path))
    }

    #[must_use]
    pub fn current_dir(&self) -> &str {
        &self.cwd
    }

    fn resolve(&self, path: &str) -> String {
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

    fn ls(&self, input: &str) -> CommandOutput {
        let path = self.resolve(input);
        if self.files.contains_key(&path) {
            return CommandOutput::success(format!("{}\n", Self::name(&path)));
        }
        if !self.directories.contains(&path) {
            return CommandOutput::failure(format!("ls: brak takiego pliku lub katalogu: {input}"));
        }

        let mut names = BTreeSet::new();
        for directory in &self.directories {
            if directory != &path && Self::parent(directory) == path {
                names.insert(Self::name(directory));
            }
        }
        for file in self.files.keys() {
            if Self::parent(file) == path {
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
        self.cwd = path;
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
