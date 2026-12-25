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
    $("local").textContent = appHost ? t("桌面模式") : t("浏览器模式");
    return v;
  } catch {
    if (retry) {
      await new Promise((resolve) => setTimeout(resolve, 90));
      return api(url, false);
    }
    $("local").className = "local down";
    $("local").textContent = t("连接断开");
    toast(t("本地服务已断开，请重新打开 KeyScope.exe"));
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

bindAppearance(() => {
  baseTitle = document.title;
  if (!session) hint("idle", t("点击输入框或键帽，直接按组合键"));
  if (data) showScan(false);
  keyboard.redraw();
  check(current, false);
});
let baseTitle = document.title;
const combo = $("combo"),
  caps = $("caps"),
  label = $("recordStatus");
let current = mac ? "Cmd+Shift+A" : combo.value,
  session = "",
  readyId = "",
  pollTimer,
  staleTimer,
  nativeMask = 0,
  preview = "",
  pendingMods = false;
const down = new Set();
const modifiers = [
  [mac ? "Cmd" : "Win", 8, "Meta", "metaKey"],
  ["Ctrl", 2, "Control", "ctrlKey"],
  [mac ? "Option" : "Alt", 1, "Alt", "altKey"],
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
  hint("idle", t("点击输入框或键帽，直接按组合键"));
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
    if (retries >= 7) hint("web", t("仅网页录入 · 全局快捷键请用手动输入"));
    else hint("starting", t("录入中 · 正在开启快捷键保护"));
    pollTimer = setTimeout(() => poll(id, retries + 1), retries < 7 ? 35 : 650);
    return;
  }
  if (label.dataset.state !== "protected")
    hint("protected", t("录入中 · 快捷键保护已开启 · Esc 退出"));
  clearTimeout(staleTimer);
  staleTimer = setTimeout(
    () => hint("web", t("保护已暂停 · 请暂用手动输入")),
    380,
  );
  let prev = nativeMask;
  nativeMask = result.mods;
  if (result.shortcut) {
    down.clear();
    check(result.shortcut);
  } else if (result.unsupported) {
    previewMods(0);
    toast(t("暂不支持此主键，请换一个组合"));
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
  if (mac) return;
  if (session || readyId) return;
  readyId = [...crypto.getRandomValues(new Uint8Array(8))]
    .map((x) => x.toString(16).padStart(2, "0"))
    .join("");
  if (!window.chrome?.webview)
    document.title = "KeyScope [" + readyId + "] · " + t("快捷键检测");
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
  if (mac) {
    hint("web", t("仅录入窗口收到的按键，系统快捷键请手动输入。"));
    return;
  }
  prepare();
  session = readyId;
  hint("starting", t("录入中 · 正在开启快捷键保护"));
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
  dialog(t("手动输入快捷键"), [
    t("用加号连接键名，例如 Ctrl+Shift+A。支持粘贴，按 Enter 检测。"),
  ]);
  const form = el("form"),
    input = el("input"),
    submit = el("button", "accent", t("检测"));
  form.id = "manualForm";
  input.id = "manualKey";
  input.value = current;
  input.maxLength = 60;
  input.required = true;
  input.setAttribute("aria-label", t("手动输入快捷键"));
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
  unsupported: mac
    ? ["不支持此按键", "请换用其他组合。"]
    : ["不支持此系统", "请在 Windows 上运行。"],
};
function describeSource(row) {
  switch (row.source) {
    case "macOS":
      return "macOS · " + t("系统快捷键");
    case "PowerToys":
      return "PowerToys/" + row.action.split(" · ")[0] + "/settings.json";
    case "KeyScope":
      return "KeyScope/bindings.json";
    case "Terminal":
      return "Windows Terminal · settings.json";
    default:
      return (
        (row.source === "VS Code" ? "Code" : row.source) +
        "/User/keybindings.json"
      );
  }
}
function localizedAction(row) {
  if (row.source === "macOS") return t("系统快捷键");
  if (row.source === "PowerToys")
    return row.action
      .split(" · ")
      .map((key) => t(key))
      .join(" · ");
  return row.action.replace(/^Terminal\./, "");
}
function condition(row) {
  return row.source === "PowerToys" ? t(row.when) : row.when;
}
function showEvidence(r, previous) {
  const { findings } = r.evidence;
  const busy = r.probe.state === "busy";
  dialog(t("来源分析") + " · " + r.shortcut, [
    t(stateMap[r.probe.state][1].trim()),
    t("同名进程和配置只提供线索，无法确认占用者。"),
  ]);
  const inside = $("inside");
  if (previous)
    inside.prepend(
      el(
        "div",
        "comparison",
        t(
          "上次 {0} → 现在 {1}",
          t(stateMap[previous][0]),
          t(stateMap[r.probe.state][0]),
        ),
      ),
    );
  if (!findings.length) inside.append(el("p", "", t("未找到相关配置。")));
  for (const evidence of findings) {
    const row = r.matches[evidence.matchIndex];
    const line = el("div", "match"),
      header = el("div", "row");
    header.append(
      el("strong", "", row.app),
      el("span", "tag", t(row.scope === "global" ? "全局" : "应用内")),
    );
    line.append(header, el("div", "", localizedAction(row)));
    if (row.when) line.append(el("div", "small", condition(row)));
    line.append(el("div", "small", t("来源") + " · " + describeSource(row)));
    if (evidence.process) {
      const status =
        evidence.running === null
          ? "状态未知"
          : evidence.running
            ? "运行中"
            : "未检测到";
      line.append(el("div", "process", evidence.process + " · " + t(status)));
    }
    if (evidence.kind === "running_global")
      line.append(el("span", "tag risk", t("优先排查")));
    inside.append(line);
  }
  if (busy)
    inside.append(el("p", "", t("逐个退出疑似应用，再次检测此快捷键。")));
  const retry = el("button", "accent retry", t("重新检测此键"));
  retry.onclick = async () => {
    retry.disabled = true;
    try {
      const updated = await check(r.shortcut);
      if (updated && $("modal").open && inside.contains(retry))
        showEvidence(updated, r.probe.state);
    } finally {
      retry.disabled = false;
    }
  };
  inside.append(retry);
}
function summarize(r) {
  const findings = r.evidence.findings;
  const global = findings.filter((item) => item.kind !== "local");
  const lead = global[0];
  if (lead?.kind === "running_global")
    return t("优先排查 {0}", r.matches[lead.matchIndex].app);
  if (lead)
    return t(
      "匹配配置 · {0}",
      [...new Set(global.map((item) => r.matches[item.matchIndex].app))]
        .slice(0, 3)
        .join(", "),
    );
  if (findings.length) return t("只匹配到应用内配置。");
  if (r.probe.state === "busy") return t("未发现匹配的全局配置。");
  return "";
}
async function check(k, followLayer = true) {
  const revision = followLayer ? keyboard.revision() : null;
  preview = "";
  pendingMods = false;
  const id = ++seq;
  k = k.trim();
  if (mac)
    k = k.replace(
      /([⌘⌃⌥⇧])\+?/gu,
      (_, symbol) =>
        ({ "⌘": "Cmd+", "⌃": "Ctrl+", "⌥": "Option+", "⇧": "Shift+" })[symbol],
    );
  current = k;
  paint();
  $("state").className = "signal";
  $("state").textContent = t("检测中");
  $("inspect").hidden = true;
  $("desc").textContent = "";
  $("alts").replaceChildren();
  let r = /^[ -~]{1,60}$/.test(k)
    ? await api("check/" + [...k].map((c) => c.charCodeAt(0)).join("."))
    : { error: "请输入英文键名，例如 Ctrl+Shift+A" };
  if (id !== seq) return;
  if (r.error) {
    $("state").className = "signal warn";
    $("state").textContent = t("请检查键名");
    $("desc").textContent = r.error.startsWith("不支持的键：")
      ? t("不支持的键") + " · " + r.error.split("：")[1]
      : t(r.error);
    return;
  }
  current = r.shortcut;
  keyboard.highlight(current, r.probe, revision);
  paint();
  let [title, note] = stateMap[r.probe.state];
  $("inspect").hidden = false;
  $("inspect").onclick = () => showEvidence(r);
  $("state").className =
    "signal" + (r.probe.state === "available" ? " ok" : " warn");
  $("state").textContent = t(title);
  $("desc").textContent = [
    t(note.trim()),
    r.probe.state === "error" ? r.probe.code : null,
    summarize(r),
  ]
    .filter(Boolean)
    .join(" ");
  for (let a of r.suggestions) {
    let b = el("button", "", a);
    b.onclick = () => check(a);
    $("alts").append(b);
  }
  if (!r.suggestions.length)
    $("alts").append(el("span", "label", t("未找到可用的替代组合")));
  return r;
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
      ([x.shortcut, x.app, x.action, localizedAction(x), x.when]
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
  [t("全部"), t("全局"), t("应用内"), t("潜在冲突")].forEach((t, i) => {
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
    action.textContent = localizedAction(x);
    if (x.when) action.append(el("div", "small", condition(x)));
    s.append(
      el(
        "span",
        x.scope === "global" ? "tag" : "tag localtag",
        x.scope === "global" ? t("全局") : t("应用内"),
      ),
    );
    if (data.possibleConflicts.includes(x.shortcut))
      action.append(" ", el("span", "tag risk", t("潜在冲突")));
    const b = el("button", "link", t("检测"));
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
        mode === 3
          ? t("未发现涉及全局快捷键的重复配置")
          : t("没有符合条件的快捷键"),
      );
    td.colSpan = 5;
    td.style.cssText = "padding:42px;text-align:center;color:var(--sub)";
    tr.append(td);
    $("rows").append(tr);
  }
  $("count").textContent = t("共 {0} 条记录", list.length);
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
let scanTime;
async function scan() {
  data = await api("scan");
  scanTime = new Date();
  showScan(true);
}
function showScan(reset) {
  const old = $("app").value;
  $("app").replaceChildren(new Option(t("全部应用"), ""));
  const names = [...new Set(data.bindings.map((x) => x.app))];
  for (const name of names) $("app").add(new Option(name, name));
  if (names.includes(old)) $("app").value = old;
  $("status").textContent = t(
    "{0} 个应用 · {1} 更新",
    names.length,
    scanTime.toLocaleTimeString(document.documentElement.lang, {
      hour12: false,
    }),
  );
  $("foot").textContent =
    t(
      "已读取 {0} · 跳过 {1} 条。配置记录不等于运行时占用。",
      data.sources.join(", ") || "—",
      data.skipped,
    ) +
    (data.warnings.length
      ? " " +
        t("有 {0} 个配置源读取异常", data.warnings.length) +
        " · " +
        data.warnings
          .map((x) =>
            document.documentElement.lang === "zh-CN" ? x : x.split(" · ")[0],
          )
          .join(", ")
      : "");
  render(reset);
}
$("refresh").onclick = async () => {
  await scan();
  await check(current);
  await keyboard.refresh();
  toast(t("已更新快捷键清单"));
};
$("save").onclick = () => {
  if (!data) return;
  if (mac && appHost) {
    appHost.postMessage(JSON.stringify(data, null, 2));
    return;
  }
  const anchor = el("a");
  const url = URL.createObjectURL(
    new Blob([JSON.stringify(data, null, 2)], { type: "application/json" }),
  );
  anchor.href = url;
  anchor.download =
    "KeyScope-" + new Date().toISOString().slice(0, 10) + ".json";
  anchor.click();
  setTimeout(() => URL.revokeObjectURL(url), 3000);
  toast(t("已导出完整清单，共 {0} 条", data.bindings.length));
};
function dialog(title, paragraphs) {
  $("modal").className = "";
  $("caption").textContent = title;
  $("inside").replaceChildren(...paragraphs.map((p) => el("p", "", p)));
  if (!$("modal").open) $("modal").showModal();
}
$("help").onclick = () =>
  dialog(t("如何理解检测结果"), [
    t(
      mac
        ? "macOS 不拦截全局快捷键。点击输入框后按键，按 Esc 退出。请用手动输入检测可能关闭窗口、退出或锁屏的组合。"
        : "点输入框，等绿色保护提示后再按组合键。Esc 或失焦会结束录入。危险组合请手动输入。",
    ),
    t("可注册表示短暂注册成功后已释放。系统、输入法或应用仍可能处理按键。"),
    t(
      "清单只读取受支持的用户配置。多条声明中至少包含一条全局配置时，标为潜在冲突。",
    ),
    t("同名进程和配置只提供线索，无法确认占用者。"),
  ]);
$("mcp").onclick = async () => {
  let config = JSON.stringify(await api("config"), null, 2);
  dialog(t("接入 MCP"), [
    t(
      "请将以下配置合并到支持 stdio 的客户端。已有 mcpServers 时只添加 keyscope 项。",
    ),
  ]);
  let b = el("button", "accent", t("复制配置"));
  b.onclick = async () => {
    try {
      await navigator.clipboard.writeText(config);
      b.textContent = t("已复制");
    } catch {
      b.textContent = t("请手动复制");
    }
  };
  $("inside").append(
    el("pre", "", config),
    b,
    el(
      "p",
      "",
      t("客户端可查询快捷键、操作和相关进程的运行线索，无需打开此窗口。"),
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
