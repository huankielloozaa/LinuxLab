use crate::{command::Command, virtual_fs::VirtualFs};

type Observation = fn(&VirtualFs, &Command, &str) -> bool;

#[derive(Debug, Clone)]
pub enum Completion {
    FileSystem(fn(&VirtualFs) -> bool),
    Output {
        command: fn(&Command) -> bool,
        stdout: &'static str,
    },
    Steps(&'static [Observation]),
}

#[derive(Debug, Clone, Copy)]
pub enum Track {
    Lesson,
    Practice,
    Final,
}

impl Track {
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Lesson => "lesson",
            Self::Practice => "practice",
            Self::Final => "final",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Lesson {
    pub id: &'static str,
    pub track: Track,
    pub title: &'static str,
    pub introduction: &'static str,
    pub goal: &'static str,
    pub success_message: &'static str,
    pub hints: &'static [&'static str],
    pub example_commands: &'static [&'static str],
    pub commands: &'static [&'static str],
    pub initial_state: fn() -> VirtualFs,
    pub completion: Completion,
}

#[must_use]
pub fn lessons() -> [Lesson; 12] {
    [
        lesson_one(),
        lesson_two(),
        lesson_three(),
        navigation(),
        directory_listing(),
        read_instruction(),
        organize_notes(),
        archive_report(),
        crate::practice::file_one_level_up(),
        crate::practice::hidden_config(),
        crate::practice::find_logs(),
        crate::practice::build_failure(),
    ]
}

#[must_use]
pub fn lesson_one() -> Lesson {
    Lesson {
        id: "create-linux-notes",
        track: Track::Lesson,
        title: "Pliki i katalogi",
        introduction: "Pracujesz w bezpiecznym, wirtualnym systemie plików. Polecenia nie dotykają plików na Twoim komputerze.",
        goal: "Utwórz plik notatki/linux.txt",
        success_message: "Plik notatki/linux.txt istnieje.",
        commands: &["mkdir", "touch"],
        hints: &[
            "Najpierw utwórz katalog poleceniem mkdir.",
            "Plik utworzysz poleceniem touch. Możesz podać ścieżkę względną albo bezwzględną.",
            "Wpisz kolejno te dwa polecenia.",
        ],
        example_commands: &["mkdir notatki", "touch notatki/linux.txt"],
        initial_state,
        completion: Completion::FileSystem(|fs| fs.is_file("/home/learner/notatki/linux.txt")),
    }
}

pub(crate) fn initial_state() -> VirtualFs {
    VirtualFs::new("/home/learner")
}

const NOTES: &str = "Linux Lab\nĆwiczę pracę z plikami w terminalu.\n";

#[must_use]
pub fn lesson_two() -> Lesson {
    Lesson {
        id: "copy-linux-notes",
        track: Track::Lesson,
        title: "Kopiowanie plików",
        introduction: "W katalogu domowym jest plik linux.txt. Zrób jego kopię pod nową nazwą. Poleceniem cat możesz sprawdzić zawartość obu plików.",
        goal: "Skopiuj linux.txt do linux-kopia.txt w katalogu domowym i zachowaj oryginał.",
        success_message: "Kopia ma tę samą treść co oryginał. Oba pliki są w katalogu domowym.",
        commands: &["cp", "cat"],
        hints: &[
            "Poleceniem ls sprawdzisz, jakie pliki są w bieżącym katalogu.",
            "Polecenie cp przyjmuje najpierw ścieżkę źródła, a potem ścieżkę kopii.",
            "Wpisz to polecenie w katalogu domowym.",
        ],
        example_commands: &["cp linux.txt linux-kopia.txt"],
        initial_state: || initial_state().with_home_file("linux.txt", NOTES),
        completion: Completion::FileSystem(|fs| {
            fs.file_contents("/home/learner/linux.txt") == Some(NOTES)
                && fs.file_contents("/home/learner/linux-kopia.txt") == Some(NOTES)
        }),
    }
}

const LOG: &str = "INFO Uruchomiono usługę\nERROR Brak dostępu do pliku\nWARN Kończy się miejsce\nERROR Nie zapisano raportu\nINFO Zakończono pracę\n";

#[must_use]
pub fn lesson_three() -> Lesson {
    Lesson {
        id: "search-error-log",
        track: Track::Lesson,
        title: "Szukanie w tekście",
        introduction: "W katalogu domowym jest dziennik.txt. Zawiera komunikaty informacyjne, ostrzeżenia i błędy. Użyj grep, żeby wyświetlić tylko błędy.",
        goal: "Wyświetl wszystkie wiersze z dziennik.txt zawierające ERROR.",
        success_message: "Terminal wyświetlił oba wiersze z błędami.",
        commands: &["grep", "cat"],
        hints: &[
            "Poleceniem cat możesz najpierw podejrzeć cały dziennik.",
            "Po grep podaj szukany tekst, a potem nazwę pliku. Wielkość liter ma znaczenie.",
            "Wpisz to polecenie w katalogu domowym.",
        ],
        example_commands: &["grep ERROR dziennik.txt"],
        initial_state: || initial_state().with_home_file("dziennik.txt", LOG),
        completion: Completion::Output {
            command: |command| matches!(command, Command::Grep(..)),
            stdout: "ERROR Brak dostępu do pliku\nERROR Nie zapisano raportu\n",
        },
    }
}

