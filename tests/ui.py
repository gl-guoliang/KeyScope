import json
import os
import sys
import tempfile
from pathlib import Path
import socket
import time
from urllib.parse import urlsplit
from subprocess import PIPE, Popen

from playwright.sync_api import expect, sync_playwright

# Keep the browser test independent of personal shortcut configurations.
profile = tempfile.TemporaryDirectory()
base = Path(profile.name)


def save(name, value):
    path = base / name
    path.parent.mkdir(exist_ok=True, parents=True)
    path.write_text(json.dumps(value), encoding="utf8")


save(
    "KeyScope/bindings.json",
    [
        {
            "app": "Demo",
            "action": "Select region",
            "global": True,
            "key": "Ctrl+Shift+A",
        },
        {"app": "Demo", "action": "Search", "global": True, "key": "Ctrl+Shift+P"},
    ],
)
save(
    "Code/User/keybindings.json",
    [{"key": "ctrl+shift+" + k, "command": "example." + k} for k in "ADFK"]
    + [{"key": "ctrl+alt+" + k, "command": "demo." + k} for k in "QWERTYUIOP"],
)
save("Microsoft/PowerToys/settings.json", {"enabled": {"Peek": True}})
save(
    "Microsoft/PowerToys/Peek/settings.json",
    {"properties": {"ActivationShortcut": {"ctrl": True, "code": 32}}},
)

exe = Path(sys.argv[1]).resolve()
with Popen(
    [str(exe), "serve"],
    env=dict(os.environ, APPDATA=str(base), LOCALAPPDATA=str(base)),
    stdout=PIPE,
    encoding="utf8",
) as proc:
    try:
        url = proc.stdout.readline().strip()
        # A speculative idle socket must survive while other UI requests arrive.
        address = urlsplit(url)
        with socket.create_connection(
            (address.hostname, address.port), timeout=3
        ) as idle:
            time.sleep(0.25)
            idle.sendall(
                f"GET {address.path}ping HTTP/1.1\r\nHost: {address.netloc}\r\n\r\n".encode()
            )
            assert idle.recv(100).startswith(b"HTTP/1.1 200")
        with sync_playwright() as p:
            browser = p.chromium.launch(channel="msedge")
            page = browser.new_page(viewport={"width": 1140, "height": 875})
            errors = []
            page.on("pageerror", lambda err: errors.append(str(err)))
            page.set_default_timeout(4000)
            page.goto(url)
            page.wait_for_selector("#rows tr button")
            page.wait_for_selector("#alts button")
            if len(sys.argv) > 2:
                page.screenshot(path=sys.argv[2])
            page.wait_for_selector("#grid button:not([disabled])")
            page.wait_for_selector("#grid button")
            assert page.locator("#grid button").count() == 48
            page.click('#mods button:text-is("Win")')
            expect(page.locator("#layer")).to_have_text("Win + Ctrl + Shift")
            page.click('#mods button:text-is("Win")')
            expect(page.locator("#layer")).to_have_text("Ctrl + Shift")
            page.click("#again")
            expect(page.locator("#change")).to_contain_text("没有变化")
            import ctypes

            u = ctypes.windll.user32
            chosen = page.locator(".slot.available:not(.declared)").last
            name = chosen.inner_text()
            assert u.RegisterHotKey(None, 0x4052, 6, ord(name))
            try:
                page.get_by_role(
                    "button", name="Ctrl+Shift+" + name + " · 当前可注册", exact=True
                ).click()
                expect(page.locator(".slot.selected.busy")).to_have_text(name)
                page.click("#again")
                expect(page.locator("#change")).to_contain_text(name + " 已被占用")
                expect(page.locator(".slot.busy.changed")).to_contain_text([name])
            finally:
                assert u.UnregisterHotKey(None, 0x4052)
            page.click("#again")
            expect(page.locator("#change")).to_contain_text(name + " 当前可注册")
            page.locator(".slot.declared").first.click()
            page.click("#inspect")
            expect(page.locator("#inside .match").first).to_be_visible()
            page.click("#close")
            page.locator("#grid button").nth(3).click()
            expect(page.locator("#combo")).to_have_value("Ctrl+Shift+F4")
            page.click("#combo")
            page.keyboard.press("Control+Shift+K")
            expect(page.locator("#combo")).to_have_value("Ctrl+Shift+K")
            expect(page.locator("#combo")).to_be_focused()
            page.keyboard.down("Control")
            expect(page.locator("#combo")).to_have_value("Ctrl+…")
            for key in ("a", "j", "k", "c", "v", "f", "s", "p"):
                page.keyboard.press(key)
                expect(page.locator("#combo")).to_have_value("Ctrl+" + key.upper())
            page.keyboard.up("Control")
            page.keyboard.press("ControlRight+Shift+X")
            expect(page.locator("#combo")).to_have_value("Ctrl+Shift+X")
            page.keyboard.press("Escape")
            expect(page.locator("#combo")).not_to_be_focused()
            page.click("#caps")
            page.keyboard.press("Control+a")
            expect(page.locator("#combo")).to_have_value("Ctrl+A")
            page.click("#query")
            page.keyboard.type("check")
            page.keyboard.press("Control+a")
            page.keyboard.type("x")
            expect(page.locator("#query")).to_have_value("x")
            expect(page.locator("#combo")).to_have_value("Ctrl+A")
            page.fill("#query", "")
            page.click("#manual")
            page.fill("#manualKey", "F12")
            page.keyboard.press("Enter")
            expect(page.locator("#state")).to_contain_text("系统保留")
            page.click("#alts button")
            page.wait_for_selector("#alts button")
            page.click("#next")
            page.click("#prev")
            page.fill("#query", "PowerToys")
            assert "PowerToys" in page.inner_text("#rows")
            page.click("#rows tr button")
            page.click("#refresh")
            page.click("#mcp")
            page.wait_for_selector("pre")
            assert json.loads(page.inner_text("pre"))["mcpServers"]["keyscope"][
                "args"
            ] == ["mcp"]
            page.click("#close")
            with page.expect_download() as down:
                page.click("#save")
            assert json.loads(Path(down.value.path()).read_text(encoding="utf8"))[
                "bindings"
            ]
            page.set_viewport_size({"width": 390, "height": 840})
            page.wait_for_timeout(350)
            assert page.evaluate("document.documentElement.scrollWidth") == 390
            assert not errors, errors
            print(
                "UI tests passed",
                page.inner_text("#status"),
                page.evaluate("document.documentElement.scrollWidth"),
            )
            browser.close()
    finally:
        proc.terminate()
profile.cleanup()
