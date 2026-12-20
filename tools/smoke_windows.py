"""Post input only to an isolated Nori build. No screen capture or global input.

Uses the original Windows test layout (1920 physical pixels, 125% scaling).
Run after cargo build --locked. Pass --release to exercise the optimized build.
The test workspace is temporary.
"""
import argparse
import ctypes
from ctypes import wintypes
import json
import os
from pathlib import Path
from subprocess import Popen, TimeoutExpired
from tempfile import TemporaryDirectory
import time

ROOT = Path(__file__).resolve().parents[1]
user = ctypes.windll.user32
user.SetProcessDPIAware()
CALLBACK = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)


def windows(proc):
    result = []
    @CALLBACK
    def collect(hwnd, _):
        owner = wintypes.DWORD()
        user.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == proc.pid and user.IsWindowVisible(hwnd):
            title = ctypes.create_unicode_buffer(128)
            user.GetWindowTextW(hwnd, title, 128)
            if title.value == "Notion Phoenix":
                result.append(hwnd)
        return True
    user.EnumWindows(collect, 0)
    return result


def wait_for(get, timeout=10):
    until = time.monotonic() + timeout
    while time.monotonic() < until:
        if value := get():
            return value
        time.sleep(.1)
    raise TimeoutError("Nori did not reach the expected state")