fn navigation() -> Lesson {
    Lesson {
        id: "navigate-to-archive",
        track: Track::Lesson,
        title: "Zmiana katalogu",
        introduction: "Katalog archiwum znajduje się w katalogu projekty. Polecenie pwd pokaże Ci, gdzie jesteś.",
        goal: "Przejdź do katalogu projekty/archiwum.",
        success_message: "Jesteś w katalogu /home/learner/projekty/archiwum.",
        commands: &["cd", "pwd"],
        hints: &[
            "Poleceniem ls możesz sprawdzić, jakie katalogi masz do dyspozycji.",
            "cd zmienia bieżący katalog. Możesz przejść po jednym poziomie albo podać całą ścieżkę.",
            "Wpisz to polecenie w katalogu domowym.",
        ],
        example_commands: &["cd projekty/archiwum"],
        initial_state: || {
            initial_state()
                .with_home_directory("projekty")
                .with_home_directory("projekty/archiwum")
        },
        completion: Completion::FileSystem(|fs| {
            fs.current_dir() == "/home/learner/projekty/archiwum"
        }),
    }
}

fn directory_listing() -> Lesson {
    Lesson {
        id: "list-documents",
        track: Track::Lesson,
        title: "Listowanie plików",
        introduction: "W katalogu dokumenty czekają dwa pliki. Polecenie ls potrafi wyświetlić zawartość wskazanego katalogu.",
        goal: "Wyświetl listę plików w katalogu dokumenty.",
        success_message: "Na liście są oba pliki: plan.txt i spis.txt.",
        commands: &["ls", "cd"],
        hints: &[
            "Samo ls pokazuje zawartość bieżącego katalogu.",
            "Możesz podać nazwę katalogu bezpośrednio po ls.",
            "Wpisz to polecenie w katalogu domowym.",
        ],
        example_commands: &["ls dokumenty"],
        initial_state: || {
            initial_state()
                .with_home_directory("dokumenty")
                .with_home_file("dokumenty/plan.txt", "Plan pracy\n")
                .with_home_file("dokumenty/spis.txt", "Spis plików\n")
        },
        completion: Completion::Output {
            command: |command| matches!(command, Command::Ls(_)),
            stdout: "plan.txt  spis.txt\n",
        },
    }
}

const INSTRUCTION: &str =
    "1. Sprawdź bieżący katalog poleceniem pwd.\n2. Wyświetl listę plików poleceniem ls.\n";

fn read_instruction() -> Lesson {
    Lesson {
        id: "read-instructions",
        track: Track::Lesson,
        title: "Odczyt pliku",
        introduction: "W katalogu start jest krótka instrukcja. Wyświetl całą jej treść w terminalu.",
        goal: "Odczytaj plik start/instrukcja.txt.",
        success_message: "Terminal wyświetlił całą instrukcję.",
        commands: &["cat", "ls"],
        hints: &[
            "ls pokaże nazwę pliku. Żeby poznać jego treść, użyj cat.",
            "Po cat podaj ścieżkę do pliku.",
            "Wpisz to polecenie w katalogu domowym.",
        ],
        example_commands: &["cat start/instrukcja.txt"],
        initial_state: || {
            initial_state()
                .with_home_directory("start")
                .with_home_file("start/instrukcja.txt", INSTRUCTION)
        },
        completion: Completion::Output {
            command: |command| matches!(command, Command::Cat(_)),
            stdout: INSTRUCTION,
        },
    }
}

fn organize_notes() -> Lesson {
    Lesson {
        id: "organize-course-notes",
        track: Track::Lesson,
        title: "Układ notatek",
        introduction: "Przygotuj osobne miejsce na notatki z kursu. Najpierw zbuduj strukturę katalogów, potem dodaj pliki.",
        goal: "Utwórz kurs/lekcje, a w nim pliki terminal.txt oraz pliki.txt.",
        success_message: "Oba pliki są w katalogu kurs/lekcje.",
        commands: &["mkdir", "touch", "cd"],
        hints: &[
            "Utwórz katalog nadrzędny kurs przed utworzeniem w nim katalogu lekcje.",
            "Po utworzeniu katalogów możesz wejść do kurs/lekcje i użyć touch.",
            "Wpisz te polecenia w podanej kolejności.",
        ],
        example_commands: &[
            "mkdir kurs",
            "mkdir kurs/lekcje",
            "cd kurs/lekcje",
            "touch terminal.txt",
            "touch pliki.txt",
        ],
        initial_state,
        completion: Completion::FileSystem(|fs| {
            fs.is_file("/home/learner/kurs/lekcje/terminal.txt")
                && fs.is_file("/home/learner/kurs/lekcje/pliki.txt")
        }),
    }
}

const REPORT: &str = "Raport Linux Lab\nWszystkie ćwiczenia ukończone.\n";

fn archive_report() -> Lesson {
    Lesson {
        id: "archive-a-report",
        track: Track::Lesson,
        title: "Kopia w katalogu",
        introduction: "W katalogu domowym masz plik raport.txt i pusty katalog archiwum. Skopiuj raport do archiwum pod tą samą nazwą.",
        goal: "Utwórz archiwum/raport.txt z treścią pliku raport.txt i zachowaj oryginał.",
        success_message: "Raport jest w archiwum i nadal istnieje w katalogu domowym.",
        commands: &["cp", "ls"],
        hints: &[
            "W poleceniu cp najpierw podaj plik źródłowy, potem cel.",
            "Jeśli celem jest istniejący katalog, cp zachowa nazwę pliku.",
            "Wpisz to polecenie w katalogu domowym.",
        ],
        example_commands: &["cp raport.txt archiwum/"],
        initial_state: || {
            initial_state()
                .with_home_directory("archiwum")
                .with_home_file("raport.txt", REPORT)
        },
        completion: Completion::FileSystem(|fs| {
            fs.file_contents("/home/learner/raport.txt") == Some(REPORT)
                && fs.file_contents("/home/learner/archiwum/raport.txt") == Some(REPORT)
        }),
    }
}
