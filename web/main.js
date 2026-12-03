import init, { WasmSession } from "./pkg/linux_lab_wasm.js";

const elements = {
  lessonNav: document.querySelector("#lesson-nav"),
  lessonPicker: document.querySelector("#lesson-picker"),
  lessonSummary: document.querySelector("#lesson-summary"),
  progress: document.querySelector("#course-progress"),
  progressCount: document.querySelector("#progress-count"),
  title: document.querySelector("#lesson-title"),
  introduction: document.querySelector("#lesson-introduction"),
  goal: document.querySelector("#lesson-goal"),
  commands: document.querySelector("#lesson-commands"),
  hint: document.querySelector("#hint"),
  hintCount: document.querySelector("#hint-count"),
  hintText: document.querySelector("#hint-text"),
  hintExample: document.querySelector("#hint-example"),
  hintCode: document.querySelector("#hint-code"),
  hintButton: document.querySelector("#hint-button"),
  resetButton: document.querySelector("#reset-button"),
  terminal: document.querySelector("#terminal"),
  output: document.querySelector("#terminal-output"),
  form: document.querySelector("#terminal-form"),
  input: document.querySelector("#command-input"),
  prompt: document.querySelector("#prompt"),
  completion: document.querySelector("#completion"),
  completionMessage: document.querySelector("#completion-message"),
  nextLesson: document.querySelector("#next-lesson"),
};

await init();
const session = new WasmSession();
const narrowLayout = window.matchMedia("(max-width: 64rem)");
const lessonList = JSON.parse(session.lessons_json);
const lessonButtons = lessonList.map(createLessonButton);
const completed = new Set();
let lesson;
let activeIndex = 0;
const history = [];
let historyIndex = 0;
let hintIndex = 0;

renderLesson();
renderProgress();
elements.lessonNav.append(...lessonButtons);
syncPicker();
narrowLayout.addEventListener("change", syncPicker);
if (!narrowLayout.matches) elements.input.focus({ preventScroll: true });

function syncPicker() {
  elements.lessonPicker.open = !narrowLayout.matches;
}

function createLessonButton(entry, index) {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "lesson-tab";
  button.dataset.lesson = entry.id;
  button.setAttribute("aria-controls", "lesson-panel");

  const number = document.createElement("span");
  number.className = "lesson-number";
  number.textContent = String(index + 1).padStart(2, "0");
  number.setAttribute("aria-hidden", "true");
  const title = document.createElement("span");
  title.textContent = entry.title;
  const check = document.createElement("span");
  check.className = "lesson-check";
  check.textContent = "✓";
  check.setAttribute("role", "img");
  check.setAttribute("aria-label", "Ukończona");
  check.hidden = true;
  button.append(number, title, check);
  button.addEventListener("click", () => {
    selectLesson(entry.id);
    if (narrowLayout.matches) {
      elements.lessonPicker.open = false;
      elements.lessonSummary.focus();
    }
  });
  return button;
}

function renderProgress() {
  elements.progress.max = lessonList.length;
  elements.progress.value = completed.size;
  elements.progressCount.textContent = `${completed.size}/${lessonList.length}`;
  for (const button of lessonButtons) {
    button.querySelector(".lesson-check").hidden = !completed.has(button.dataset.lesson);
  }
}

function renderLesson() {
  lesson = JSON.parse(session.lesson_json);
  activeIndex = lessonList.findIndex(({ id }) => id === lesson.id);
  lessonButtons.forEach((button, index) => {
    button.setAttribute("aria-pressed", String(index === activeIndex));
  });
  elements.lessonSummary.textContent = `Lekcja ${activeIndex + 1} z ${lessonButtons.length} · ${lesson.title}`;
  elements.title.textContent = lesson.title;
  elements.introduction.textContent = lesson.introduction;
  elements.goal.textContent = lesson.goal;
  elements.commands.replaceChildren(...lesson.commands.map((command) => {
    const code = document.createElement("code");
    code.textContent = command;
    return code;
  }));
  elements.completionMessage.textContent = lesson.success_message;
  elements.nextLesson.hidden = activeIndex + 1 >= lessonList.length;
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
  if (result.complete && !completed.has(lesson.id)) {
    completed.add(lesson.id);
    renderProgress();
  }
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
  const lastHint = hintIndex === lesson.hints.length - 1;
  elements.hint.hidden = false;
  elements.hintCount.textContent = `Wskazówka ${hintIndex + 1}/${lesson.hints.length}`;
  elements.hintText.textContent = lesson.hints[hintIndex];
  elements.hintExample.hidden = !lastHint;
  elements.hintCode.textContent = lastHint ? lesson.example_commands.join("\n") : "";
  hintIndex = Math.min(lesson.hints.length - 1, hintIndex + 1);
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
  if (completed.delete(lesson.id)) renderProgress();
  appendLine("Sesja została zresetowana.", "system-message");
  elements.input.focus();
}

function selectLesson(id) {
  if (id === lesson.id) return;
  const status = session.select_lesson(id);
  if (status === undefined) return;
  renderLesson();
  clearSession(JSON.parse(status));
}
elements.hintButton.addEventListener("click", showHint);
elements.resetButton.addEventListener("click", reset);
elements.nextLesson.addEventListener("click", () => {
  const next = lessonList[activeIndex + 1];
  if (!next) return;
  selectLesson(next.id);
  if (narrowLayout.matches) {
    elements.title.focus();
  } else {
    elements.input.focus();
  }
});
window.addEventListener("keydown", (event) => {
  if (event.ctrlKey || event.metaKey || event.isComposing
      || event.getModifierState("AltGraph")) return;
  const key = /^[a-z]$/i.test(event.key) ? event.key.toLowerCase() : event.code;
  const altOnly = event.altKey && !event.shiftKey;
  const hintShortcut = altOnly && (key === "h" || key === "KeyH");
  const resetShortcut = altOnly && (key === "u" || key === "KeyU" || key === "r" || key === "KeyR");
  if (!hintShortcut && !resetShortcut) return;
  event.preventDefault();
  if (event.repeat) return;
  if (hintShortcut) {
    showHint();
  } else {
    reset();
  }
}, { capture: true });
