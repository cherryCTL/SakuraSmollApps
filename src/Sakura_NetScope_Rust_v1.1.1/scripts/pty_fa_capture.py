#!/usr/bin/env python3
"""Capture the raw byte stream of the FA TUI in a PTY and inspect the shaping.

v0.9.21: run once per emission mode —
    TERM_MODE=xterm-kitty  → run-shaping terminal (forms in LOGICAL order)
    TERM_MODE=xterm-256color → plain terminal (forms PRE-REVERSED)

Usage: pty_fa_capture.py [KEYS]   (binary via TUI_BIN, config via XDG_CONFIG_HOME)
"""
import os, pty, sys, time, fcntl, termios, struct, select

BINARY = os.environ.get("TUI_BIN", "/home/z/my-project/work/target/release/sakura-netscope-tui")
TERM_MODE = os.environ.get("TERM_MODE", "xterm-256color")
KEYS = sys.argv[1] if len(sys.argv) > 1 else ""
COLS, ROWS = 118, 40

pid, fd = pty.fork()
if pid == 0:
    os.environ["TERM"] = TERM_MODE
    os.environ["LANG"] = "en_US.UTF-8"
    os.environ["XDG_CONFIG_HOME"] = os.environ.get("XDG_CONFIG_HOME", "/tmp/xdgh")
    os.environ["HOME"] = "/home/z"
    os.execv(BINARY, [BINARY])
    os._exit(1)
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", ROWS, COLS, 0, 0))
output = bytearray()
start = time.time()
next_key_at = time.time() + 2.5
keys = list(KEYS) if KEYS else []
key_index = 0
while time.time() - start < 12:
    if key_index < len(keys) and time.time() >= next_key_at:
        os.write(fd, keys[key_index].encode())
        key_index += 1
        next_key_at = time.time() + 1.0
    try:
        done, _ = os.waitpid(pid, os.WNOHANG)
        if done == pid:
            while True:
                r, _, _ = select.select([fd], [], [], 0.2)
                if not r:
                    break
                try:
                    chunk = os.read(fd, 65536)
                except OSError:
                    break
                if not chunk:
                    break
                output.extend(chunk)
            break
    except ChildProcessError:
        break
    r, _, _ = select.select([fd], [], [], 0.1)
    if r:
        try:
            chunk = os.read(fd, 65536)
        except OSError:
            break
        if not chunk:
            break
        output.extend(chunk)
if True:
    try:
        os.kill(pid, 9)
        os.waitpid(pid, 0)
    except Exception:
        pass
os.close(fd)
data = bytes(output)
open("/tmp/tui_capture.bin", "wb").write(data)
print(f"MODE={TERM_MODE} CAPTURED_BYTES: {len(data)}")

text = data.decode("utf-8", "replace")
import re

def cps(s):
    return " ".join(f"{ord(c):04X}" for c in s)

# 1. No ZWNJ may ever reach the wire (the shaper consumes it).
print("ZWNJ on wire:", "\u200c" in text)

# 2. Presentation forms ARE on the wire (the app shapes).
forms = [c for c in text if 0xFB50 <= ord(c) <= 0xFDFF or 0xFE70 <= ord(c) <= 0xFEFF]
print("presentation forms on wire:", len(forms))

# 3. Show the shaped render of a known compound so the letter-order model
#    can be eyeballed per mode.
expect = {
    # می‌کند shaped (logical): م-init ی-fin ک-init ن-med د-fin
    "MI_KONAD_logical": "\uFEE3\uFBFD\uFB90\uFEE8\uFEAA",
    # سلام shaped (logical): س-init lam-alef-final م-isol
    "SALAM_logical": "\uFEB3\uFEFC\uFEE1",
}
for name, seq in expect.items():
    if seq in text:
        print(f"{name}: PRESENT (logical)")
    elif seq[::-1] in text:
        print(f"{name}: PRESENT (reversed — plain-terminal emission)")
    else:
        print(f"{name}: absent")
