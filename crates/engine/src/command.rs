/// A parsed command supported by the MVP simulator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Pwd,
    Ls(Option<String>),
    LsAll(Option<String>),
    Cd(String),
    Mkdir(String),
    Touch(String),
    Cat(String),
    Cp(String, String),
    Mv(String, String),
    Grep(String, String),
    Find {
        path: String,
        files_only: bool,
        name: Option<String>,
    },
}

/// Observable result of a command, modelled like a process result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutput {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}

impl CommandOutput {
    #[must_use]
    pub const fn success(stdout: String) -> Self {
        Self {
            stdout,
            stderr: String::new(),
            exit_code: 0,
        }
    }

    #[must_use]
    pub fn failure(message: impl Into<String>) -> Self {
        Self {
            stdout: String::new(),
            stderr: format!("{}\n", message.into()),
            exit_code: 1,
        }
    }
}
