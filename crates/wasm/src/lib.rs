use linux_lab_engine::{Session, command::CommandOutput, lesson::lessons};
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[derive(Serialize)]
struct BrowserCommandResult<'a> {
    stdout: &'a str,
    stderr: &'a str,
    exit_code: i32,
    cwd: &'a str,
    complete: bool,
}

#[derive(Serialize)]
struct BrowserLesson<'a> {
    id: &'a str,
    title: &'a str,
    introduction: &'a str,
    goal: &'a str,
    success_message: &'a str,
    hints: &'a [&'a str],
    example_commands: &'a [&'a str],
    commands: &'a [&'a str],
}

#[derive(Serialize)]
struct BrowserLessonLink {
    id: &'static str,
    title: &'static str,
    track: &'static str,
}

#[wasm_bindgen]
pub struct WasmSession {
    inner: Session,
}

impl Default for WasmSession {
    fn default() -> Self {
        Self::new()
    }
}

#[wasm_bindgen]
impl WasmSession {
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new() -> Self {
        Self {
            inner: Session::new(),
        }
    }

    /// Execute one simulated command and return a small JSON transport object.
    ///
    /// # Panics
    ///
    /// Panics only if serialization of the fixed, string-based transport object fails.
    #[must_use]
    pub fn execute(&mut self, input: &str) -> String {
        let CommandOutput {
            stdout,
            stderr,
            exit_code,
        } = self.inner.execute(input);
        serde_json::to_string(&BrowserCommandResult {
            stdout: &stdout,
            stderr: &stderr,
            exit_code,
            cwd: self.inner.current_dir(),
            complete: self.inner.is_complete(),
        })
        .expect("serializing a command result cannot fail")
    }

    pub fn reset(&mut self) -> String {
        self.inner.reset();
        self.status_json()
    }

    pub fn select_lesson(&mut self, id: &str) -> Option<String> {
        self.inner.select_lesson(id).then(|| self.status_json())
    }

    #[wasm_bindgen(getter)]
    /// Return the ordered lesson titles and IDs for the lesson picker.
    ///
    /// # Panics
    ///
    /// Panics only if serialization of the static lesson list fails.
    #[must_use]
    pub fn lessons_json(&self) -> String {
        let links = lessons().map(|lesson| BrowserLessonLink {
            id: lesson.id,
            title: lesson.title,
            track: lesson.track.id(),
        });
        serde_json::to_string(&links).expect("serializing lesson links cannot fail")
    }

    #[wasm_bindgen(getter)]
    /// Return the lesson data consumed by the thin browser view.
    ///
    /// # Panics
    ///
    /// Panics only if serialization of the static lesson data fails.
    #[must_use]
    pub fn lesson_json(&self) -> String {
        let lesson = self.inner.lesson();
        serde_json::to_string(&BrowserLesson {
            id: lesson.id,
            title: lesson.title,
            introduction: lesson.introduction,
            goal: lesson.goal,
            success_message: lesson.success_message,
            hints: lesson.hints,
            example_commands: lesson.example_commands,
            commands: lesson.commands,
        })
        .expect("serializing lesson data cannot fail")
    }

    fn status_json(&self) -> String {
        serde_json::to_string(&BrowserCommandResult {
            stdout: "",
            stderr: "",
            exit_code: 0,
            cwd: self.inner.current_dir(),
            complete: self.inner.is_complete(),
        })
        .expect("serializing session status cannot fail")
    }
}
