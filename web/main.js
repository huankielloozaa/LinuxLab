import init, { WasmSession } from "./pkg/linux_lab_wasm.js";

const elements = {
  lessonNav: document.querySelector("#lesson-nav"),
  lessonPicker: document.querySelector("#lesson-picker"),
  lessonSummary: document.querySelector("#lesson-summary"),
  lessonTotal: document.querySelector("#lesson-total"),
  lessonNumber: document.querySelector("#lesson-number"),
  progress: document.querySelector("#course-progress"),
  progressCount: document.querySelector("#progress-count"),
  title: document.querySelector("#lesson-title"),
  introduction: document.querySelector("#lesson-introduction"),
  goal: document.querySelector("#lesson-goal"),
  note: document.querySelector("#lesson-note"),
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
  directory: document.querySelector("#current-directory"),
  completion: document.querySelector("#completion"),
  completionMessage: document.querySelector("#completion-message"),
  nextLesson: document.querySelector("#next-lesson"),
};

await init();
const session = new WasmSession();
const narrowLayout = window.matchMedia("(width < 1120px)");
const phoneLayout = window.matchMedia("(width < 760px)");
const lessonList = JSON.parse(session.lessons_json);
const tracks = {
  lesson: { label: "Lekcja", title: "Lekcje", next: "Następna lekcja" },
  practice: { label: "Zadanie", title: "Zadania po lekcjach", next: "Następne zadanie" },
  final: { label: "Misja finałowa", title: "Misja finałowa", next: "Przejdź do misji finałowej" },
};
const lessonButtons = lessonList.map(createLessonButton);
const completed = new Set();
let lesson;
let activeIndex = 0;
const history = [];
let historyIndex = 0;
let hintIndex = 0;

renderNavigation();
renderLesson();
renderProgress();
syncPicker();
narrowLayout.addEventListener("change", syncPicker);

function formatLessonNumber(number) {
  return String(number).padStart(2, "0");
}

function syncPicker() {
  elements.lessonPicker.open = !narrowLayout.matches;
}

function renderNavigation() {
  for (const [track, label] of Object.entries(tracks)) {
    const buttons = lessonButtons.filter((button, index) => lessonList[index].track === track);
    if (buttons.length === 0) continue;
    const group = document.createElement("section");
    group.className = "lesson-group";
    group.setAttribute("aria-label", label.title);
    if (track !== "lesson") {
      const heading = document.createElement("h3");
      heading.textContent = label.title;
      group.append(heading);
    }
    const entries = document.createElement("div");
    entries.className = "lesson-entries";
    entries.append(...buttons);
    group.append(entries);
    elements.lessonNav.append(group);
  }
}

function createLessonButton(entry, index) {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "lesson-tab";
  button.dataset.lesson = entry.id;
  button.setAttribute("aria-controls", "lesson-panel");

  const number = document.createElement("span");
  number.className = "lesson-number";
  number.textContent = formatLessonNumber(index + 1);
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
  const { track } = lessonList[activeIndex];
  const trackEntries = lessonList.filter((entry) => entry.track === track);
  const number = trackEntries.findIndex(({ id }) => id === lesson.id) + 1;
  lessonButtons.forEach((button, index) => {
    button.setAttribute("aria-pressed", String(index === activeIndex));
  });
  const position = track === "final" ? tracks.final.label : `${tracks[track].label} ${number} z ${trackEntries.length}`;
  elements.lessonSummary.textContent = `${position} · ${lesson.title}`;
  elements.lessonTotal.textContent = formatLessonNumber(lessonList.filter((entry) => entry.track === "lesson").length);
  elements.lessonNumber.textContent = track === "final"
    ? tracks.final.label
    : `${tracks[track].label} ${formatLessonNumber(number)} / ${formatLessonNumber(trackEntries.length)}`;
  elements.title.textContent = lesson.title;
  const firstLesson = activeIndex === 0;
  elements.introduction.textContent = firstLesson ? "Pierwsze kroki z plikami w terminalu." : lesson.introduction;
  elements.note.hidden = !firstLesson;
  elements.goal.classList.toggle("goal-practice", track !== "lesson");
  renderGoal(lesson.goal, firstLesson);
  elements.commands.replaceChildren(...lesson.commands.map((command) => {
    const code = document.createElement("code");
    code.textContent = command;
    return code;
  }));
  elements.completionMessage.textContent = lesson.success_message;
  const next = lessonList[activeIndex + 1];
  elements.nextLesson.hidden = !next;
  if (next) {
    const arrow = document.createElement("span");
    arrow.setAttribute("aria-hidden", "true");
    arrow.textContent = "→";
    elements.nextLesson.replaceChildren(tracks[next.track].next, arrow);
  }
  if (!narrowLayout.matches) {
    const button = lessonButtons[activeIndex].getBoundingClientRect();
    const nav = elements.lessonNav.getBoundingClientRect();
    if (button.bottom > nav.bottom) elements.lessonNav.scrollTop += button.bottom - nav.bottom;
    if (button.top < nav.top) elements.lessonNav.scrollTop -= nav.top - button.top;
  }
}

