use crate::virtual_fs::VirtualFs;

#[derive(Debug, Clone)]
pub struct Lesson {
    pub id: &'static str,
    pub title: &'static str,
    pub introduction: &'static str,
    pub goal: &'static str,
    pub success_message: &'static str,
    pub hints: &'static [&'static str],
    pub initial_state: fn() -> VirtualFs,
    pub completion: fn(&VirtualFs) -> bool,
}

#[must_use]
pub fn lesson_one() -> Lesson {
    Lesson {
        id: "create-linux-notes",
        title: "Pliki i katalogi",
        introduction: "Pracujesz w bezpiecznym, wirtualnym systemie plików. Polecenia nie dotykają plików na Twoim komputerze.",
        goal: "Utwórz plik notatki/linux.txt",
        success_message: "Plik notatki/linux.txt istnieje.",
        hints: &[
            "Najpierw utwórz katalog poleceniem mkdir.",
            "Plik utworzysz poleceniem touch. Możesz podać ścieżkę względną albo bezwzględną.",
            "Jedna z poprawnych sekwencji to: mkdir notatki, a potem touch notatki/linux.txt.",
        ],
        initial_state,
        completion: |fs| fs.is_file("/home/learner/notatki/linux.txt"),
    }
}

fn initial_state() -> VirtualFs {
    VirtualFs::new("/home/learner")
}

const NOTES: &str = "Linux Lab\nĆwiczę pracę z plikami w terminalu.\n";

#[must_use]
pub fn lesson_two() -> Lesson {
    Lesson {
        id: "copy-linux-notes",
        title: "Kopiowanie plików",
        introduction: "W katalogu domowym jest plik linux.txt. Zrób jego kopię pod nową nazwą. Poleceniem cat możesz sprawdzić zawartość obu plików.",
        goal: "Skopiuj linux.txt do linux-kopia.txt w katalogu domowym i zachowaj oryginał.",
        success_message: "Kopia ma tę samą treść co oryginał. Oba pliki są w katalogu domowym.",
        hints: &[
            "Poleceniem ls sprawdzisz, jakie pliki są w bieżącym katalogu.",
            "Polecenie cp przyjmuje najpierw ścieżkę źródła, a potem ścieżkę kopii.",
            "W katalogu domowym wpisz: cp linux.txt linux-kopia.txt.",
        ],
        initial_state: || initial_state().with_home_file("linux.txt", NOTES),
        completion: |fs| {
            fs.file_contents("/home/learner/linux.txt") == Some(NOTES)
                && fs.file_contents("/home/learner/linux-kopia.txt") == Some(NOTES)
        },
    }
}
