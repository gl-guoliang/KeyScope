const $ = (id) => document.getElementById(id),
  el = (tag, cls = "", text = "") => {
    let n = document.createElement(tag);
    n.className = cls;
    n.textContent = text;
    return n;
  };
let data,
  mode = 0,
  page = 0,
  list = [],
  seq = 0,
  timer;
function toast(t) {
  $("notice").textContent = t;
  clearTimeout(timer);
  timer = setTimeout(() => ($("notice").textContent = ""), 3200);
}
async function api(url, retry = true) {
  try {
    let r = await fetch(url);
    if (!r.ok) throw Error();
    let v = await r.json();
    $("local").className = "local";
    $("local").textContent = window.chrome?.webview ? "桌面模式" : "浏览器模式";
    return v;
  } catch {
    if (retry) {
      await new Promise((resolve) => setTimeout(resolve, 90));
      return api(url, false);
    }
    $("local").className = "local down";
    $("local").textContent = "连接断开";
    toast("本地服务已断开，请重新打开 KeyScope.exe");
    throw Error("offline");
  }
}
function keys(parent, k) {
  parent.replaceChildren();
  k.split("+").forEach((x, i) => {
    if (i) parent.append(el("b", "", "+"));
    parent.append(el("kbd", "", x));
  });
  return parent;
}

const combo = $("combo"),
  caps = $("caps"),
  label = $("recordStatus"),
  baseTitle = document.title;
let current = combo.value,
  session = "",
  readyId = "",
  pollTimer,
  staleTimer,
  nativeMask = 0,
  preview = "",
  pendingMods = false;
const down = new Set();
const modifiers = [
  ["Win", 8, "Meta", "metaKey"],
  ["Ctrl", 2, "Control", "ctrlKey"],
  ["Alt", 1, "Alt", "altKey"],
  ["Shift", 4, "Shift", "shiftKey"],
];
const joinMods = (mask) =>
  modifiers.filter(([, bit]) => mask & bit).map(([name]) => name);
