use crate::virtual_fs::VirtualFs;

#[derive(Debug, Clone)]
pub struct Lesson {
    pub id: &'static str,
    pub title: &'static str,
    pub introduction: &'static str,
    pub goal: &'static str,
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
