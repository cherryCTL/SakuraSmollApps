#!/usr/bin/env python3
"""v0.9.107 lifecycle verification — drive the REAL TUI through the whole
install → update → uninstall lifecycle in a PTY, with an isolated HOME and a
fake running AppImage (the APPIMAGE env points at a plain file; every step
the shared backend performs is real: the copy, the .desktop entry, the PATH
wrapper, the trashed sources, the update's replacement sweep, the uninstall
cleanup).

Three sessions, three isolated HOMEs:
  1) INSTALL  — the not-installed setup gate (Live → TUI), About → Install,
     Confirm with the defaults; the copy, the entry, the wrapper and the
     trashed source are asserted on disk.
  2) UPDATE   — a pre-seeded OLDER copy (0.9.103) in ~/Applications: the
     startup local offer appears, Enter accepts, the flight replaces the old
     copy (trashed) with the running build's canonical 0.9.107 name and
     rebuilds the entry.
  3) UNINSTALL — the same HOME as (2): About → Uninstall, every discovered
     item selected (the count is read off the FULL repaint a PTY resize
     forces), Confirm; the installed artifacts are gone (trashed).

Usage: python3 scripts/v0107_lifecycle.py [path-to-tui-binary]
"""
import os
import pty
import re
import shutil
import struct
import sys
import tempfile
import fcntl
import termios
import select
import time
from pathlib import Path

BINARY = sys.argv[1] if len(sys.argv) > 1 else "target/debug/sakura-netscope-tui"
BINARY = os.path.abspath(BINARY)
VERSION = "0.9.107"
ARCH = "x86_64"
CANONICAL = f"SakuraNetScope-{VERSION}-{ARCH}.AppImage"
OLD_COPY = "SakuraNetScope-0.9.103-x86_64.AppImage"
CTRL_8 = "\x1b[56;5u"  # CSI-u: codepoint '8', modifier 5 = Ctrl
RESULTS = {}


class TuiPty:
    def __init__(self, home, cols=118, rows=40, extra_env=None):
        self.home = home
        pid, fd = pty.fork()
        if pid == 0:
            env = {
                "HOME": home,
                "TERM": "xterm-256color",
                "LANG": "en_US.UTF-8",
                "PATH": "/usr/bin:/bin",
                "XDG_RUNTIME_DIR": home,
            }
            env.update(extra_env or {})
            os.environ.clear()
            os.environ.update(env)
            os.chdir(home)
            os.execv(BINARY, [BINARY])
            os._exit(1)
        self.pid, self.fd = pid, fd
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))
        self.buffer = bytearray()

    def _read(self, timeout=0.05):
        r, _, _ = select.select([self.fd], [], [], timeout)
        if r:
            try:
                chunk = os.read(self.fd, 65536)
            except OSError:
                return False
            if chunk:
                self.buffer.extend(chunk)
                return True
        return False

    def send(self, keys, settle=0.5, max_wait=6.0):
        os.write(self.fd, keys.encode() if isinstance(keys, str) else keys)
        start = time.time()
        last = time.time()
        while time.time() - start < max_wait and time.time() - last < settle:
            if self._read(0.05):
                last = time.time()
        return self.text()

    def text(self):
        return self.buffer.decode("utf-8", "replace")

    def full_frame(self):
        """Force ONE full repaint with a resize, then return the ANSI-stripped
        NEW bytes of exactly that frame — ratatui's diff renderer otherwise
        only emits changed rows, so counting rendered rows needs the resize
        trick (and only the post-resize slice, never the whole buffer)."""
        mark = len(self.buffer)
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", 41, 118, 0, 0))
        time.sleep(0.3)
        last = time.time()
        while time.time() - last < 0.6:
            if self._read(0.05):
                last = time.time()
        raw = bytes(self.buffer[mark:]).decode("utf-8", "replace")
        # Back to the working size; the repaint it triggers is drained but
        # deliberately NOT part of the returned frame.
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 118, 0, 0))
        time.sleep(0.2)
        deadline = time.time() + 1.0
        while time.time() < deadline:
            self._read(0.05)
        clean = re.sub(r"\x1b\[[0-9;?]*[a-zA-Z]", "", raw)
        clean = re.sub(r"\x1b\][^\x07]*\x07", "", clean)
        return clean.replace("\x1b", "")

    def quit(self, timeout=10):
        self.send("q", settle=0.4, max_wait=2.0)
        deadline = time.time() + timeout
        while time.time() < deadline:
            try:
                done, _ = os.waitpid(self.pid, os.WNOHANG)
                if done == self.pid:
                    return True
            except ChildProcessError:
                return True
            self._read(0.1)
        try:
            os.kill(self.pid, 9)
            os.waitpid(self.pid, 0)
        except (ProcessLookupError, ChildProcessError):
            pass
        return False