function hint(status, text) {
  label.dataset.state = status;
  label.textContent = text;
}
function paint() {
  combo.value = preview ? preview + "+…" : current;
  keys(caps, combo.value || "…");
}
function previewMods(mask) {
  if (mask) keyboard.follow(joinMods(mask).join("+"));
  preview = joinMods(mask).join("+");
  pendingMods = !!mask;
  paint();
}
function armRequest(op, id) {
  return fetch(op + "/" + id, {
    method: "POST",
    headers: { "X-KeyScope": "focus" },
    keepalive: op === "stop",
  }).then((r) => r.json());
}
function focused() {
  return (
    document.activeElement === combo && document.hasFocus() && !document.hidden
  );
}
function release() {
  const old = session;
  session = "";
  readyId = "";
  clearTimeout(pollTimer);
  clearTimeout(staleTimer);
  document.title = baseTitle;
  nativeMask = 0;
  down.clear();
  previewMods(0);
  hint("idle", "点击输入框或键帽，直接按组合键");
  if (old) armRequest("stop", old).catch(() => {});
}
async function poll(id, retries = 0) {
  if (id !== session || !focused()) return;
  let result;
  try {
    result = await armRequest("arm", id);
  } catch {
    result = { active: false };
  }
  if (id !== session || !focused()) return;
  if (result.cancelled) {
    combo.blur();
    return;
  }
  if (!result.active) {
    clearTimeout(staleTimer);
    if (nativeMask) {
      nativeMask = 0;
      previewMods(0);
    }
    if (retries >= 7) hint("web", "仅网页录入 · 全局快捷键请用手动输入");
    else hint("starting", "录入中 · 正在开启快捷键保护");
    pollTimer = setTimeout(() => poll(id, retries + 1), retries < 7 ? 35 : 650);
    return;
  }
  if (label.dataset.state !== "protected")
    hint("protected", "录入中 · 快捷键保护已开启 · Esc 退出");
  clearTimeout(staleTimer);
  staleTimer = setTimeout(
    () => hint("web", "保护已暂停 · 请暂用手动输入"),
    380,
  );
  let prev = nativeMask;
  nativeMask = result.mods;
  if (result.shortcut) {
    down.clear();
    check(result.shortcut);
  } else if (result.unsupported) {
    previewMods(0);
    toast("暂不支持此主键，请换一个组合");
  } else if (
    prev !== nativeMask &&
    (pendingMods || (nativeMask & ~prev) !== 0)
  ) {
    previewMods(nativeMask);
  }
  pollTimer = setTimeout(() => poll(id), 36);
}
// Prepare only the window identity while hovering. The guard always requires focus.
function prepare() {
  if (session || readyId) return;
  readyId = [...crypto.getRandomValues(new Uint8Array(8))]
    .map((x) => x.toString(16).padStart(2, "0"))
    .join("");
  if (!window.chrome?.webview)
    document.title = baseTitle + " [" + readyId + "]";
}
for (const n of [caps, combo]) {
  n.addEventListener("pointerenter", prepare);
  n.addEventListener("pointerleave", () => {
    if (!session) {
      readyId = "";
      document.title = baseTitle;
    }
  });
}
function begin() {
  if (session || !focused()) return;
  prepare();
  session = readyId;
  hint("starting", "录入中 · 正在开启快捷键保护");
  poll(session);
}
combo.addEventListener("focus", begin);
caps.onpointerdown = (e) => {
  if (e.button === 0) {
    e.preventDefault();
    combo.focus({ preventScroll: true });
  }
};
combo.addEventListener("blur", release);
window.addEventListener("blur", release);
window.addEventListener("pagehide", release);
window.addEventListener("focus", begin);
document.addEventListener("visibilitychange", () =>
  document.hidden ? release() : begin(),
);
const aliases = {
  Space: "Space",
  Equal: "=",
  Minus: "-",
  BracketLeft: "[",
  BracketRight: "]",
  Backslash: "\\",
  Backquote: "Grave",
  Quote: "'",
  Semicolon: ";",
  Comma: ",",
  Period: ".",
  Slash: "/",
  NumpadEnter: "Enter",
};
function domChord(e, up) {
  let code = e.code || e.key;
  const mod = modifiers.find(
    ([, , key]) =>
      code === key + "Left" || code === key + "Right" || e.key === key,
  );
  if (mod) {
    if (up) down.delete(code);
    else down.add(code);
  }
  const mask = modifiers.reduce(
    (m, [, bit, key, flag]) =>
      e[flag] ||
      down.has(key) ||
      down.has(key + "Left") ||
      down.has(key + "Right")
        ? m | bit
        : m,
    0,
  );
  return { mod, mask, code };
}
combo.addEventListener("keydown", (e) => {
  if (e.key === "Tab" && !e.altKey && !e.ctrlKey && !e.metaKey) return;
  e.preventDefault();
  e.stopPropagation();
  if (e.repeat) return;
  if (e.key === "Escape") {
    combo.blur();
    return;
  }
  const { mod, mask, code } = domChord(e, false);
  if (mod) {
    previewMods(mask);
    return;
  }
  const k = aliases[code] || code.replace(/^(Key|Digit|Arrow)/, "");
  if (!k || k === "Unidentified" || k === "Process") return;
  check([...joinMods(mask), k].join("+"));
});
combo.addEventListener("keyup", (e) => {
  const { mod, mask } = domChord(e, true);
  if (mod && pendingMods) previewMods(mask);
});
$("manual").onclick = () => {
  dialog("手动输入快捷键", [
    "用加号连接键名，例如 Ctrl+Shift+A。支持粘贴，按 Enter 检测。",
  ]);
  const form = el("form"),
    input = el("input"),
    submit = el("button", "accent", "检测");
  form.id = "manualForm";
  input.id = "manualKey";
  input.value = current;
  input.maxLength = 60;
  input.required = true;
  input.setAttribute("aria-label", "手动输入快捷键");
  form.append(input, submit);
  $("inside").append(form);
  input.select();
  form.onsubmit = (e) => {
    e.preventDefault();
    $("modal").close();
    check(input.value);
  };
};
const stateMap = {
  busy: ["已被占用", "Windows 拒绝重复注册，无法单凭此结果定位进程。"],
  reserved: ["系统保留", "这是已知的系统或调试器保留组合，建议换一个。"],
  available: ["当前可注册", "Windows 允许临时注册，检测后已释放。"],
  skipped: ["未探测单键", "请添加修饰键，例如 Ctrl 或 Alt。"],
  error: ["未能判定", "Windows 返回错误码 "],
  unsupported: ["不支持此系统", "请在 Windows 上运行。"],
};
async function check(k) {
  preview = "";
  pendingMods = false;
  const id = ++seq;
  k = k.trim();
  current = k;
  paint();
  $("state").className = "signal";
  $("state").textContent = "正在检测";
  $("inspect").hidden = true;
  $("desc").textContent = "";
  $("alts").replaceChildren();
  let r = /^[ -~]{1,60}$/.test(k)
    ? await api("check/" + [...k].map((c) => c.charCodeAt(0)).join("."))
    : { error: "请输入英文键名，例如 Ctrl+Shift+A" };
  if (id !== seq) return;
  if (r.error) {
    $("state").className = "signal warn";
    $("state").textContent = "请检查键名";
    $("desc").textContent = r.error;
    return;
  }
  current = r.shortcut;
  keyboard.highlight(current, r.probe);
  paint();
  let [title, note] = stateMap[r.probe.state];
  let hits = r.matches;
  $("inspect").hidden = !hits.length;
  $("inspect").onclick = () => {
    dialog("配置来源 · " + r.shortcut, [
      "以下是已读配置中的声明。即使应用没有运行，配置也可能存在。",
    ]);
    for (const x of hits) {
      const line = el("div", "match");
      line.append(
        el(
          "strong",
          "",
          x.app + " · " + (x.scope === "global" ? "全局" : "应用内"),
        ),
        el("div", "", x.action),
      );
      if (x.when) line.append(el("div", "small", x.when));
      $("inside").append(line);
    }
  };
  $("state").className =
    "signal" + (r.probe.state === "available" ? " ok" : " warn");
  $("state").textContent =
    title + (hits.length ? " · " + hits.length + " 条配置" : "");
  const apps = [...new Set(hits.map((x) => x.app))];
  $("desc").textContent =
    note +
    (r.probe.state === "error" ? r.probe.code + "。" : "") +
    (hits.length
      ? " 匹配 " +
        apps.slice(0, 3).join("、").slice(0, 60) +
        (apps.length > 3 ? " 等应用" : "") +
        " 的配置。"
      : r.probe.state === "available"
        ? " 已读配置中没有匹配项。"
        : "");
  for (let a of r.suggestions) {
    let b = el("button", "", a);
    b.onclick = () => check(a);
    $("alts").append(b);
  }
  if (!r.suggestions.length)
    $("alts").append(el("span", "label", "未找到可用的替代组合"));
}
$("form").onsubmit = (e) => {
  e.preventDefault();
  check(current);
};
function render(reset = true) {
  if (!data) return;
  if (reset) page = 0;
  const filter = [
    ($) => true,
    (x) => x.scope === "global",
    (x) => x.scope === "local",
    (x) => data.possibleConflicts.includes(x.shortcut),
  ];
  let q = $("query").value.trim().toLowerCase(),
    app = $("app").value;
  const src = data.bindings.filter(
    (x) =>
      (!app || x.app === app) &&
      ([x.shortcut, x.app, x.action, x.when]
        .join(" ")
        .toLowerCase()
        .includes(q) ||
        (q.includes("+") &&
          q
            .split("+")
            .every((t) =>
              x.shortcut.toLowerCase().split("+").includes(t.trim()),
            ))),
  );
  $("seg").replaceChildren();
  ["全部", "全局", "应用内", "潜在冲突"].forEach((t, i) => {
    const b = el("button", mode === i ? "sel" : "", t);
    b.append(el("span", "", src.filter(filter[i]).length));
    b.onclick = () => {
      mode = i;
      render();
    };
    $("seg").append(b);
  });
  list = src.filter(filter[mode]);
  const total = Math.max(1, Math.ceil(list.length / 10));
  page = Math.max(0, Math.min(page, total - 1));
  $("rows").replaceChildren();
  for (let x of list.slice(page * 10, page * 10 + 10)) {
    let tr = el("tr"),
      td = () => el("td"),
      k = td(),
      a = td(),
      action = td(),
      s = td(),
      go = td(),
      icon = el(
        "i",
        x.app === "PowerToys" ? "pt" : "",
        x.app === "Terminal" ? ">_" : x.app === "PowerToys" ? "" : x.app[0],
      );
    k.append(keys(el("div", "mini"), x.shortcut));
    let appName = el("div", "app");
    appName.append(icon, document.createTextNode(x.app));
    a.append(appName);
    action.textContent = x.action.replace(/^Terminal\./, "");
    if (x.when) action.append(el("div", "small", x.when));
    s.append(
      el(
        "span",
        x.scope === "global" ? "tag" : "tag localtag",
        x.scope === "global" ? "全局" : "应用内",
      ),
    );
    if (data.possibleConflicts.includes(x.shortcut))
      action.append(" ", el("span", "tag risk", "潜在冲突"));
    const b = el("button", "link", "检测");
    go.append(b);
    tr.append(k, a, action, s, go);
    tr.onclick = () => {
      check(x.shortcut);
      window.scrollTo({ top: 0, behavior: "smooth" });
    };
    $("rows").append(tr);
  }
  if (!list.length) {
    let tr = el("tr"),
      td = el(
        "td",
        "",
        mode === 3 ? "未发现涉及全局快捷键的重复配置" : "没有符合条件的快捷键",
      );
    td.colSpan = 5;
    td.style.cssText = "padding:42px;text-align:center;color:#656b77";
    tr.append(td);
    $("rows").append(tr);
  }
  $("count").textContent = "共 " + list.length + " 条记录";
  $("page").textContent = page + 1 + " / " + total;
  $("prev").disabled = !page;
  $("next").disabled = page >= total - 1;
}
$("prev").onclick = () => {
  page--;
  render(false);
};
$("next").onclick = () => {
  page++;
  render(false);
};
$("query").oninput = () => render();
$("app").onchange = () => render();
async function scan() {
  data = await api("scan");
  let old = $("app").value;
  $("app").replaceChildren(new Option("全部应用", ""));
  let names = [...new Set(data.bindings.map((x) => x.app))];
  for (let a of names) $("app").add(new Option(a, a));
  if (names.includes(old)) $("app").value = old;
  $("status").textContent =
    names.length +
    " 个应用 · " +
    new Date().toLocaleTimeString("zh-CN", { hour12: false }) +
    " 更新";
  $("foot").textContent =
    "已读取 " +
    (data.sources.join("、") || "0 个配置源") +
    "。仅列出支持的配置项，跳过 " +
    data.skipped +
    " 条无法解析的组合。配置记录不等于运行时占用。 " +
    data.warnings.join("；");
  render();
}
$("refresh").onclick = async () => {
  await scan();
  await check(current);
  await keyboard.refresh();
  toast("已更新快捷键清单");
};
$("save").onclick = () => {
  if (!data) return;
  const anchor = el("a");
  const url = URL.createObjectURL(
    new Blob([JSON.stringify(data, null, 2)], { type: "application/json" }),
  );
  anchor.href = url;
  anchor.download =
    "KeyScope-" + new Date().toISOString().slice(0, 10) + ".json";
  anchor.click();
  setTimeout(() => URL.revokeObjectURL(url), 3000);
  toast("已导出完整清单，共 " + data.bindings.length + " 条");
};
function dialog(title, paragraphs) {
  $("modal").className = "";
  $("caption").textContent = title;
  $("inside").replaceChildren(...paragraphs.map((p) => el("p", "", p)));
  $("modal").showModal();
}
$("help").onclick = () =>
  dialog("如何理解检测结果", [
    "点击输入框或键帽即可连续录入，按 Esc、点击其他区域或切换窗口可退出。看到「快捷键保护已开启」后再试全局快捷键。保护期间仅在当前前台窗口拦截组合键，按键记录不写入磁盘。系统保留键、其他拦截程序或高权限应用可能仍会生效。关闭标签页、锁屏等有风险的组合请用「手动输入」。",
    "当前可注册表示 Windows 允许临时注册该组合。KeyScope 随即释放它。钩子、输入法、系统快捷键和应用内部逻辑仍可能拦截按键。检测不会识别占用进程。",
    "清单读取已启用的 PowerToys 模块、Windows Terminal 和 VS Code、Cursor、Windsurf 的用户快捷键，以及手工配置。默认键位、连续和弦与未支持的控件不在清单内。",
    "同一组合出现多条声明且至少一条为全局时，标记为潜在冲突。请结合应用的生效条件确认。替代组合已通过临时注册且未出现在清单中，仍可能与未读取的键位冲突。",
  ]);
$("mcp").onclick = async () => {
  let config = JSON.stringify(await api("config"), null, 2);
  dialog("接入 MCP", [
    "在支持 stdio 的客户端中添加以下配置。已有 mcpServers 时，仅合并 keyscope 项。保持可执行文件路径不变。",
  ]);
  let b = el("button", "accent", "复制配置");
  b.onclick = async () => {
    try {
      await navigator.clipboard.writeText(config);
      b.textContent = "已复制";
    } catch {
      b.textContent = "请手动复制";
    }
  };
  $("inside").append(
    el("pre", "", config),
    b,
    el(
      "p",
      "",
      "授权后，客户端可以查询已识别的快捷键及对应操作。无需保持此页面打开。",
    ),
  );
};
$("jump").onclick = () => {
  $("inventory").scrollIntoView({ behavior: "smooth" });
  $("query").focus({ preventScroll: true });
};
$("close").onclick = () => $("modal").close();
setInterval(() => api("ping").catch(() => {}), 40000);

const keyboard = makeKeyboard($, el, api, check, stateMap, toast);
scan().then(() => check(current));