def exercise(proc, path):
    hwnd = wait_for(lambda: windows(proc))[0]
    time.sleep(.8)
    bounds = wintypes.RECT()
    user.GetClientRect(hwnd, ctypes.byref(bounds))
    if bounds.right != 1920 or bounds.bottom < 900 or user.GetDpiForWindow(hwnd) != 120:
        raise RuntimeError("The Windows smoke test requires a 1920px wide primary display at 125%.")

    def post(message, key, data):
        owner = wintypes.DWORD()
        user.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if proc.poll() is not None or owner.value != proc.pid:
            raise RuntimeError("Test window closed")
        if not user.PostMessageW(hwnd, message, key, data):
            raise RuntimeError("Could not post event to test window")

    def click(x, y, right=False):
        point = x + y * 65536
        post(0x200, 0, point)
        time.sleep(.16)
        post(0x204 if right else 0x201, 2 if right else 1, point)
        time.sleep(.1)
        post(0x205 if right else 0x202, 0, point)
        time.sleep(.32)

    def enter(text=""):
        for char in text:
            post(0x102, ord(char), 1)
            time.sleep(.065)
        time.sleep(.16)
        post(0x100, 13, 0x1C0001)
        time.sleep(.1)
        post(0x101, 13, 0xC01C0001)
        time.sleep(.35)

    def saved(step, check):
        # Wait for persistence, never repeat the input that produced it.
        def ready():
            if proc.poll() is not None:
                raise RuntimeError(f"Nori exited during {step}")
            if path.exists():
                data = state()
                if check(data):
                    return data
        try:
            return wait_for(ready, timeout=4)
        except TimeoutError as error:
            data = state() if path.exists() else {}
            snapshot = {k: data.get(k) for k in ("active_tab", "tabs", "active_group", "pinned", "commands")}
            raise AssertionError((step, snapshot)) from error

    def command(x, index):
        click(x, 22, True)
        separators = int(index >= 2) + int(index >= 7)
        click(x+100, 22+int((20+28*index+9*separators)*1.25))

    def state():
        return json.loads(path.read_text(encoding="utf8"))

    click(1630, 22)  # Connect Notion opens Settings.
    # GPUI uses its last pointer position to answer WM_NCHITTEST.
    for x, expected in [(1778, 8), (1835, 9), (1892, 20)]:
        screen = wintypes.POINT(x, 22)
        if not user.ClientToScreen(hwnd, ctypes.byref(screen)):
            raise RuntimeError("Could not locate the test window")
        point = (screen.x & 0xffff) | ((screen.y & 0xffff) << 16)
        # Wait for GPUI to paint the hover frame after opening Settings.
        # A real pointer event can also interrupt the posted WM_MOUSEMOVE.
        for attempt in range(10):
            post(0x200, 0, x + 22 * 65536)
            time.sleep(.12)
            hit = user.SendMessageW(hwnd, 0x84, 0, point)
            if hit == expected:
                break
        assert hit == expected, ("Settings caption button", x, expected, hit)
    print("Settings exposes minimize, maximize and close to Windows")
    click(490, 22)
    initial = saved("activate first tab", lambda s: s["active_tab"] == 0 and s["tabs"])
    command(490, 2)  # Duplicate
    after = saved("duplicate tab", lambda s: s["tabs"][:2] == [initial["tabs"][0]]*2)
    assert after["pages"] == initial["pages"]
    command(490, 3)  # Pin
    saved("pin tab", lambda s: s["pinned"] == 1)
    command(565, 8)  # Close other tabs
    saved("two tabs", lambda s: len(s["tabs"]) == 2)
    command(565, 6)  # Reopen
    saved("reopen tab", lambda s: len(s["tabs"]) == len(initial["tabs"]) + 1)
    assert state()["active_tab"] == 1
    command(565, 4)
    enter("Reading")
    saved("switch group", lambda s: s["active_group"] == 1)
    assert state()["groups"][1]["name"] == "Reading"
    click(744, 22)   # Plus button
    enter()
    saved("two tabs", lambda s: len(s["tabs"]) == 2)
    assert len(state()["pages"]) == len(initial["pages"])
    print("Tab commands, group switch and new-tab search passed")

    click(307, 24)
    enter("Commands")
    saved("create Commands page", lambda s: s["pages"][-1]["title"] == "Commands")

    def insert(query, expected):
        previous = len(state()["commands"])
        enter("/" + query)
        try:
            wait_for(lambda: len(state()["commands"]) == previous + 1, timeout=3)
        except TimeoutError as error:
            raise AssertionError((query, state()["pages"][-1]["blocks"])) from error
        snapshot = state()
        blocks = snapshot["pages"][-1]["blocks"]
        index = -2 if expected == "Divider" else -1
        assert blocks[index]["kind"] == expected, (query, blocks, snapshot["commands"])

    insert("h3", "Heading3")
    enter("First")
    saved("heading and new paragraph", lambda s: len(s["pages"][-1]["blocks"]) == 2
          and s["pages"][-1]["blocks"][0]["text"] == "First"
          and s["pages"][-1]["blocks"][1]["kind"] == "Text")
    insert("todo", {"Todo": False})
    enter("Example")
    saved("continued task", lambda s: s["pages"][-1]["blocks"][-1]["kind"] == {"Todo": False}
          and not s["pages"][-1]["blocks"][-1]["text"])
    enter()  # Finish the list before replacing its empty text paragraph.
    saved("leave task list", lambda s: s["pages"][-1]["blocks"][-1]["kind"] == "Text")
    insert("divider", "Divider")
    insert("number", "Numbered")
    enter("First item")
    page = state()["pages"][-1]
    assert page["title"] == "Commands"
    kinds = [b["kind"] for b in page["blocks"]]
    assert kinds == [
        "Heading3", {"Todo": False}, "Divider", "Numbered", "Numbered"], (page["blocks"], state()["commands"])
    assert len(state()["commands"]) == 4
    click(1888, 73)
    enter("full width")
    saved("full width", lambda s: s["pages"][-1]["wide"])
    print("Slash commands, list continuation and page action filtering passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--release", action="store_true")
    parser.add_argument("--exe", type=Path)
    args = parser.parse_args()
    profile = "release" if args.release else "debug"
    executable = args.exe or ROOT / "target" / profile / "nori.exe"
    with TemporaryDirectory() as tmp:
        path = Path(tmp) / "test.json"
        path.with_suffix(".background").write_text("off")  # Test explicit quit on close.
        with Popen([executable], env={**os.environ, "NORI_WORKSPACE": str(path), "NORI_DEMO": "1"}) as proc:
            try:
                exercise(proc, path)
            finally:
                for window in windows(proc):
                    user.PostMessageW(window, 0x10, 0, 0)
                try:
                    proc.wait(5)
                except TimeoutExpired:
                    proc.terminate()
                    raise
        if proc.returncode:
            raise RuntimeError(f"Nori exited with {proc.returncode}")
