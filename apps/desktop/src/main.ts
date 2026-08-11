import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import "./styles.css";

// ---- Types mirroring easyvn-core's serialized output ----

type Confidence = "low" | "medium" | "high";
type Source = "game" | "engine" | "default";

interface Detection {
  engine: string;
  confidence: Confidence;
  evidence: string[];
}

interface WineConfig {
  arch: string;
  windows: string;
  locale: string | null;
  winetricks: string[];
}

interface Recipe {
  id: string;
  kind: "engine" | "game" | "template";
  title: string;
  backend: string;
  status: "untested" | "community-reported" | "tested";
  wine: WineConfig | null;
  saves: string[];
  known_issues: string[];
  notes: string;
  sources: string[];
}

interface Resolution {
  detections: Detection[];
  recipe: Recipe | null;
  source: Source;
}

interface LibraryEntry {
  path: string;
  addedAt: number;
}

// ---- Persistent library (localStorage is enough for M1) ----

const STORE_KEY = "easyvn.library.v1";

function loadLibrary(): LibraryEntry[] {
  try {
    const raw = localStorage.getItem(STORE_KEY);
    if (!raw) return [];
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed.filter(
      (e): e is LibraryEntry =>
        typeof e === "object" &&
        e !== null &&
        typeof (e as LibraryEntry).path === "string" &&
        typeof (e as LibraryEntry).addedAt === "number",
    );
  } catch {
    return [];
  }
}

function saveLibrary(entries: LibraryEntry[]): void {
  localStorage.setItem(STORE_KEY, JSON.stringify(entries));
}

// ---- DOM helpers ----

function h<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  className?: string,
  text?: string,
): HTMLElementTagNameMap[K] {
  const el = document.createElement(tag);
  if (className) el.className = className;
  if (text !== undefined) el.textContent = text;
  return el;
}

function baseName(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).pop() ?? path;
}

// ---- App shell ----

const app = document.querySelector<HTMLDivElement>("#app");
if (!app) throw new Error("#app not found");

const header = h("header");
header.append(h("h1", "", "EasyVN"));
const recipeCount = h("span", "muted", "配方库加载中…");
header.append(recipeCount);

const importBtn = h("button", "", "+ 导入游戏目录");
const listEl = h("ul", "game-list");
const aside = h("aside");
aside.append(importBtn, listEl);

const detail = h("main");

const layout = h("div", "layout");
layout.append(aside, detail);

app.append(header, layout);

// ---- State ----

let library = loadLibrary();
let selected: string | null = null;

function renderList(): void {
  listEl.replaceChildren();
  for (const entry of library) {
    const li = h("li", entry.path === selected ? "selected" : undefined);
    const name = h("span", "name", baseName(entry.path));
    name.title = entry.path;
    const rm = h("button", "rm", "×");
    rm.title = "从库中移除";
    rm.addEventListener("click", (ev) => {
      ev.stopPropagation();
      library = library.filter((e) => e.path !== entry.path);
      if (selected === entry.path) selected = null;
      saveLibrary(library);
      renderList();
      void renderDetail();
    });
    li.append(name, rm);
    li.addEventListener("click", () => {
      selected = entry.path;
      renderList();
      void renderDetail();
    });
    listEl.append(li);
  }
}

async function importGame(): Promise<void> {
  const picked = await open({ directory: true, multiple: false, title: "选择游戏安装目录" });
  if (typeof picked !== "string") return;
  if (!library.some((e) => e.path === picked)) {
    library.push({ path: picked, addedAt: Date.now() });
    saveLibrary(library);
  }
  selected = picked;
  renderList();
  await renderDetail();
}

// ---- Detail panel ----

const SOURCE_LABEL: Record<Source, string> = {
  game: "作品配方",
  engine: "引擎配方",
  default: "内置默认",
};

const STATUS_LABEL: Record<Recipe["status"], string> = {
  untested: "未实测",
  "community-reported": "社区报告",
  tested: "已实测",
};

function recipeCard(r: Recipe): HTMLElement {
  const card = h("div", "card");
  card.append(h("h4", "", r.title));
  card.append(
    h(
      "p",
      "meta",
      `${r.id} · 后端 ${r.backend} · ${STATUS_LABEL[r.status]}`,
    ),
  );
  if (r.wine) {
    const parts = [`${r.wine.arch} bottle`, `Windows ${r.wine.windows}`];
    if (r.wine.locale) parts.push(`locale ${r.wine.locale}`);
    if (r.wine.winetricks.length > 0) parts.push(`组件 ${r.wine.winetricks.join(", ")}`);
    card.append(h("p", "muted", parts.join(" · ")));
  }
  if (r.known_issues.length > 0) {
    const ul = h("ul");
    for (const issue of r.known_issues) ul.append(h("li", "", issue));
    card.append(h("p", "", "已知问题:"), ul);
  }
  if (r.notes) card.append(h("p", "muted", r.notes));
  if (r.saves.length > 0) card.append(h("p", "muted", `存档路径: ${r.saves.join(", ")}`));
  for (const src of r.sources) card.append(h("p", "src", src));
  return card;
}

async function renderDetail(): Promise<void> {
  detail.replaceChildren();
  if (!selected) {
    detail.append(h("p", "muted", "从左侧导入或选择一个游戏目录。"));
    return;
  }
  detail.append(h("h2", "", baseName(selected)), h("p", "path", selected));
  const statusLine = h("p", "muted", "正在识别引擎与配方…");
  detail.append(statusLine);
  try {
    const res = await invoke<Resolution>("resolve_game", { path: selected });
    statusLine.remove();
    detail.append(h("span", `badge ${res.source}`, SOURCE_LABEL[res.source]));

    detail.append(h("h3", "", "引擎识别"));
    if (res.detections.length === 0) {
      detail.append(h("p", "muted", "未识别到已知引擎签名。"));
    } else {
      const ul = h("ul", "detections");
      for (const d of res.detections) {
        const li = h("li");
        li.append(
          h("strong", "", d.engine),
          h("span", `conf ${d.confidence}`, d.confidence),
          h("span", "muted", ` 证据: ${d.evidence.join(", ")}`),
        );
        ul.append(li);
      }
      detail.append(ul);
    }

    detail.append(h("h3", "", "运行配方"));
    if (res.recipe) {
      detail.append(recipeCard(res.recipe));
    } else {
      const card = h("div", "card");
      card.append(h("p", "", "未匹配到配方,将使用内置默认:Wine · win64 bottle · win10 · ja-JP locale。"));
      detail.append(card);
    }

    const launch = h("button", "launch", "启动游戏(macOS 后端,待 M2)");
    launch.disabled = true;
    launch.title = "Wine/VM 后端只在 macOS 上可用;当前环境仅提供识别与配方预览。";
    detail.append(launch);
  } catch (err) {
    statusLine.textContent = `识别失败:${String(err)}`;
  }
}

async function showRecipeCount(): Promise<void> {
  try {
    const recipes = await invoke<Recipe[]>("list_recipes");
    recipeCount.textContent = `配方库 ${recipes.length} 份`;
  } catch (err) {
    recipeCount.textContent = `配方库加载失败:${String(err)}`;
  }
}

importBtn.addEventListener("click", () => void importGame());
renderList();
void renderDetail();
void showRecipeCount();
