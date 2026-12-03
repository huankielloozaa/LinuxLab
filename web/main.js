import init, { WasmSession } from "./pkg/linux_lab_wasm.js";

const elements = {
  lessonSelect: document.querySelector("#lesson-select"),
  title: document.querySelector("#lesson-title"),
  introduction: document.querySelector("#lesson-introduction"),
  goal: document.querySelector("#lesson-goal"),
  hint: document.querySelector("#hint"),
  hintButton: document.querySelector("#hint-button"),
  resetButton: document.querySelector("#reset-button"),
  terminal: document.querySelector("#terminal"),
  output: document.querySelector("#terminal-output"),
  form: document.querySelector("#terminal-form"),
  input: document.querySelector("#command-input"),
  prompt: document.querySelector("#prompt"),
  completion: document.querySelector("#completion"),
  completionMessage: document.querySelector("#completion-message"),
};

await init();
const session = new WasmSession();
let lesson;
const history = [];
let historyIndex = 0;
let hintIndex = 0;

renderLesson();
elements.lessonSelect.disabled = false;
elements.input.focus();

function renderLesson() {
  lesson = JSON.parse(session.lesson_json);
  elements.lessonSelect.value = lesson.id;
  elements.title.textContent = lesson.title;
  elements.introduction.textContent = lesson.introduction;
  elements.goal.textContent = lesson.goal;
  elements.completionMessage.textContent = lesson.success_message;
}

function displayPath(path) {
  return path === "/home/learner" ? "~" : path.replace("/home/learner", "~");
}

function appendLine(text, className = "") {
  if (!text) return;
  const line = document.createElement("pre");
  line.className = className;
  line.textContent = text.replace(/\n$/, "");
  elements.output.append(line);
}

function renderStatus(result) {
  elements.prompt.textContent = `learner@lab:${displayPath(result.cwd)}$`;
  appendLine(result.stdout, "stdout");
  appendLine(result.stderr, "stderr");
  elements.completion.hidden = !result.complete;
  elements.terminal.scrollTop = elements.terminal.scrollHeight;
}

elements.form.addEventListener("submit", (event) => {
  event.preventDefault();
  const command = elements.input.value.trim();
  if (!command) return;
  appendLine(`${elements.prompt.textContent} ${command}`, "command");
  history.push(command);
  historyIndex = history.length;
  elements.input.value = "";
  renderStatus(JSON.parse(session.execute(command)));
  elements.input.focus();
});

elements.input.addEventListener("keydown", (event) => {
  if (event.key === "ArrowUp" && historyIndex > 0) {
    event.preventDefault();
    historyIndex -= 1;
    elements.input.value = history[historyIndex];
  }
  if (event.key === "ArrowDown") {
    event.preventDefault();
    historyIndex = Math.min(history.length, historyIndex + 1);
    elements.input.value = history[historyIndex] ?? "";
  }
});

function showHint() {
  elements.hint.hidden = false;
  const visibleHint = Math.min(hintIndex + 1, lesson.hints.length);
  elements.hint.innerHTML = `<span>Wskazówka ${visibleHint}/${lesson.hints.length}</span><p></p>`;
  elements.hint.querySelector("p").textContent = lesson.hints[hintIndex];
  hintIndex = Math.min(lesson.hints.length - 1, hintIndex + 1);
  elements.input.focus();
}

function clearSession(result) {
  elements.output.replaceChildren();
  elements.hint.hidden = true;
  hintIndex = 0;
  history.length = 0;
  historyIndex = 0;
  elements.input.value = "";
  renderStatus(result);
}

function reset() {
  clearSession(JSON.parse(session.reset()));
  appendLine("Sesja została zresetowana.", "system-message");
  elements.input.focus();
}

elements.lessonSelect.addEventListener("change", () => {
  const status = session.select_lesson(elements.lessonSelect.value);
  renderLesson();
  if (status !== undefined) clearSession(JSON.parse(status));
});
elements.hintButton.addEventListener("click", showHint);
elements.resetButton.addEventListener("click", reset);
document.addEventListener("keydown", (event) => {
  if (event.altKey && event.key.toLowerCase() === "h") {
    event.preventDefault();
    showHint();
  }
  if (event.altKey && event.key.toLowerCase() === "r") {
    event.preventDefault();
    reset();
  }
});
