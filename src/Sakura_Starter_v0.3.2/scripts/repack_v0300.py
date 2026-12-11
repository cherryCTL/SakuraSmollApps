#!/usr/bin/env python3
"""Repack Sakura Starter v0.3.0 into the delivery zip.

Per AGENTS.md §5: copy the previous repack script, point it at the new
version, and deliver the zip into the download folder. The zip is cut from
the ONE canonical tree; build outputs, the dev inventory and caches never
ride along.
"""
import os
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
VERSION = "0.3.0"
OUT = os.path.join(os.path.dirname(ROOT), f"Sakura_Starter_v{VERSION}.zip")

EXCLUDE_DIRS = {"target", "dist", ".git", "__pycache__", "node_modules"}


def main() -> None:
    if os.path.exists(OUT):
        os.remove(OUT)
    count = 0
    with zipfile.ZipFile(OUT, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as bundle:
        for dirpath, dirnames, filenames in os.walk(ROOT):
            dirnames[:] = [d for d in dirnames if d not in EXCLUDE_DIRS]
            for name in filenames:
                if name.endswith((".pyc", ".log")):
                    continue
                path = os.path.join(dirpath, name)
                arc = os.path.join("sakura-starter", os.path.relpath(path, ROOT))
                bundle.write(path, arc)
                count += 1
    print(f"{OUT}: {count} files, {os.path.getsize(OUT) / 1_048_576:.1f} MiB")


if __name__ == "__main__":
    main()
