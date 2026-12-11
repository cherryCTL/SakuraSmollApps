#!/usr/bin/env bash
# v0.9.107 REAL-APP verification — run the built AppImage under Xvfb with a
# seeded HOME and capture one still per material style, so the Aqua opacity
# fix and the Default/Aero layering are verified on the SHIPPED artifact's
# own DOM (not the preview HTML).
#
# Usage: bash scripts/v0107_real_shots.sh <appimage> <outdir>
set -euo pipefail

APPIMAGE="$(readlink -f "${1:?appimage path}")"
OUT="${2:?output dir}"
mkdir -p "$OUT"

# The seeded home: settings for the SNOW waterfall on both surfaces, the
# setup record pre-answered so the Requirements gate stays out of the way.
seed_home() {
  local home="$1" material="$2"
  rm -rf "$home"
  mkdir -p "$home/.config/SakuraSuit/sakura_netscope"
  cat > "$home/.config/SakuraSuit/sakura_netscope/settings.toml" <<EOF
schema_version = 8
theme = "violet-purple"
appearance = "dark"
material_style = "$material"
window_control_style = "normal"
waterfall_animation = "snow"
animation_level = "full"
sidebar_waterfall = true
content_waterfall = true
reduced_motion = false
language = "en"
tui_setup_answered = true
EOF
  cat > "$home/.config/SakuraSuit/sakura_netscope/setup.toml" <<EOF
schema_version = 1
completed = true
app_version = "0.9.107"
verified_must_ids = ["shared-ping", "gui-webkit2gtk", "gui-gtk3"]
EOF
}

shoot_one() {
  local material="$1" label="$2" settle="${3:-14}"
  local home="/tmp/v0107-home-$material"
  seed_home "$home" "$material"
  local extra_env=()
  # The webkit stack rides the session sysroot (the native AppImage's own
  # build-time libs) — the env script covers LD_LIBRARY_PATH.
  # The sandbox has no FUSE — the AppImage runs in extract-and-run mode
  # (the same fallback build.sh itself applies on FUSE-less machines).
  # WEBKIT_EXEC_PATH points the webview at the sysroot's helper
  # processes; the DMABUF renderer is disabled for the software-only
  # Xvfb framebuffer (the standard headless-webkit pair).
  env HOME="$home" APPIMAGE="$APPIMAGE" APPIMAGE_EXTRACT_AND_RUN=1 \
    WEBKIT_EXEC_PATH=/home/z/my-project/sysroot/usr/lib/x86_64-linux-gnu/webkit2gtk-4.1 \
    WEBKIT_DISABLE_DMABUF_RENDERER=1 \
    "$APPIMAGE" --gui &
  local app_pid=$!
  # Let the snow fly and the bank settle, then freeze the display into a PNG.
  sleep "$settle"
  ffmpeg -hide_banner -loglevel error -y -f x11grab -video_size 1280x800 \
    -i "$DISPLAY" -frames:v 1 "$OUT/v0107_real_${label}.png"
  kill "$app_pid" 2>/dev/null || true
  wait "$app_pid" 2>/dev/null || true
  echo "shot: $OUT/v0107_real_${label}.png"
}

# Session environment (toolchain + webkit sysroot), then a dedicated Xvfb.
source /home/z/my-project/work/scripts/env0106.sh
export DISPLAY=:107
Xvfb "$DISPLAY" -screen 0 1280x800x24 &
trap 'kill %1 2>/dev/null || true' EXIT
sleep 1.5

shoot_one default default 16
shoot_one aqua aqua 16
shoot_one aero aero 16

echo "done"