function renderGoal(text, firstLesson) {
  const file = firstLesson ? /^(.+) (\S+\/\S+)$/.exec(text) : null;
  elements.goal.classList.toggle("goal-with-file", Boolean(file));
  if (file) {
    const path = document.createElement("code");
    path.textContent = file[2];
    elements.goal.replaceChildren(file[1], path);
    return;
  }
  const parts = text.split(/(\/?(?:[\w.-]+\/)+[\w-]+(?:\.[\w-]+)?|\.?\b[\w-]+\.(?:txt|ini|conf|log)\b|\.log\b)/);
  elements.goal.replaceChildren(...parts.map((part, index) => {
    if (index % 2 === 0) return part;
    const code = document.createElement("code");
    code.textContent = part;
    return code;
  }));
}

function displayPath(path) {
  if (path === "/home/learner") return "~";
  return path.startsWith("/home/learner/") ? `~${path.slice("/home/learner".length)}` : path;
}

function terminalLine(text, className) {
  const line = document.createElement("pre");
  line.className = className;
  line.textContent = text.replace(/\n$/, "");
  return line;
}

function appendCommand(command, result) {
  const historyView = elements.terminal;
  const wasAtEnd = historyView.scrollHeight - historyView.clientHeight - historyView.scrollTop <= 24;
  const entry = document.createElement("div");
  entry.className = "terminal-entry";
  const commandLine = document.createElement("div");
  commandLine.className = "terminal-command";
  const symbol = document.createElement("span");
  symbol.textContent = "$";
  symbol.setAttribute("aria-hidden", "true");
  commandLine.append(symbol, terminalLine(command, "command"));
  entry.append(commandLine);
  if (result.stdout) entry.append(terminalLine(result.stdout, "stdout"));
  if (result.stderr) entry.append(terminalLine(result.stderr, "stderr"));
  elements.output.append(entry);
  if (wasAtEnd) historyView.scrollTop = historyView.scrollHeight;
}

function renderStatus(result) {
  const path = displayPath(result.cwd);
  elements.prompt.textContent = `learner@lab:${path}$`;
  elements.directory.textContent = path === "~" ? "~/" : path;
  if (result.complete && !completed.has(lesson.id)) {
    completed.add(lesson.id);
    renderProgress();
  }
  elements.completion.hidden = !result.complete;
}

elements.form.addEventListener("submit", (event) => {
  event.preventDefault();
  const command = elements.input.value.trim();
  if (!command) return;
  history.push(command);
  historyIndex = history.length;
  elements.input.value = "";
  const result = JSON.parse(session.execute(command));
  appendCommand(command, result);
  renderStatus(result);
});

function keepPromptVisible() {
  const viewport = window.visualViewport;
  if (!phoneLayout.matches || !viewport || document.activeElement !== elements.input) return;
  const bottom = elements.input.getBoundingClientRect().bottom;
  const overflow = bottom - (viewport.offsetTop + viewport.height) + 12;
  if (overflow > 0) window.scrollBy(0, overflow);
}

elements.input.addEventListener("focus", keepPromptVisible);
window.visualViewport?.addEventListener("resize", keepPromptVisible);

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
  elements.hintButton.setAttribute("aria-expanded", "true");
  elements.hintCount.textContent = `Wskazówka ${hintIndex + 1}/${lesson.hints.length}`;
  elements.hintText.textContent = lesson.hints[hintIndex];
  elements.hintExample.hidden = !lastHint;
  elements.hintCode.textContent = lastHint ? lesson.example_commands.join("\n") : "";
  hintIndex = Math.min(lesson.hints.length - 1, hintIndex + 1);
}

function clearSession(result) {
  elements.output.replaceChildren();
  elements.terminal.scrollTop = 0;
  elements.hint.hidden = true;
  elements.hintButton.setAttribute("aria-expanded", "false");
  hintIndex = 0;
  history.length = 0;
  historyIndex = 0;
  elements.input.value = "";
  renderStatus(result);
}

function reset() {
  const fromNext = document.activeElement === elements.nextLesson;
  clearSession(JSON.parse(session.reset()));
  if (completed.delete(lesson.id)) renderProgress();
  elements.output.append(terminalLine("Sesja została zresetowana.", "system-message"));
  if (fromNext) elements.resetButton.focus();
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
  elements.title.focus();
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
