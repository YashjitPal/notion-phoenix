"""Exercise close-to-tray, one-instance handoff and quick search on a disposable profile."""
from smoke_windows import ROOT, user, windows, wait_for, CALLBACK, wintypes
import ctypes
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import time


def palettes(proc):
    found = []
    @CALLBACK
    def collect(hwnd, _):
        owner = wintypes.DWORD()
        user.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == proc.pid and user.IsWindowVisible(hwnd):
            rect = wintypes.RECT()
            user.GetClientRect(hwnd, ctypes.byref(rect))
            scale = user.GetDpiForWindow(hwnd) / 96
            if abs(rect.right / scale - 600) < 5 and abs(rect.bottom / scale - 408) < 5:
                found.append(hwnd)
        return True
    user.EnumWindows(collect, 0)
    return found


def shortcut_window(proc):
    handles = []
    @CALLBACK
    def collect(hwnd, _):
        owner = wintypes.DWORD()
        user.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == proc.pid:
            name = ctypes.create_unicode_buffer(128)
            user.GetClassNameW(hwnd, name, 128)
            if name.value == "global_hotkey_app":
                handles.append(hwnd)
        return True
    user.EnumWindows(collect, 0)
    return handles


def exercise():
    exe = ROOT / "target/release/nori.exe"
    with TemporaryDirectory() as temp:
        file = Path(temp) / "workspace.json"
        assert not file.with_suffix(".background").exists()  # First launch should register the tray.
        env = {**os.environ, "NORI_WORKSPACE": str(file), "NORI_DEMO": "1"}
        with subprocess.Popen([exe], env=env) as proc:
            try:
                main = wait_for(lambda: windows(proc))[0]
                time.sleep(1)
                user.PostMessageW(main, 0x10, 0, 0)
                wait_for(lambda: not user.IsWindowVisible(main))
                assert proc.poll() is None
                print("Primary window hidden")
                # Post WM_HOTKEY only to the fixture's registered handler. Avoid
                # sending real key presses to whichever desktop app has focus.
                key_window = wait_for(lambda: shortcut_window(proc))[0]
                # global-hotkey 0.11 / keyboard-types 0.8 modifier bits and Code::KeyK
                for mods, native in [(0x208, 6), (0x09, 3)]:
                    user.PostMessageW(key_window, 0x312, (mods << 16) | 29, (0x4B << 16) | native)
                palette = wait_for(lambda: palettes(proc))[0]
                time.sleep(.35)
                user.PostMessageW(palette, 0x100, 27, 0x00010001)
                user.PostMessageW(palette, 0x101, 27, 0xC0010001)
                wait_for(lambda: not palettes(proc))
                assert not user.IsWindowVisible(main)
                print("Shortcut handler opened search and Escape dismissed it")
                subprocess.run([exe, "--search"], env=env, check=True, timeout=8)
                popup = wait_for(lambda: palettes(proc))[0]
                time.sleep(.35)
                assert not user.IsWindowVisible(main)
                print("Quick search opened on its own")
                user.PostMessageW(popup, 0x100, 13, 0x001C0001)
                user.PostMessageW(popup, 0x101, 13, 0xC01C0001)
                wait_for(lambda: user.IsWindowVisible(main) and not palettes(proc))
                time.sleep(.4)
                assert proc.poll() is None
                print("Enter opened a result in the original window")
                user.PostMessageW(main, 0x10, 0, 0)
                wait_for(lambda: not user.IsWindowVisible(main))
                subprocess.run([exe], env=env, check=True, timeout=8)
                wait_for(lambda: user.IsWindowVisible(main))
                print("Relaunch restored the same session")
            finally:
                if proc.poll() is None:
                    proc.terminate()
                    proc.wait(5)


if __name__ == "__main__":
    exercise()
