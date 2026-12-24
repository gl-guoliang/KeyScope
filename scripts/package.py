"""Package a Windows x64 build. Python 3.11+ and an empty destination required."""

import argparse
import ctypes as ct
from ctypes import wintypes as win
from pathlib import Path
import shutil
import struct

root = Path(__file__).resolve().parents[1]


def embed_icon(exe):
    kernel = ct.WinDLL("kernel32", use_last_error=True)
    begin = kernel.BeginUpdateResourceW
    begin.argtypes = [win.LPCWSTR, win.BOOL]
    begin.restype = win.HANDLE
    update = kernel.UpdateResourceW
    update.argtypes = [
        win.HANDLE,
        ct.c_void_p,
        ct.c_void_p,
        win.WORD,
        ct.c_void_p,
        win.DWORD,
    ]
    finish = kernel.EndUpdateResourceW
    finish.argtypes = [win.HANDLE, win.BOOL]
    handle = begin(str(exe), False)
    if not handle:
        raise ct.WinError(ct.get_last_error())

    def store(kind, number, data):
        if not update(handle, kind, number, 0, data, len(data)):
            raise ct.WinError(ct.get_last_error())

    try:
        sizes = [16, 24, 32, 48, 64, 128, 256]
        group = struct.pack("<HHH", 0, 1, len(sizes))
        for i, size in enumerate(sizes, start=1):
            png = (root / f"assets/keyscope-{size}.png").read_bytes()
            store(3, i, png)
            side = size % 256
            group += struct.pack("<BBBBHHIH", side, side, 0, 0, 1, 32, len(png), i)
        store(14, 1, group)
    except BaseException:
        finish(handle, True)
        raise
    if not finish(handle, False):
        raise ct.WinError(ct.get_last_error())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    dest = args.destination
    dest.mkdir(parents=True)
    exe = dest / "KeyScope.exe"
    shutil.copyfile(args.build / "keyscope.exe", exe)
    embed_icon(exe)
    dll = args.build / "WebView2Loader.dll"
    if dll.exists():
        shutil.copyfile(dll, dest / dll.name)
    elif b"webview2loader.dll\0" in exe.read_bytes().lower():
        raise FileNotFoundError("Place x64 WebView2Loader.dll alongside the GNU build.")
    for name in (
        "LICENSE",
        "THIRD-PARTY.md",
        "README.md",
        "README.zh-CN.md",
        "README.zh-TW.md",
        "README.ja.md",
        "WebView2-LICENSE.txt",
        "WebView2-NOTICE.txt",
        "PRIVACY.md",
        "CHANGELOG.md",
    ):
        shutil.copyfile(root / name, dest / name)
    (dest / "KeyScope-Web.cmd").write_bytes(
        b'@echo off\r\nstart "" "%~dp0KeyScope.exe" web\r\n'
    )


if __name__ == "__main__":
    main()