def check(name, ok, detail=""):
    RESULTS[name] = bool(ok)
    print(f"{name}: {'PASS' if ok else 'FAIL'}" + (f"  ({detail})" if detail else ""))


def fresh_home(tag):
    home = Path(tempfile.mkdtemp(prefix=f"sakura-{tag}-"))
    (home / "Applications").mkdir()
    (home / ".local" / "share").mkdir(parents=True)
    return home


def fake_appimage(home, name=CANONICAL):
    """A stand-in for the running AppImage — the backend copies it verbatim
    under its own name, so it carries the canonical release name exactly
    like a real downloaded AppImage does."""
    path = home / name
    path.write_bytes(f"SAKURA-FAKE-APPIMAGE {name}\n".encode())
    return path


def session_install():
    print("── Session 1: the INSTALL flow ─────────────────────────────")
    home = fresh_home("install")
    running = fake_appimage(home)
    tui = TuiPty(str(home), extra_env={"APPIMAGE": str(running)})
    out = tui.send("", settle=1.2, max_wait=4.0)
    # The NOT-INSTALLED setup gate opens first (nothing installed here).
    check("S1 gate shown", "Setup" in out or "SETUP" in out.upper() or "Live" in out, "boot screen")
    # Walk: Theme → Interface → Actions; step the interface ring onto the
    # TUI answer (a 2-entry ring — one step lands on the other entry), then
    # Live (armed by default) records the setup and enters the app.
    tui.send("\x1b[B", 0.4)              # focus Interface
    tui.send("\x1b[C", 0.4)              # step the ring to the TUI entry
    tui.send("\x1b[B", 0.4)              # focus Actions
    out = tui.send("\r", 0.8, max_wait=4.0)   # Live → the dashboard
    check("S1 live entered", "GLOBAL" in out or "NetScope" in out)
    # About (Ctrl+8) → the action row's Install face (nothing installed yet).
    out = tui.send(CTRL_8, 0.8, max_wait=4.0)
    check("S1 about page", "Sakura" in out and "NetScope" in out)
    out = tui.send("\r", 0.8, max_wait=4.0)   # opens the Install page
    check("S1 install page", "Install" in out and ("WHERE" in out or "Copy" in out or "DESKTOP INTEGRATION" in out))
    # Defaults: copy on (~/Applications), entry on, desktop off, PATH on,
    # trash-source on. Walk to the actions row (7 rows below Copy), arm
    # Confirm, run it.
    for _ in range(7):
        tui.send("\x1b[B", 0.25, max_wait=1.5)
    tui.send("\x1b[C", 0.3)              # arm Confirm (Cancel is armed first)
    out = tui.send("\r", 1.0, max_wait=8.0)   # the run
    time.sleep(3.0)                      # the spawn_blocking install finishes
    tui._read(0.5)
    out = tui.text()
    installed_copy = home / "Applications" / CANONICAL
    entry = home / ".local/share/applications/sakura-netscope.desktop"
    wrapper = home / ".local/bin/sakura-netscope"
    check("S1 copy landed", installed_copy.is_file(), str(installed_copy))
    check("S1 entry written", entry.is_file(), str(entry))
    check("S1 wrapper written", wrapper.is_file(), str(wrapper))
    if entry.is_file():
        body = entry.read_text()
        check("S1 entry exec", CANONICAL in body, "Exec points at the installed copy")
    trash_files = home / ".local/share/Trash/files"
    check(
        "S1 source trashed",
        trash_files.is_dir() and any(trash_files.iterdir()),
        "the checked trash-source box moved the running copy",
    )
    check("S1 clean exit", tui.quit())
    shutil.rmtree(home, ignore_errors=True)


