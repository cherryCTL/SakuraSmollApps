#!/usr/bin/env python3
"""Run the TUI in a real PTY with a proper window size, feed keys, capture output."""
import os, pty, sys, time, fcntl, termios, struct, select

def run_tui(binary, cols, rows, keys_with_delays, total_timeout=20):
    pid, fd = pty.fork()
    if pid == 0:
        os.environ["TERM"] = "xterm-256color"
        os.environ["LANG"] = "en_US.UTF-8"
        os.environ.pop("NO_COLOR", None)
        os.execv(binary, [binary])
        os._exit(1)
    # set the pty window size
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))
    output = bytearray()
    start = time.time()
    key_index = 0
    next_key_at = time.time() + keys_with_delays[0][1] if keys_with_delays else None
    exited = False
    status = None
    while time.time() - start < total_timeout:
        # feed the next key when due
        if key_index < len(keys_with_delays) and time.time() >= next_key_at:
            key, _ = keys_with_delays[key_index]
            os.write(fd, key.encode())
            key_index += 1
            next_key_at = (
                time.time() + keys_with_delays[key_index][1]
                if key_index < len(keys_with_delays)
                else None
            )
        # check child exit
        try:
            done, status = os.waitpid(pid, os.WNOHANG)
            if done == pid:
                exited = True
                # drain remaining output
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
    if not exited:
        # The child may have exited between the last WNOHANG check and the
        # read failing; re-check before declaring it stuck.
        try:
            done, status = os.waitpid(pid, os.WNOHANG)
            if done == pid:
                exited = True
        except ChildProcessError:
            exited = True
    if not exited:
        os.kill(pid, 9)
        try:
            os.waitpid(pid, 0)
        except ChildProcessError:
            pass
    os.close(fd)
    return bytes(output), exited, status

if __name__ == "__main__":
    """Smoke-test the TUI in a PTY with a real window size.

    Usage: python3 scripts/pty_tui_smoke.py [path-to-binary] [cols] [rows]

    Re-run this on every declared terminal emulator baseline (kitty, GNOME
    Terminal, foot, ssh) before a release (Blueprint §24.3).
    """
    binary = sys.argv[1] if len(sys.argv) > 1 else "target/release/sakura-netscope-tui"
    cols = int(sys.argv[2]) if len(sys.argv) > 2 else 118
    rows = int(sys.argv[3]) if len(sys.argv) > 3 else 40
    out, exited, status = run_tui(binary, cols, rows, [("q", 3.0)], 20)
    text = out.decode("utf-8", "replace")
    print("EXITED:", exited, "STATUS:", status)
    print("HAS_DASHBOARD:", "Sakura" in text and "NetScope" in text)
    print("HAS_GLOBAL:", "GLOBAL" in text)
    print("HAS_INSIDE:", "INSIDE" in text)
    print("HAS_HINTS:", "Hints" in text)
    print("RESTORED_ALT_SCREEN:", "\x1b[?1049l" in text)
    print("OUTPUT_BYTES:", len(out))
