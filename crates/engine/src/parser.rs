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
    let parts: Vec<_> = trimmed.split_whitespace().collect();
    if let ["find", arguments @ ..] = parts.as_slice() {
        return parse_find(arguments)
            .ok_or_else(|| "find: użyj find KATALOG [-type f] [-name NAZWA lub *.SUFIKS]".into());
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

    match parts.as_slice() {
        ["pwd"] => Ok(Command::Pwd),
        ["ls"] => Ok(Command::Ls(None)),
        ["ls", "-a"] => Ok(Command::LsAll(None)),
        ["ls", "-a", path] | ["ls", path, "-a"] if !path.starts_with('-') => {
            Ok(Command::LsAll(Some((*path).into())))
        }
        ["ls", path] if !path.starts_with('-') => Ok(Command::Ls(Some((*path).into()))),
        ["cd", path] => Ok(Command::Cd((*path).into())),
        ["mkdir", path] => Ok(Command::Mkdir((*path).into())),
        ["touch", path] => Ok(Command::Touch((*path).into())),
        ["cat", path] => Ok(Command::Cat((*path).into())),
        ["cp", source, target] if !source.starts_with('-') && !target.starts_with('-') => {
            Ok(Command::Cp((*source).into(), (*target).into()))
        }
        ["mv", source, target] if !source.starts_with('-') && !target.starts_with('-') => {
            Ok(Command::Mv((*source).into(), (*target).into()))
        }
        ["grep", pattern, path] if !pattern.starts_with('-') && !path.starts_with('-') => {
            Ok(Command::Grep((*pattern).into(), (*path).into()))
        }
        [name, ..]
            if !matches!(
                *name,
                "pwd" | "ls" | "cd" | "mkdir" | "touch" | "cat" | "cp" | "mv" | "grep"
            ) =>
        {
            Err(format!("Nieznane polecenie: {name}"))
        }
        [name, ..] => Err(format!("Nieprawidłowe argumenty polecenia: {name}")),
        [] => unreachable!("empty input was handled above"),
    }
}

fn parse_find(arguments: &[&str]) -> Option<Command> {
    let [path, filters @ ..] = arguments else {
        return None;
    };
    if path.starts_with('-') || path.chars().any(|c| UNSUPPORTED_SYNTAX.contains(&c)) {
        return None;
    }
    let mut files_only = false;
    let mut name = None;
    for pair in filters.chunks(2) {
        match pair {
            ["-type", "f"] if !files_only => files_only = true,
            ["-name", pattern] if name.is_none() => name = Some(parse_find_name(pattern)?.into()),
            _ => return None,
        }
    }
    Some(Command::Find {
        path: (*path).into(),
        files_only,
        name,
    })
}

fn parse_find_name(pattern: &str) -> Option<&str> {
    let name = pattern
        .strip_prefix('\'')
        .and_then(|value| value.strip_suffix('\''))
        .or_else(|| {
            pattern
                .strip_prefix('"')
                .and_then(|value| value.strip_suffix('"'))
        })
        .unwrap_or(pattern);
    let literal = name.strip_prefix('*').unwrap_or(name);
    (!name.is_empty()
        && literal
            .chars()
            .all(|c| c.is_alphanumeric() || "._-".contains(c)))
    .then_some(name)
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

    #[test]
    fn parses_practice_flags_without_enabling_general_shell_syntax() {
        assert_eq!(parse("ls -a"), Ok(Command::LsAll(None)));
        assert_eq!(parse("ls . -a"), Ok(Command::LsAll(Some(".".into()))));
        assert_eq!(
            parse("mv ustawienia.ini .ustawienia.ini"),
            Ok(Command::Mv(
                "ustawienia.ini".into(),
                ".ustawienia.ini".into()
            ))
        );
        for input in [
            "find projekty -type f -name '*.log'",
            "find projekty -name \"*.log\" -type f",
            "find projekty -type f -name *.log",
        ] {
            assert_eq!(
                parse(input),
                Ok(Command::Find {
                    path: "projekty".into(),
                    files_only: true,
                    name: Some("*.log".into()),
                })
            );
        }
        for input in [
            "find projekty -name",
            "find projekty -type d",
            "find projekty -type f -type f",
            "find projekty -name '*.log' -exec",
            "find projekty -name '*.log' | cat",
            "find projekty -name 'a*log'",
            "ls -l",
            "mv -f a b",
            "ls *.log",
        ] {
            assert!(parse(input).is_err(), "{input}");
        }
    }
}
