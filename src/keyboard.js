function makeKeyboard($, el, api, check, stateMap, toast) {
  const order = mac
    ? ["Cmd", "Ctrl", "Option", "Shift"]
    : ["Win", "Ctrl", "Alt", "Shift"];
  const rows = [
    Array.from({ length: 12 }, (_, i) => "F" + (i + 1)),
    ..."1234567890 QWERTYUIOP ASDFGHJKL ZXCVBNM".split(" ").map((x) => [...x]),
  ];
  const grid = $("grid"),
    mods = $("mods"),
    again = $("again"),
    note = $("mapnote");
  const slots = new Map();
  let layer = "",
    selected = "",
    request = 0,
    snapshot = null,
    displayed = [],
    baseline = null;
  const hint = "点击按键即可检测组合";
  const explain = "退出疑似占用的应用，再检测一次，查看哪些键恢复可用。";
  const symbols = { Cmd: "⌘", Ctrl: "⌃", Option: "⌥", Shift: "⇧" };
  for (const mod of mac ? order : ["Ctrl", "Shift", "Alt", "Win"]) {
    const button = el("button", "", mac ? symbols[mod] + " " + mod : mod);
    button.dataset.mod = mod;
    button.onclick = () => {
      const active = new Set(layer.split("+"));
      if (active.has(mod)) active.delete(mod);
      else active.add(mod);
      if (!active.size) return toast(t("请至少保留一个修饰键"));
      follow(order.filter((m) => active.has(m)).join("+"));
    };
    mods.append(button);
  }
  for (const keys of rows) {
    const row = el("div", "keyrow");
    for (const key of keys) {
      const button = el("button", "slot", key);
      button.disabled = true;
      button.onmouseenter = button.onfocus = () =>
        (note.textContent = button.title || t(hint));
      button.onmouseleave = button.onblur = () => (note.textContent = t(hint));
      slots.set(key, button);
      row.append(button);
    }
    grid.append(row);
  }
  function mark() {
    for (const b of slots.values())
      b.classList.toggle("selected", b.dataset.chord === selected);
  }
  function draw(items, previous) {
    const totals = { available: 0, busy: 0, other: 0 };
    const changes = [];
    for (const x of items) {
      const b = slots.get(x.key),
        state = x.probe.state;
      totals[Object.hasOwn(totals, state) ? state : "other"]++;
      const changed = previous && previous.get(x.key) !== state;
      if (changed) changes.push(x.key + " " + t(stateMap[state][0]));
      b.className =
        "slot " +
        state +
        (x.declared ? " declared" : "") +
        (changed ? " changed" : "");
      b.title =
        x.shortcut +
        " · " +
        t(stateMap[state][0]) +
        (x.declared ? " · " + t("已有配置") : "");
      b.setAttribute("aria-label", b.title);
      b.dataset.chord = x.shortcut;
      b.disabled = false;
      b.onclick = () => check(x.shortcut);
    }
    mark();
    $("meter").replaceChildren();
    $("legend").replaceChildren();
    for (const [key, name] of [
      ["available", "可注册"],
      ["busy", "已占用"],
      ["other", "系统保留或未知"],
    ]) {
      const segment = el("i", key);
      segment.style.flexGrow = totals[key];
      $("meter").append(segment);
      const line = el("div", "stat");
      line.append(
        el("i", key),
        el("span", "", t(name)),
        el("strong", "", totals[key]),
      );
      $("legend").append(line);
    }
    $("change").textContent = previous
      ? changes.length
        ? changes.join("，")
        : t("与上次检测相比，48 个按键没有变化。")
      : t(explain);
    note.textContent = t(hint);
  }
  async function follow(next, force = false, compare = false) {
    if (!next || (!force && layer === next && snapshot)) return;
    const id = ++request;
    const previous = compare && next === layer ? snapshot : null;
    layer = next;
    snapshot = null;
    $("layer").textContent = next.split("+").join(" + ");
    for (const b of mods.children)
      b.setAttribute(
        "aria-pressed",
        String(next.split("+").includes(b.dataset.mod)),
      );
    again.disabled = true;
    grid.setAttribute("aria-busy", "true");
    try {
      const result = await api("map/" + next);
      if (id !== request) return;
      if (result.error) throw Error(result.error);
      displayed = result.keys;
      baseline = previous;
      draw(displayed, baseline);
      snapshot = new Map(result.keys.map((x) => [x.key, x.probe.state]));
    } catch {
      if (id === request)
        $("change").textContent = t("未能读取占用状态，请重新检测。");
    } finally {
      if (id === request) {
        grid.setAttribute("aria-busy", "false");
        again.disabled = false;
        for (const b of slots.values()) b.disabled = !snapshot;
      }
    }
  }
  again.onclick = async () => {
    const before = selected;
    await follow(layer, true, true);
    if (
      before === selected &&
      before.startsWith(layer + "+") &&
      before.split("+").length === layer.split("+").length + 1
    )
      check(before);
  };
  function highlight(key, probe, revision) {
    selected = key;
    mark();
    // Keep the selected slot in sync without discarding the comparison baseline.
    const slot = displayed.find((x) => x.shortcut === key);
    if (snapshot && slot && probe && slot.probe.state !== probe.state) {
      slot.probe = probe;
      draw(displayed, baseline);
    }
    const parts = key.split("+");
    parts.pop();
    if (revision === request && parts.length && parts.join("+") !== layer)
      follow(parts.join("+"));
  }
  follow(mac ? "Cmd+Shift" : "Ctrl+Shift");
  return {
    follow,
    highlight,
    revision: () => request,
    redraw: () => {
      if (snapshot) draw(displayed, baseline);
    },
    refresh: () => follow(layer, true),
  };
}