def session_update():
    print("── Session 2: the UPDATE flow (the startup local offer) ────")
    home = fresh_home("update")
    # An OLDER installed copy — the startup check must offer the update.
    old = home / "Applications" / OLD_COPY
    old.write_bytes(b"SAKURA-FAKE-OLD-0.9.103\n")
    running = fake_appimage(home)
    tui = TuiPty(str(home), extra_env={"APPIMAGE": str(running)})
    out = tui.send("", settle=1.6, max_wait=6.0)
    # Installed (a home-folder AppImage exists) → no setup gate; the local
    # offer popup opens on the dashboard.
    check("S2 dashboard", "GLOBAL" in out or "NetScope" in out)
    check("S2 offer shown", ("update" in out.lower() or "0.9.107" in out) and "0.9.103" not in out[:200])
    # Enter = the ✓ answer — the local update runs (copy, trash sweep,
    # entry rebuild).
    out = tui.send("\r", 1.2, max_wait=8.0)
    time.sleep(4.0)
    tui._read(0.5)
    out = tui.text()
    new_copy = home / "Applications" / CANONICAL
    trash_files = home / ".local/share/Trash/files"
    trashed = sorted(p.name for p in trash_files.iterdir()) if trash_files.is_dir() else []
    entry = home / ".local/share/applications/sakura-netscope.desktop"
    check("S2 new copy landed", new_copy.is_file(), str(new_copy))
    check("S2 old copy trashed", OLD_COPY in trashed, f"trash: {trashed}")
    check("S2 entry rebuilt", entry.is_file(), str(entry))
    if entry.is_file():
        check("S2 entry points at new", CANONICAL in entry.read_text())
    check("S2 no panic", "panicked" not in out)
    check("S2 clean exit", tui.quit())
    return home, running


def session_uninstall(home, running):
    print("── Session 3: the UNINSTALL flow ───────────────────────────")
    tui = TuiPty(str(home), extra_env={"APPIMAGE": str(running)})
    out = tui.send("", settle=1.6, max_wait=6.0)
    check("S3 dashboard", "GLOBAL" in out or "NetScope" in out)
    # About → Down (the Uninstall button) → Enter.
    tui.send(CTRL_8, 0.8, max_wait=4.0)
    tui.send("\x1b[B", 0.4)              # focus_row 1 = Uninstall
    out = tui.send("\r", 1.2, max_wait=6.0)   # opens the Uninstall page
    time.sleep(2.0)                      # the item discovery task settles
    tui._read(0.5)
    check("S3 uninstall page", "REMOVABLE" in tui.text().upper() or "Cancel" in tui.text())
    # Count the item rows from a FULL repaint (the resize trick) so the
    # selection walk knows exactly where the list ends.
    frame = tui.full_frame()
    checkbox_rows = len(re.findall(r"\[ \]|\[x\]", frame))
    # The frame's checkbox-shaped rows are the removable items PLUS the one
    # BACKUP switch row ("[ ] Back up… (b)") — the walk counts items only.
    n_items = checkbox_rows - 1
    check("S3 items found", n_items >= 3, f"{n_items} removable item rows (+1 backup switch)")
    # Select every item (Space toggles the focused row, Down walks; a
    # missing item never selects — the product's own disabled-checkbox
    # rule). The walk's last Down lands on Backup; ONE more Down reaches
    # the actions row (Actions wraps back to Items, so never two).
    for _ in range(n_items):
        tui.send(" ", 0.18, max_wait=1.0)
        tui.send("\x1b[B", 0.18, max_wait=1.0)
    tui.send("\x1b[B", 0.3)              # Backup → Actions
    tui.send("\x1b[C", 0.3)              # arm Confirm (Cancel is armed first)
    out = tui.send("\r", 1.2, max_wait=8.0)
    time.sleep(4.0)
    tui._read(0.5)
    out = tui.text()
    trash_files = home / ".local/share/Trash/files"
    trashed = sorted(p.name for p in trash_files.iterdir()) if trash_files.is_dir() else []
    check("S3 copy removed", not (home / "Applications" / CANONICAL).exists())
    check("S3 entry removed", not (home / ".local/share/applications/sakura-netscope.desktop").exists())
    check("S3 wrapper removed", not (home / ".local/bin/sakura-netscope").exists())
    check("S3 copy in trash", CANONICAL in trashed, f"trash: {trashed}")
    check("S3 no panic", "panicked" not in out)
    check("S3 clean exit", tui.quit())
    shutil.rmtree(home, ignore_errors=True)


def main():
    print(f"Binary: {BINARY}")
    session_install()
    home, running = session_update()
    session_uninstall(home, running)
    failed = [k for k, v in RESULTS.items() if not v]
    print("")
    print(f"TOTAL: {len(RESULTS) - len(failed)}/{len(RESULTS)} passed")
    if failed:
        print("FAILED:", ", ".join(failed))
        sys.exit(1)
    print("ALL LIFECYCLE CHECKS PASSED")


if __name__ == "__main__":
    main()
