use crate::{
    command::Command,
    lesson::{Completion, Lesson, Track, initial_state},
};

pub(super) fn file_one_level_up() -> Lesson {
    Lesson {
        id: "file-one-level-up",
        track: Track::Practice,
        title: "Plik piętro wyżej",
        introduction: "Możesz odwoływać się do plików poza bieżącym katalogiem.",
        goal: "Będąc w projekt/dane, utwórz README.txt w katalogu projekt, nie zmieniając katalogu roboczego.",
        success_message: "README.txt jest w katalogu projekt, a katalog roboczy nie zmienił się.",
        commands: &["touch", ".."],
        hints: &[
            "Dwie kropki oznaczają katalog nadrzędny.",
            "Podaj ścieżkę do pliku bezpośrednio poleceniu, które go tworzy.",
            "Wykonaj polecenie z katalogu projekt/dane.",
        ],
        example_commands: &["touch ../README.txt"],
        initial_state: || {
            initial_state()
                .with_home_directory("projekt")
                .with_home_directory("projekt/dane")
                .starting_in("projekt/dane")
        },
        completion: Completion::FileSystem(|fs| {
            !fs.changed_directory() && fs.is_file("/home/learner/projekt/README.txt")
        }),
    }
}

const CONFIG: &str = "[aplikacja]\ntryb=testowy\n";
const HIDDEN_CONFIG: &str = "/home/learner/.ustawienia.ini";

pub(super) fn hidden_config() -> Lesson {
    Lesson {
        id: "hide-configuration",
        track: Track::Practice,
        title: "Ukryta konfiguracja",
        introduction: "Nazwa zaczynająca się od kropki oznacza w Linuksie plik ukryty.",
        goal: "Zmień nazwę ustawienia.ini na .ustawienia.ini, a potem pokaż, że plik nadal jest w katalogu.",
        success_message: "Plik jest ukryty, zachował treść i pojawił się na liście.",
        commands: &["mv", "ls -a"],
        hints: &[
            "Zmiana nazwy pliku powinna zachować jego zawartość.",
            "Zwykła lista pomija ukryte pliki. Opcja -a pokazuje wszystkie wpisy.",
            "Najpierw zmień nazwę, a potem wyświetl listę.",
        ],
        example_commands: &["mv ustawienia.ini .ustawienia.ini", "ls -a"],
        initial_state: || initial_state().with_home_file("ustawienia.ini", CONFIG),
        completion: Completion::Steps(&[|fs, command, stdout| {
            let (Command::Ls(path) | Command::LsAll(path)) = command else {
                return false;
            };
            let path = fs.resolve(path.as_deref().unwrap_or("."));
            matches!(path.as_str(), "/home/learner" | HIDDEN_CONFIG)
                && !fs.exists("/home/learner/ustawienia.ini")
                && fs.file_contents(HIDDEN_CONFIG) == Some(CONFIG)
                && stdout
                    .split_whitespace()
                    .any(|entry| entry == ".ustawienia.ini")
        }]),
    }
}

pub(super) fn find_logs() -> Lesson {
    Lesson {
        id: "find-log-files",
        track: Track::Practice,
        title: "Szukaj po nazwie",
        introduction: "W drzewie projektów są logi na kilku poziomach.",
        goal: "W drzewie projekty znajdź wyłącznie zwykłe pliki kończące się na .log. Jeden z katalogów też kończy się na .log.",
        success_message: "Wynik zawiera wszystkie pliki .log i pomija katalog o tym samym rozszerzeniu.",
        commands: &["find -type f -name"],
        hints: &[
            "Wyszukiwanie może objąć cały katalog i wszystkie jego podkatalogi.",
            "Połącz filtr zwykłych plików z filtrem nazwy. Gwiazdka oznacza dowolny początek nazwy.",
            "Szukaj od katalogu projekty i sprawdź rozszerzenie.",
        ],
        example_commands: &["find projekty -type f -name '*.log'"],
        initial_state: || {
            initial_state()
                .with_home_directory("projekty")
                .with_home_directory("projekty/api")
                .with_home_directory("projekty/cache.log")
                .with_home_file("projekty/app.log", "INFO Start aplikacji\n")
                .with_home_file("projekty/api/build.log", "INFO Start budowania\n")
                .with_home_file(
                    "projekty/cache.log/odczyt.txt",
                    "Katalog pamięci podręcznej\n",
                )
        },
        completion: Completion::Steps(&[|fs, command, stdout| {
            if !matches!(command, Command::Find { .. }) {
                return false;
            }
            let mut paths: Vec<_> = stdout.lines().map(|line| fs.resolve(line)).collect();
            paths.sort_unstable();
            paths
                == [
                    "/home/learner/projekty/api/build.log",
                    "/home/learner/projekty/app.log",
                ]
        }]),
    }
}

const BUILD_DIR: &str = "/home/learner/logs/ci/ostatni";
const BUILD_LOG: &str = "/home/learner/logs/ci/ostatni/build.log";
const BUILD_ERRORS: &str = "ERROR Nie znaleziono modułu config\nERROR Kompilacja przerwana\n";
const BUILD_CONTENTS: &str = "INFO Rozpoczęto kompilację\nWARNING Pominięto test opcjonalny\nERROR Nie znaleziono modułu config\nINFO Zapisano wynik\nERROR Kompilacja przerwana\n";

pub(super) fn build_failure() -> Lesson {
    Lesson {
        id: "why-build-failed",
        track: Track::Final,
        title: "Dlaczego build padł?",
        introduction: "Odszukaj log z ostatniej kompilacji, a potem oddziel błędy od pozostałych komunikatów.",
        goal: "W katalogu logs znajdź build.log, nawet jeśli nie leży bezpośrednio w tym katalogu. Wyświetl wszystkie wiersze zawierające ERROR. Nie zmieniaj oryginalnego logu.",
        success_message: "Log został odnaleziony, wyświetlono wszystkie błędy, a oryginał pozostał bez zmian.",
        commands: &["find", "grep", "ls"],
        hints: &[
            "Najpierw ustal, w którym podkatalogu jest plik.",
            "Gdy poznasz ścieżkę, odfiltruj komunikaty w logu poleceniem do wyszukiwania tekstu.",
            "Wykonaj wyszukiwanie i użyj znalezionej ścieżki.",
        ],
        example_commands: &[
            "find logs -type f -name build.log",
            "grep ERROR logs/ci/ostatni/build.log",
        ],
        initial_state: || {
            initial_state()
                .with_home_directory("logs")
                .with_home_directory("logs/ci")
                .with_home_directory("logs/ci/ostatni")
                .with_home_file(BUILD_LOG, BUILD_CONTENTS)
                .with_home_file("logs/app.log", "INFO Uruchomiono usługę\n")
        },
        completion: Completion::Steps(&[
            |fs, command, stdout| match command {
                Command::Find { .. } => stdout.lines().any(|line| fs.resolve(line) == BUILD_LOG),
                Command::Ls(path) | Command::LsAll(path) => {
                    let listed = fs.resolve(path.as_deref().unwrap_or("."));
                    matches!(listed.as_str(), BUILD_DIR | BUILD_LOG)
                        && stdout.split_whitespace().any(|entry| entry == "build.log")
                }
                _ => false,
            },
            |fs, command, stdout| {
                matches!(command, Command::Grep(_, path) if fs.resolve(path) == BUILD_LOG)
                    && fs.file_contents(BUILD_LOG) == Some(BUILD_CONTENTS)
                    && stdout == BUILD_ERRORS
            },
        ]),
    }
}
