"""Package an x86 or x64 Windows build into a new directory with Python 3.11+."""

import argparse
import ctypes as ct
import shutil
import struct
from ctypes import wintypes as win
from pathlib import Path

root = Path(__file__).resolve().parents[1]


def architecture(path):
    with path.open("rb") as binary:
        if binary.read(2) != b"MZ":
            raise ValueError(f"Invalid Windows executable {path}")
        binary.seek(0x3C)
        offset = int.from_bytes(binary.read(4), "little")
        binary.seek(offset)
        if binary.read(4) != b"PE\0\0":
            raise ValueError(f"Missing PE header in {path}")
        machine = int.from_bytes(binary.read(2), "little")
    arch = {0x14C: "x86", 0x8664: "x64"}.get(machine)
    if not arch:
        raise ValueError(f"Unsupported machine {machine:#x} in {path}")
    return arch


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
    parser.add_argument("--arch", choices=["x86", "x64"])
    args = parser.parse_args()
    source = args.build / "keyscope.exe"
    arch = architecture(source)
    if args.arch and arch != args.arch:
        parser.error(f"Expected {args.arch}, found {arch}")
    dll = args.build / "WebView2Loader.dll"
    if dll.exists() and architecture(dll) != arch:
        parser.error(f"WebView2Loader.dll must match the {arch} executable")
    if not dll.exists() and b"webview2loader.dll\0" in source.read_bytes().lower():
        parser.error(f"Place the {arch} WebView2Loader.dll alongside the GNU build")
    dest = args.destination
    dest.mkdir(parents=True)
    exe = dest / "KeyScope.exe"
    shutil.copyfile(source, exe)
    embed_icon(exe)
    if dll.exists():
        shutil.copyfile(dll, dest / dll.name)
    (dest / "assets").mkdir()
    for image in ("preview.png", "preview-dark.png", "sources.png"):
        shutil.copyfile(root / "assets" / image, dest / "assets" / image)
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
