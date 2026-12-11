#!/usr/bin/env bash
# v0.9.106: the session build environment (the successor of 
# scripts/env0105.env). Sources everything a cargo build/test of this
# workspace needs inside the recycled sandbox:
#   · the rustup toolchain  — /home/z/my-project/toolchain  (rustc 1.100.1)
#   · the cargo home        — work/SakuraDevInv/cargo       (the registry)
#   · the GTK/webkit sysroot — /home/z/my-project/sysroot   (dev headers)
#   · the debug-profile trim  — CARGO_PROFILE_*_DEBUG=0     (the 9.9G disk)
source /home/z/my-project/work/scripts/env0106.env "$@"
