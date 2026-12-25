import json
import os
import socket
import sys
import tempfile
import time
from pathlib import Path
from subprocess import PIPE, Popen
from urllib.parse import urlsplit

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
            "process": "KeyScope.exe",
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
            page = browser.new_page(
                viewport={"width": 1140, "height": 875}, locale="zh-CN"
            )
            errors = []
            page.on("pageerror", lambda err: errors.append(str(err)))
            page.set_default_timeout(4000)
            page.goto(url)
            page.wait_for_selector("#rows tr button")
            page.wait_for_selector("#alts button")
            page.wait_for_selector("#grid button:not([disabled])")
            page.emulate_media(color_scheme="dark")
            expect(page.locator("html")).to_have_attribute("data-theme", "dark")
            page.select_option("#theme", "light")
            expect(page.locator("html")).to_have_attribute("data-theme", "light")
            for option, heading in [
                ("ja", "ショートカット診断"),
                ("zh-TW", "快速鍵檢測"),
                ("en", "Shortcut Inspector"),
            ]:
                page.select_option("#language", option)
                expect(page.locator("h1")).to_have_text(heading)
                expect(page.locator("#inspect")).to_be_visible()
                page.set_viewport_size({"width": 390, "height": 840})
                assert page.evaluate("document.documentElement.scrollWidth") == 390, (
                    option
                )
                page.set_viewport_size({"width": 1140, "height": 875})
            expect(page.locator("#inspect")).to_have_text("Inspect sources")
            expect(page.locator("#legend")).to_contain_text("Available")
            expect(page.locator("#recordStatus")).to_contain_text("Click")
            page.click("#inspect")
            expect(page.locator("#inside .process").first).to_contain_text(
                "KeyScope.exe · Running"
            )
            page.click("#inside .retry")
            expect(page.locator("#inside .comparison")).to_contain_text("Previous")
            page.click("#close")
            with page.expect_response("**/appearance/en/dark"):
                page.select_option("#theme", "dark")
            page.reload()
            page.wait_for_selector("#alts button")
            expect(page.locator("#theme")).to_have_value("dark")
            expect(page.locator("#language")).to_have_value("en")
            expect(page.locator("html")).to_have_attribute("data-theme", "dark")
            import ctypes

            u = ctypes.windll.user32
            page.wait_for_selector("#grid button:not([disabled])")
            available = page.locator(".slot.available:not(.declared)").last
            key = available.inner_text()
            shortcut = "Ctrl+Shift+" + key
            bindings = json.loads(
                (base / "KeyScope/bindings.json").read_text(encoding="utf8")
            )
            bindings.extend(
                [
                    {
                        "app": "Example editor",
                        "key": shortcut,
                        "action": "Duplicate selection",
                        "global": False,
                    },
                    {
                        "app": "Python demo",
                        "key": shortcut,
                        "action": "Capture region",
                        "global": True,
                        "process": Path(sys.executable).name,
                    },
                ]
            )
            save("KeyScope/bindings.json", bindings)
            assert u.RegisterHotKey(None, 0x4051, 6, ord(key))
            try:
                page.click("#refresh")
                page.get_by_role(
                    "button", name=shortcut + " · In use · Configured", exact=True
                ).click()
                expect(page.locator("#desc")).to_contain_text("Check Python demo first")
                page.evaluate("window.scrollTo(0,0)")
                page.mouse.move(1, 1)
                if len(sys.argv) > 2:
                    directory = Path(sys.argv[2])
                    directory.mkdir(exist_ok=True, parents=True)
                    page.wait_for_selector(
                        "#notice:empty", state="attached", timeout=5500
                    )
                    page.screenshot(
                        path=directory / "preview-dark.png", animations="disabled"
                    )
                page.click("#inspect")
                expect(page.locator(".match").first).to_contain_text("Python demo")
                expect(page.locator(".match .risk")).to_have_count(1)
                if len(sys.argv) > 2:
                    page.locator("#modal").screenshot(
                        path=directory / "sources.png", animations="disabled"
                    )
            finally:
                assert u.UnregisterHotKey(None, 0x4051)
            page.click("#inside .retry")
            expect(page.locator(".comparison")).to_contain_text(
                "Previous · In use → Now · Available"
            )
            expect(page.locator(".match .risk")).to_have_count(0)
            page.click("#close")
            page.select_option("#theme", "light")
            if len(sys.argv) > 2:
                page.screenshot(path=directory / "preview.png", animations="disabled")
            page.click("#again")
            expect(page.locator("#change")).to_contain_text(key + " Available")
            page.select_option("#language", "auto")
            page.select_option("#theme", "system")
            page.emulate_media(color_scheme="light")
            expect(page.locator("html")).to_have_attribute("data-theme", "light")
            expect(page.locator("h1")).to_have_text("快捷键检测")
            page.wait_for_selector("#grid button:not([disabled])")
            page.wait_for_selector("#grid button")
            assert page.locator("#grid button").count() == 48
            page.click('#mods button:text-is("Win")')
            expect(page.locator("#layer")).to_have_text("Win + Ctrl + Shift")
            page.click('#mods button:text-is("Win")')
            expect(page.locator("#layer")).to_have_text("Ctrl + Shift")
            page.click("#again")
            expect(page.locator("#change")).to_contain_text("没有变化")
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
