use crate::command::Command;

const UNSUPPORTED_SYNTAX: [char; 8] = ['|', '>', '<', ';', '&', '\'', '"', '*'];

/// Parse the deliberately small MVP command language.
///
/// # Errors
///
/// Returns a user-facing Polish message for empty input, unsupported syntax,
/// unknown commands, or an invalid number of arguments.
pub fn parse(input: &str) -> Result<Command, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Wpisz polecenie.".into());
    }
    if trimmed
        .chars()
        .any(|character| UNSUPPORTED_SYNTAX.contains(&character))
    {
        return Err(
            "Ta składnia nie jest jeszcze obsługiwana. Linux Lab MVP nie jest pełnym Bashem."
                .into(),
        );
    }

    let parts: Vec<_> = trimmed.split_whitespace().collect();
    match parts.as_slice() {
        ["pwd"] => Ok(Command::Pwd),
        ["ls"] => Ok(Command::Ls(None)),
        ["ls", path] => Ok(Command::Ls(Some((*path).into()))),
        ["cd", path] => Ok(Command::Cd((*path).into())),
        ["mkdir", path] => Ok(Command::Mkdir((*path).into())),
        ["touch", path] => Ok(Command::Touch((*path).into())),
        ["cat", path] => Ok(Command::Cat((*path).into())),
        ["cp", source, target] if !source.starts_with('-') && !target.starts_with('-') => {
            Ok(Command::Cp((*source).into(), (*target).into()))
        }
        ["grep", pattern, path] if !pattern.starts_with('-') && !path.starts_with('-') => {
            Ok(Command::Grep((*pattern).into(), (*path).into()))
        }
        [name, ..]
            if !matches!(
                *name,
                "pwd" | "ls" | "cd" | "mkdir" | "touch" | "cat" | "cp" | "grep"
            ) =>
        {
            Err(format!("Nieznane polecenie: {name}"))
        }
        [name, ..] => Err(format!("Nieprawidłowe argumenty polecenia: {name}")),
        [] => unreachable!("empty input was handled above"),
    }
}

#[cfg(test)]
mod tests {
    use super::parse;
    use crate::command::Command;

    #[test]
    fn parses_supported_commands() {
        assert_eq!(parse("pwd"), Ok(Command::Pwd));
        assert_eq!(parse("ls .."), Ok(Command::Ls(Some("..".into()))));
        assert_eq!(parse("touch ./a"), Ok(Command::Touch("./a".into())));
        assert_eq!(
            parse("cp ./a /home/learner/b"),
            Ok(Command::Cp("./a".into(), "/home/learner/b".into()))
        );
        for input in ["cp", "cp a", "cp a b c", "cp -r a"] {
            assert_eq!(
                parse(input),
                Err("Nieprawidłowe argumenty polecenia: cp".into())
            );
        }
        assert_eq!(
            parse("grep ERROR ./dziennik.txt"),
            Ok(Command::Grep("ERROR".into(), "./dziennik.txt".into()))
        );
        for input in ["grep ERROR", "grep -i ERROR", "grep ERROR a b"] {
            assert_eq!(
                parse(input),
                Err("Nieprawidłowe argumenty polecenia: grep".into())
            );
        }
    }

    #[test]
    fn explains_unsupported_syntax_and_unknown_commands() {
        assert!(
            parse("ls | cat")
                .unwrap_err()
                .contains("nie jest pełnym Bashem")
        );
        assert_eq!(parse("echo hi"), Err("Nieznane polecenie: echo".into()));
        assert_eq!(
            parse("pwd now"),
            Err("Nieprawidłowe argumenty polecenia: pwd".into())
        );
    }
}
