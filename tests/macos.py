"""Run against the unpacked universal app on a logged-in Mac."""

import ctypes as ct
import json
import os
import subprocess
import sys
import tempfile
import urllib.request
from pathlib import Path


def test_competing_registration(free, query):
    # Keep the hotkey in a separate process from the CLI being tested.
    class HotKeyID(ct.Structure):
        _fields_ = [("signature", ct.c_uint32), ("id", ct.c_uint32)]

    carbon = ct.CDLL("/System/Library/Frameworks/Carbon.framework/Carbon")
    carbon.GetApplicationEventTarget.restype = ct.c_void_p
    carbon.RegisterEventHotKey.argtypes = [
        ct.c_uint32,
        ct.c_uint32,
        HotKeyID,
        ct.c_void_p,
        ct.c_uint32,
        ct.POINTER(ct.c_void_p),
    ]
    carbon.UnregisterEventHotKey.argtypes = [ct.c_void_p]
    target = carbon.GetApplicationEventTarget()
    for code, letter in enumerate("ASDFHGZXCV"):
        chord = "Cmd+Ctrl+Shift+" + letter
        if chord not in free:
            continue
        ref = ct.c_void_p()
        status = carbon.RegisterEventHotKey(
            code, 0x1300, HotKeyID(0x54537431, 1), target, 1, ct.byref(ref)
        )
        assert status == 0, status
        try:
            state = query("check", chord)["probe"]
            assert state["state"] == "busy", state
        finally:
            assert carbon.UnregisterEventHotKey(ref) == 0
        assert query("check", chord)["probe"]["state"] == "available"
        print("Competing registration detected and released", chord)
        return
    raise AssertionError("No free test letter")


exe = Path(sys.argv[1]).resolve()
with tempfile.TemporaryDirectory() as home:
    env = dict(os.environ, HOME=home)
    base = Path(home) / "Library/Application Support"
    for relative, value in [
        ("Code/User/keybindings.json", [{"key": "cmd+shift+a", "command": "sample"}]),
        (
            "KeyScope/bindings.json",
            [{"key": "⌘⇧A", "action": "Capture", "app": "Example", "global": True}],
        ),
    ]:
        path = base / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(value))

    def query(*args):
        return json.loads(subprocess.check_output([exe, *args], env=env, timeout=20))

    result = query("check", "Command+Shift+A")
    assert result["shortcut"] == "Cmd+Shift+A"
    assert any(row["app"] == "Example" for row in result["matches"])
    assert "Cmd+Shift+A" in query("scan")["possibleConflicts"]
    assert query("check", "⌘⌥K")["shortcut"] == "Cmd+Option+K"
    assert query("check", "⌃⇧M")["shortcut"] == "Ctrl+Shift+M"
    layout = query("map", "Cmd+Ctrl+Shift")
    assert len(layout["keys"]) == 48
    free = [
        row["shortcut"]
        for row in layout["keys"]
        if row["probe"]["state"] == "available"
    ]
    assert free, layout["keys"][0]
    assert query("check", free[0])["probe"]["state"] == "available"
    print("Temporary registration and release OK", len(free))
    test_competing_registration(free, query)
    requests = [
        dict(
            id=1,
            method="initialize",
            params=dict(
                protocolVersion="2025-06-18",
                capabilities={},
                clientInfo=dict(name="test", version="1"),
            ),
        ),
        dict(method="notifications/initialized"),
        dict(id=2, method="tools/list"),
        dict(
            id=3,
            method="tools/call",
            params=dict(name="check_shortcut", arguments=dict(shortcut="Cmd+Shift+A")),
        ),
    ]
    output = subprocess.check_output(
        [exe, "mcp"],
        env=env,
        text=True,
        input="".join(
            json.dumps(dict(jsonrpc="2.0", **request)) + "\n" for request in requests
        ),
        timeout=20,
    )
    rows = [json.loads(line) for line in output.splitlines()]
    assert len(rows[1]["result"]["tools"]) == 5
    assert (
        json.loads(rows[2]["result"]["content"][0]["text"])["shortcut"] == "Cmd+Shift+A"
    )
    with subprocess.Popen(
        [exe, "serve"], env=env, stdout=subprocess.PIPE, text=True
    ) as proc:
        try:
            url = proc.stdout.readline().strip()
            assert url.startswith("http://127.0.0.1:")
            assert (
                b'data-platform="macos"'
                in urllib.request.urlopen(url, timeout=5).read()
            )
            assert (
                len(
                    json.load(
                        urllib.request.urlopen(url + "map/Cmd+Shift", timeout=10)
                    )["keys"]
                )
                == 48
            )
        finally:
            proc.terminate()
    print("Browser and MCP OK")
    subprocess.run(
        [exe, "desktop"], env=dict(env, KEYSCOPE_UI_TEST="1"), timeout=35, check=True
    )
    print("Native WKWebView loaded the keyboard map and suggestions")
    if subprocess.run(["arch", "-x86_64", "/usr/bin/true"]).returncode == 0:
        intel = json.loads(
            subprocess.check_output(
                ["arch", "-x86_64", exe, "map", "Cmd+Shift"], timeout=20, env=env
            )
        )
        assert len(intel["keys"]) == 48
        print("Intel slice executed")
