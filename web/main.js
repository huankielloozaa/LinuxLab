import init, { WasmSession } from "./pkg/linux_lab_wasm.js";

const elements = {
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
};

await init();
const session = new WasmSession();
const lesson = JSON.parse(session.lesson_json);
const history = [];
let historyIndex = 0;
let hintIndex = 0;

elements.title.textContent = lesson.title;
elements.introduction.textContent = lesson.introduction;
elements.goal.textContent = lesson.goal;
elements.input.focus();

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
  if (result.complete) {
    elements.completion.hidden = false;
    elements.completion.focus({ preventScroll: true });
  }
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

function reset() {
  const result = JSON.parse(session.reset());
  elements.output.replaceChildren();
  elements.completion.hidden = true;
  elements.hint.hidden = true;
  hintIndex = 0;
  history.length = 0;
  historyIndex = 0;
  appendLine("Sesja została zresetowana.", "system-message");
  renderStatus(result);
  elements.input.focus();
}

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
