#!/usr/bin/env bash
# =============================================================================
#  Sakura NetScope — TUI network monitor
#  Current release: v2.0.0
#  Sakura TUI family styling: shared themes, frames and blossom branding.
#  Built to the Sakura blueprint 1.6.0; unified palette appearances and adaptive light surfaces.
#
#  Measures real connectivity and shows two independent panels:
#     GLOBAL   international internet
#     INSIDE   Iranian domestic ("national") internet
#  Each panel has two groups, separated by a line:
#     PROVIDERS  operators / backbones / clouds that carry the traffic
#     SITES      well-known websites
#
#  USAGE
#     sakura-netscope                   interactive TUI dashboard
#     sakura-netscope --once            measure, print one frame, exit
#     sakura-netscope --diag            tool / capability diagnostics
#     sakura-netscope --uninstall       remove the installed copy (asks first)
#     sakura-netscope --install-mode    choose Demo / Local / System-wide again
#     sakura-netscope --demo|--local|--system  set installation mode explicitly
#     sakura-netscope --write-config    create editable providers.conf + speedtest.conf
#     sakura-netscope --privacy         start in privacy mode (see key p)
#     sakura-netscope --speedtest       run the speed test once (text output)
#     options: --cycles N  --cols N  --rows N  --ascii  --color  --no-install
#              --theme NAME  --appearance dark|light  --list-themes  --no-color  --version  --help
#
#  KEYS
#     q quit / Ctrl+C quit   Space pause/resume   Tab switch panel
#     Up/Down select   Enter details   s settings   p privacy
#     h SSH   v traffic watch   w speed test   t test mirrors   d diagnostics
#     , previous theme   . next theme   / toggle Dark/Light
#     +/- refresh interval   Settings toggles each GLOBAL/INSIDE scan group
#     Printable shortcuts use physical base-layout keys via Kitty protocol when
#     supported; older terminals fall back to the active keyboard layout.
#
#  INSTALL / UNINSTALL
#     First interactive run offers System-wide, Local, or Demo mode. The choice
#     is stored in ~/.config/SakuraSuit/sakura_netscope/install.conf (Demo is optional).
#     Local installs to ~/.local/bin/sakurasuit; System-wide installs to /usr/local/bin and
#     /usr/share/applications using sudo only for system files; Demo installs nothing.
#     A newer VERSION updates an existing installation atomically; older files do
#     not silently downgrade it. Settings shows version, install mode and removal help.
#     How to uninstall: sakura-netscope --uninstall or Settings > Uninstall.
#
#  DEPENDENCIES (classified in the first-run Requirements panel)
#     MUST       : bash >= 4 and at least one usable probe backend:
#                  working ping (ICMP), curl, wget, or dig / host / nslookup.
#     RECOMMENDED: curl (HTTPS + Speed Test), ping (ICMP), wget (HTTPS fallback),
#                  iproute2 (ip + ss), coreutils (timeout).
#     OPTIONAL   : ss (Traffic Watch connection inventory), getent / DNS utilities,
#                  Wi-Fi tools (iwgetid / iw / nmcli), pgrep / pkill.
#                  Missing optional tools only disable their feature.
#     Missing tools are also reported in the diagnostics screen (d / --diag).
#
#  FILES (all under $HOME)
#     ~/.local/bin/sakurasuit/sakura-netscope      local installed copy
#     /usr/local/bin/sakura-netscope                system-wide installed copy
#     ~/.local/share/applications/*.desktop        local menu entry
#     /usr/share/applications/sakura-netscope.desktop system-wide menu entry
#     ~/.config/SakuraSuit/sakura_netscope/settings.conf settings
#     ~/.config/SakuraSuit/sakura_netscope/providers.conf optional custom providers
#     ~/.config/SakuraSuit/sakura_netscope/speedtest.conf optional speed-test servers
#     ~/.config/SakuraSuit/sakura_netscope/speedtest-health.conf per-direction health + cooldown
#     ~/.config/SakuraSuit/sakura_netscope/speedtest-attempts.log bounded transfer diagnostics (mode 600)
# =============================================================================

if [ -z "${BASH_VERSION:-}" ] || [ "${BASH_VERSINFO[0]}" -lt 4 ]; then
    printf 'Sakura NetScope needs bash 4 or newer.\n' >&2
    exit 1
fi
set -u
shopt -s extglob

APP="sakura-netscope"
VERSION="2.0.0"
SELF="$(readlink -f -- "${BASH_SOURCE[0]}" 2>/dev/null || printf '%s' "${BASH_SOURCE[0]}")"
INSTALL_MODE="" # system | local | demo; stored in install.conf
APP_DIR="sakura_netscope"
INSTALL_DIR="$HOME/.local/bin/sakurasuit"
INSTALL_PATH="$INSTALL_DIR/$APP"
DESKTOP_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
DESKTOP_FILE="$DESKTOP_DIR/$APP.desktop"
SUIT_CONFIG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/SakuraSuit"
CONF_DIR="$SUIT_CONFIG_DIR/$APP_DIR"
LEGACY_CONF_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/$APP"
LEGACY_LOCAL_PATH="$HOME/.local/bin/$APP"
SETTINGS_FILE="$CONF_DIR/settings.conf"
INSTALL_CONF="$CONF_DIR/install.conf"
PROVIDERS_FILE="$CONF_DIR/providers.conf"
BACKUP_DIR="$HOME/Downloads"
ORIG_PATH="$PATH"

# ── Settings (defaults; override in settings.conf or via the settings screen) ─
INTERVAL=5            # seconds between probe cycles (counted from cycle end)
SETTINGS_MIGRATED=0
WINDOW=20             # rolling history length, in cycles
MIN_SAMPLES=1         # show a verdict from the first completed probe
PROBE_TIMEOUT=2       # seconds per single probe
DEGRADED_RTT=150      # ms; a reachable provider slower than this is DEGRADED
NETSCOPE_USE_PROXY=0  # 1 = route every NetScope internet test through PROXY_URL
SSH_KEY_BACKUP=0     # create separate GPG-encrypted backups of keys generated by NetScope
PROXY_URL="${NETSCOPE_PROXY:-}"
PROXY_HOST=""
PROXY_PORT=""
PROXY_TYPE="none"       # none | http | https | socks
PROXY_AUTHINFO=""       # kept only when migrating a legacy URL containing user-info
PROXY_ENV_OVERRIDE=0
[[ -n ${NETSCOPE_PROXY:-} ]] && PROXY_ENV_OVERRIDE=1
DNS_TEST_HOST="example.com"
UI_ASCII=-1           # -1 auto, 0 unicode, 1 ascii
CYCLE_MAX=18          # hard watchdog; allows the gentler worker pool to finish
MAX_PARALLEL_PROBES=12 # bounded workers; gentler network/CPU bursts on laptops
ENV_DEEP_INTERVAL=15   # refresh gateway/DNS/proxy reachability less often than link rates

# Independent scan switches. Disabled sections keep their last sample but issue no probes.
SCAN_GLOBAL_PROVIDERS=1
SCAN_GLOBAL_SITES=1
SCAN_INSIDE_PROVIDERS=1
SCAN_INSIDE_SITES=1
SCAN_GLOBAL_MIRRORS=1
SCAN_INSIDE_MIRRORS=1

# ── Default providers ────────────────────────────────────────────────────────
# Format:  Name|host|checks|note        checks = icmp,https,dns (comma list)
# Sections: [global] [global-sites] [inside] [inside-sites]
#           [mirrors-global] [mirrors-inside]   (Linux package mirrors, flatpak, snap)
# *-sites entries are drawn below a "SITES" separator line.
# Every list is ordered by importance (size of the company / how central it is).
# Operator, cloud, site and mirror hostnames are the services' own domains; their
# hosting is NOT verified from here. Edit providers.conf to use endpoints you
# have verified yourself.
read -r -d '' DEFAULT_PROVIDERS <<'EOF'
[global]
Google DNS|8.8.8.8|icmp,https|Google Public DNS
Cloudflare|1.1.1.1|icmp,https|Cloudflare resolver / backbone / CDN
AWS|aws.amazon.com|icmp,https|Amazon Web Services
Azure|azure.microsoft.com|icmp,https|Microsoft Azure
Akamai|www.akamai.com|icmp,https|Akamai CDN
NTT|ntt.com|icmp,https|NTT Global IP Network (tier-1)
Lumen/Level3|4.2.2.2|icmp,dns|Lumen / Level3 tier-1 resolver
Alibaba Cloud|www.alibabacloud.com|icmp,https|Alibaba Cloud (China / Asia)
Cogent|cogentco.com|icmp,https|Cogent tier-1 transit
DigitalOcean|www.digitalocean.com|icmp,https|DigitalOcean

[global-sites]
google.com|google.com|icmp,https|Google
youtube.com|youtube.com|icmp,https|YouTube
facebook.com|facebook.com|icmp,https|Facebook
instagram.com|instagram.com|icmp,https|Instagram
whatsapp.com|whatsapp.com|icmp,https|WhatsApp
x.com|x.com|icmp,https|X (Twitter)
wikipedia.org|www.wikipedia.org|icmp,https|Wikimedia
telegram.org|telegram.org|icmp,https|Telegram
github.com|github.com|icmp,https|GitHub
netflix.com|netflix.com|icmp,https|Netflix

[inside]
Hamrah Aval|mci.ir|icmp,https|MCI / Hamrah Aval operator website (hosting not verified)
Irancell|irancell.ir|icmp,https|Irancell operator website (hosting not verified)
Mokhaberat|tci.ir|icmp,https|TCI - Telecommunication Co. of Iran website (hosting not verified)
Shatel|shatel.ir|icmp,https|Shatel operator website (hosting not verified)
ArvanCloud|arvancloud.ir|icmp,https|ArvanCloud cloud / CDN (hosting not verified)
Asiatech|asiatech.ir|icmp,https|Asiatech operator website (hosting not verified)
Rightel|rightel.ir|icmp,https|Rightel operator website (hosting not verified)
ParsPack|parspack.com|icmp,https|ParsPack cloud hosting (hosting not verified)
IranServer|iranserver.com|icmp,https|IranServer hosting (hosting not verified)
Hamravesh|hamravesh.com|icmp,https|Hamravesh cloud platform (hosting not verified)

[inside-sites]
digikala.com|digikala.com|icmp,https|Digikala
aparat.com|aparat.com|icmp,https|Aparat
divar.ir|divar.ir|icmp,https|Divar
snapp.ir|snapp.ir|icmp,https|Snapp
rubika.ir|rubika.ir|icmp,https|Rubika messenger
eitaa.com|eitaa.com|icmp,https|Eitaa messenger
splus.ir|splus.ir|icmp,https|Soroush Plus messenger (domain from memory, verify)
bale.ai|bale.ai|icmp,https|Bale messenger
cafebazaar.ir|cafebazaar.ir|icmp,https|Cafe Bazaar
namava.ir|namava.ir|icmp,https|Namava

[mirrors-global]
Arch|geo.mirror.pkgbuild.com|https|Arch Linux package mirror endpoint
Debian|deb.debian.org|https|Debian package archive
Fedora|dl.fedoraproject.org|https|Fedora package repositories
Ubuntu|archive.ubuntu.com|https|Ubuntu package archive
Nix|cache.nixos.org|https|Nix binary cache
Flathub|dl.flathub.org|https|Flathub application repository

[mirrors-inside]
Isfahan U|repo.iut.ac.ir|https|Isfahan University of Technology; supports Arch, Debian, Ubuntu, Fedora and more
Shatel|mirror.shatel.ir|https|Iranian Ubuntu and Debian mirror
Mobinhost|mirror.mobinhost.com|https|Iranian multi-distro mirror (Arch, Manjaro, Debian, Ubuntu and Fedora)
IranServer|mirror.iranserver.com|https|Iranian Debian and Ubuntu mirrors
PardisCo|mirrors.pardisco.co|https|Iranian Linux and programming package mirrors
ITO|repo-portal.ito.gov.ir|https|Information Technology Organization repository portal
EOF

# ── Central theme palette / glyphs ────────────────────────────────────────────
USE_COLOR=1
ESC=$'\e'
THEME="violet-purple"             # NetScope's explicitly chosen app default
APPEARANCE="dark"                 # independent from THEME; saved separately
THEME_SLUGS=(hanakage joyful-sea emerald-green sunset-yellow clean-white aqualume violet-purple coffee-brown kohaku matcha-garden midnight-tide momiji-ember neon-shibuya wisteria-dream indigo-washi jade-dynasty frostbite cyberneon anta-baka soulless-moon calm-whisper retro-bit crystal-rose galactic-silence)
THEME_NAMES=("Hanakage" "Joyful Sea" "Emerald Green" "Sunset Yellow" "Clean White" "Aqualume" "Violet Purple" "Coffee Brown" "Kōhaku" "Matcha Garden" "Midnight Tide" "Momiji Ember" "Neon Shibuya" "Wisteria Dream" "Indigo Washi" "Jade Dynasty" "Frostbite" "Cyberneon" "Anta Baka" "Soulless Moon" "Calm Whisper" "Retro Bit" "Wedding Rose" "Galactic Silence")
# Eight roles: primary secondary label ok warn error muted trunk.
# Core themes use xterm-256 indexes; character themes use exact RGB hex entries.
THEME_CODES=(
    "218 211 117 114 222 203 245 137" # Hanakage
    "45 39 159 121 221 203 245 94"     # Joyful Sea
    "78 36 152 156 222 203 245 94"     # Emerald Green
    "221 208 223 114 209 203 245 130"  # Sunset Yellow
    "255 250 153 114 222 203 244 245"  # Clean White
    "123 75 195 121 229 210 109 67"   # Aqualume
    "141 135 183 114 222 203 245 96"   # Violet Purple
    "130 137 223 114 222 203 245 94"   # Coffee Brown
    "160 203 231 114 222 124 245 240"  # Kohaku
    "107 149 230 151 222 203 245 94"   # Matcha Garden
    "25 39 153 121 221 203 245 60"     # Midnight Tide
    "160 166 222 114 220 124 245 130"  # Momiji Ember
    "45 201 117 121 220 203 245 99"   # Neon Shibuya
    "183 141 189 151 222 203 245 97"  # Wisteria Dream
    "25 61 189 114 222 203 245 137"   # Indigo Washi
    "36 78 152 156 220 203 245 130"   # Jade Dynasty
    "117 153 195 159 229 203 245 109" # Frostbite
    "46 118 190 154 226 203 245 94"   # Cyberneon
    "#D52B35 #F07832 #FFD166 #87D787 #FFD166 #D52B35 #A69AA1 #2D2029" # Anta Baka
    "#607FC4 #A7C7ED #A7C7ED #87D787 #FFD787 #C74954 #6D7890 #242B3B" # Soulless Moon
    "#45BFC1 #3B78B5 #D8C66D #87D787 #D8C66D #FF5F5F #7C8796 #273A55" # Calm Whisper
    "#F34AA6 #27D9E8 #8C5BFA #87D787 #FFD166 #FF5F5F #8175B8 #252047" # Retro Bit
    "#7548A8 #558FBC #43469A #2F7D57 #9A7925 #B13B50 #777A86 #43469A" # Wedding Rose (legacy slug: crystal-rose)
    "#5999F4 #984B61 #9DBAFF #87D787 #FFD787 #FF5F5F #6554B5 #151A43" # Galactic Silence
)

theme_index() {
    local i
    for ((i=0; i<${#THEME_SLUGS[@]}; i++)); do
        [[ ${THEME_SLUGS[i]} == "$1" ]] && { printf '%d' "$i"; return 0; }
    done
    return 1
}
theme_name() { local i; i=$(theme_index "$1") || i=0; printf '%s' "${THEME_NAMES[i]}"; }
theme_step() {
    local delta=$1 i
    i=$(theme_index "$THEME") || i=0
    i=$(( (i + delta + ${#THEME_SLUGS[@]}) % ${#THEME_SLUGS[@]} ))
    THEME=${THEME_SLUGS[i]}
}
theme_shortcut() { # delta: -1 previous, +1 next; called by the central key reader
    theme_step "$1"
    init_colors
    FOREST_W=-1
    FOREST_CACHE_KEY=""
    FOREST_CACHE_DATA=()
    FOREST_CACHE_KEYS=()
    save_settings
    KEY=THEME_CHANGED
}

appearance_shortcut() { # Toggle Dark/Light globally from non-text-input screens.
    if [[ $APPEARANCE == light ]]; then APPEARANCE=dark; else APPEARANCE=light; fi
    init_colors || return 1
    FOREST_W=-1
    FOREST_CACHE_KEY=""
    FOREST_CACHE_DATA=()
    FOREST_CACHE_KEYS=()
    save_settings
    KEY=THEME_CHANGED
}

# Resolve either an xterm-256 index or #RRGGBB into decimal RGB channels.
theme_value_rgb() {
    local value=$1 idx ri gi bi v
    if [[ $value =~ ^#[[:xdigit:]]{6}$ ]]; then
        printf '%d %d %d' "$((16#${value:1:2}))" "$((16#${value:3:2}))" "$((16#${value:5:2}))"
        return 0
    fi
    [[ $value =~ ^[0-9]{1,3}$ ]] || return 1
    idx=$((10#$value))
    (( idx >= 0 && idx <= 255 )) || return 1
    if (( idx < 16 )); then
        case $idx in
            0)  v='0 0 0' ;; 1) v='128 0 0' ;; 2) v='0 128 0' ;; 3) v='128 128 0' ;;
            4)  v='0 0 128' ;; 5) v='128 0 128' ;; 6) v='0 128 128' ;; 7) v='192 192 192' ;;
            8)  v='128 128 128' ;; 9) v='255 0 0' ;; 10) v='0 255 0' ;; 11) v='255 255 0' ;;
            12) v='0 0 255' ;; 13) v='255 0 255' ;; 14) v='0 255 255' ;; 15) v='255 255 255' ;;
        esac
        printf '%s' "$v"; return 0
    elif (( idx >= 232 )); then
        v=$((8 + (idx - 232) * 10)); printf '%d %d %d' "$v" "$v" "$v"; return 0
    fi
    idx=$((idx - 16)); ri=$((idx / 36)); gi=$(((idx % 36) / 6)); bi=$((idx % 6))
    local -a cube=(0 95 135 175 215 255)
    printf '%d %d %d' "${cube[ri]}" "${cube[gi]}" "${cube[bi]}"
}

mix_surface_hex() { # neutral base 0..255, accent RGB, accent percentage
    local base=$1 pct=$2 r=$3 g=$4 b=$5
    printf '#%02X%02X%02X' \
        "$(((base * (100-pct) + r * pct + 50) / 100))" \
        "$(((base * (100-pct) + g * pct + 50) / 100))" \
        "$(((base * (100-pct) + b * pct + 50) / 100))"
}

mix_hex_pair() { # hex A, hex B, percentage of B
    local a=$1 b=$2 pct=$3 ar ag ab br bg bb
    read -r ar ag ab <<< "$(theme_value_rgb "$a")"
    read -r br bg bb <<< "$(theme_value_rgb "$b")"
    printf '#%02X%02X%02X' \
        "$(((ar*(100-pct)+br*pct+50)/100))" \
        "$(((ag*(100-pct)+bg*pct+50)/100))" \
        "$(((ab*(100-pct)+bb*pct+50)/100))"
}

set_theme_foreground() { # variable_name, xterm index or exact #RRGGBB
    local target=$1 value=$2 r g b
    if [[ $value =~ ^[0-9]{1,3}$ ]]; then
        (( 10#$value <= 255 )) || return 1
        printf -v "$target" '\e[38;5;%dm' "$((10#$value))"
    else
        read -r r g b <<< "$(theme_value_rgb "$value")" || return 1
        printf -v "$target" '\e[38;2;%d;%d;%dm' "$r" "$g" "$b"
    fi
}
set_theme_background() { # variable_name, exact #RRGGBB
    local target=$1 value=$2 r g b
    read -r r g b <<< "$(theme_value_rgb "$value")" || return 1
    printf -v "$target" '\e[48;2;%d;%d;%dm' "$r" "$g" "$b"
}

# Light surfaces are generated from the selected palette's two accent roles.
# Each foreground role is only darkened as far as needed to reach WCAG 4.5:1
# against the selected surface; hue and semantic role are preserved.
resolve_light_palette() { # eight xterm-index or hex role values -> adjusted hex roles
    local roles="$1" bg="$2" role rgb rr gg bb normalized=""
    # The contrast resolver operates on RGB hex, while most catalog entries
    # intentionally remain compact xterm-256 indexes. Normalize at this layer.
    for role in $roles; do
        read -r rr gg bb <<< "$(theme_value_rgb "$role")" || return 1
        printf -v rgb '#%02X%02X%02X' "$rr" "$gg" "$bb"
        normalized+="${normalized:+ }$rgb"
    done
    LIGHT_ROLE_HEX="$(awk -v roles="$normalized" -v bg="$bg" '
        function hx(c) { return index("0123456789abcdef", tolower(c))-1 }
        function dec(s,    a) { s=tolower(s); return hx(substr(s,1,1))*16+hx(substr(s,2,1)) }
        function lin(c) { c=c/255; return c<=0.04045 ? c/12.92 : ((c+0.055)/1.055)^2.4 }
        function lum(r,g,b) { return 0.2126*lin(r)+0.7152*lin(g)+0.0722*lin(b) }
        function channel(h) { return dec(substr(h,1,2)) }
        BEGIN {
            split(substr(bg,2), z, "")
            br=dec(substr(bg,2,2)); bgc=dec(substr(bg,4,2)); bb=dec(substr(bg,6,2))
            bl=lum(br,bgc,bb); split(roles,a,/ +/)
            for (i=1;i<=8;i++) {
                h=substr(a[i],2); r=dec(substr(h,1,2)); g=dec(substr(h,3,2)); b=dec(substr(h,5,2))
                factor=1
                while (factor>0.10) {
                    rr=int(r*factor+0.5); gg=int(g*factor+0.5); bb2=int(b*factor+0.5)
                    fl=lum(rr,gg,bb2); hi=(fl>bl?fl:bl); lo=(fl>bl?bl:fl)
                    if ((hi+0.05)/(lo+0.05)>=4.5) break
                    factor-=0.005
                }
                if (factor<=0.10) { rr=25; gg=28; bb2=34 }
                printf "%s#%02X%02X%02X", (i==1?"":" "),rr,gg,bb2
            }
            printf "\n"
        }
    ' 2>/dev/null)"
    [[ -n $LIGHT_ROLE_HEX ]]
}

init_colors() {
    local i p s l ok warn err mut trunk pr pg pb sr sg sb ar ag ab role_csv
    if (( ! USE_COLOR )); then
        PINK=''; ROSE=''; CYAN=''; GREEN=''; YELLOW=''; RED=''; GRAY=''; BROWN=''
        BOLD=''; DIM=''; RESET=''; REV=''
        BG_CANVAS=''; BG_ISLAND=''; BG_ELEVATED=''; BG_INPUT=''; BG_HOVER=''; BG_SELECTED=''
        TEXT_BASE=''; TEXT_DIM=''; return
    fi
    i=$(theme_index "$THEME") || { THEME=violet-purple; i=6; }
    read -r p s l ok warn err mut trunk <<< "${THEME_CODES[i]}"
    BG_CANVAS=''; BG_ISLAND=''; BG_ELEVATED=''; BG_INPUT=''; BG_HOVER=''; BG_SELECTED=''
    if [[ $APPEARANCE == light ]]; then
        read -r pr pg pb <<< "$(theme_value_rgb "$p")"
        read -r sr sg sb <<< "$(theme_value_rgb "$s")"
        ar=$(((pr*60+sr*40)/100)); ag=$(((pg*60+sg*40)/100)); ab=$(((pb*60+sb*40)/100))
        # Warm/cool off-white base tints are mixed with the palette's own hue.
        # Light mode uses one continuous app canvas: the terminal background
        # and Island bodies share the deeper palette-tinted surface.  Keeping
        # these equal also prevents apparent seams where a frame resets from
        # its body rendition back to the canvas rendition between rows.
        LIGHT_ISLAND_HEX="$(mix_surface_hex 243 10 "$ar" "$ag" "$ab")"
        LIGHT_CANVAS_HEX="$LIGHT_ISLAND_HEX"
        # Island title strips use the same continuous canvas surface in Light.
        # Keep BG_ELEVATED as a token, but resolve it to the canvas so no bright
        # rectangle appears behind the top edge/title of every Island.
        LIGHT_ELEVATED_HEX="$LIGHT_CANVAS_HEX"
        LIGHT_INPUT_HEX="$(mix_surface_hex 235 3 "$ar" "$ag" "$ab")"
        LIGHT_HOVER_HEX="$(mix_surface_hex 224 14 "$ar" "$ag" "$ab")"
        LIGHT_SELECTED_HEX="$(mix_surface_hex 210 20 "$ar" "$ag" "$ab")"
        role_csv="$(mix_hex_pair '#252932' "$(mix_surface_hex 0 100 "$ar" "$ag" "$ab")" 10)"
        TEXT_BASE="$role_csv"
        TEXT_DIM="$(mix_hex_pair '#3C424C' "$(mix_surface_hex 0 100 "$ar" "$ag" "$ab")" 12)"
        resolve_light_palette "$p $s $l $ok $warn $err $mut $trunk" "$LIGHT_SELECTED_HEX" || return 1
        read -r p s l ok warn err mut trunk <<< "$LIGHT_ROLE_HEX"
        set_theme_background BG_CANVAS "$LIGHT_CANVAS_HEX"
        set_theme_background BG_ISLAND "$LIGHT_ISLAND_HEX"
        set_theme_background BG_ELEVATED "$LIGHT_ELEVATED_HEX"
        set_theme_background BG_INPUT "$LIGHT_INPUT_HEX"
        set_theme_background BG_HOVER "$LIGHT_HOVER_HEX"
        set_theme_background BG_SELECTED "$LIGHT_SELECTED_HEX"
        local base_fg
        set_theme_foreground base_fg "$TEXT_BASE"
        RESET=$'\e[0m'"$base_fg$BG_CANVAS"
        REV=$'\e[0m'"$base_fg$BG_SELECTED"
        set_theme_foreground PINK "$p"; set_theme_foreground ROSE "$s"
        set_theme_foreground CYAN "$l"; set_theme_foreground GREEN "$ok"
        set_theme_foreground YELLOW "$warn"; set_theme_foreground RED "$err"
        set_theme_foreground GRAY "$mut"; set_theme_foreground BROWN "$trunk"
    else
        TEXT_BASE=''; TEXT_DIM=''
        RESET=$'\e[0m'; REV=$'\e[7m'
        set_theme_foreground PINK "$p"; set_theme_foreground ROSE "$s"
        set_theme_foreground CYAN "$l"; set_theme_foreground GREEN "$ok"
        set_theme_foreground YELLOW "$warn"; set_theme_foreground RED "$err"
        set_theme_foreground GRAY "$mut"; set_theme_foreground BROWN "$trunk"
    fi
    BOLD=$'\e[1m'; DIM=$'\e[2m'
}

detect_unicode() {
    local cm
    [[ ${TERM:-} == linux ]] && return 1
    cm="$(locale charmap 2>/dev/null || true)"
    cm="${cm^^}"
    [[ $cm == UTF-8 || $cm == UTF8 ]]
}

init_glyphs() {
    if (( UI_ASCII == -1 )); then
        if detect_unicode; then UI_ASCII=0; else UI_ASCII=1; fi
    fi
    if (( UI_ASCII )); then
        B_TL='+'; B_TR='+'; B_BL='+'; B_BR='+'; B_H='-'; B_V='|'; B_ML='+'; B_MR='+'
        BAR_FULL='#'; BAR_EMPTY='-'; G_OK='+'; G_BAD='x'; G_WARN='!'; G_UNK='?'; G_DOT='.'
        G_UP='^'; G_DN='v'; G_MARK='>'; G_BLOSSOM='*'; G_MARK2='>>'
    else
        B_TL='╭'; B_TR='╮'; B_BL='╰'; B_BR='╯'; B_H='─'; B_V='│'; B_ML='├'; B_MR='┤'
        BAR_FULL='━'; BAR_EMPTY='─'; G_OK='✓'; G_BAD='✗'; G_WARN='!'; G_UNK='?'; G_DOT='·'
        G_UP='▲'; G_DN='▼'; G_MARK='▶'; G_BLOSSOM='✿'; G_MARK2='▶▶'
    fi
}

# ── Small utilities ──────────────────────────────────────────────────────────
have() { command -v "$1" >/dev/null 2>&1; }

set_num() { # var value min max
    [[ $2 =~ ^[0-9]+$ ]] || return 1
    (( 10#$2 >= $3 && 10#$2 <= $4 )) || return 1
    printf -v "$1" '%d' "$((10#$2))"
}

trim() { local s=$1; s="${s#"${s%%[![:space:]]*}"}"; s="${s%"${s##*[![:space:]]}"}"; printf '%s' "$s"; }

# strip colour codes (result in STRIPPED). Literal replacements of the known
# codes are ~60x faster than the extglob pattern, which stays as a safety net.
strip_sgr() {
    local s=$1
    s=${s//"$PINK"/}; s=${s//"$ROSE"/}; s=${s//"$CYAN"/}; s=${s//"$GREEN"/}
    s=${s//"$YELLOW"/}; s=${s//"$RED"/}; s=${s//"$GRAY"/}; s=${s//"$BROWN"/}
    s=${s//"$BOLD"/}; s=${s//"$DIM"/}; s=${s//"$RESET"/}; s=${s//"$REV"/}
    [[ $s == *"$ESC"* ]] && s=${s//"$ESC"\[*([0-9;])m/}
    STRIPPED=$s
}

# visible length of a string containing colour codes (result in VL)
vlen() { strip_sgr "$1"; VL=${#STRIPPED}; }

# pad/truncate to a visible width (result in PADDED)
padr() {
    local s=$1 w=$2
    vlen "$s"
    if (( VL > w )); then
        strip_sgr "$s"
        s=${STRIPPED:0:w}
        VL=${#s}
    fi
    printf -v PADDED '%s%s%*s' "$s" "$RESET" $(( w - VL )) ''
}

hline() { printf -v HL '%*s' "$(( $1 < 0 ? 0 : $1 ))" ''; HL=${HL// /$B_H}; }

now_ms() {
    if [[ -n ${EPOCHREALTIME:-} ]]; then
        local s=${EPOCHREALTIME%[.,]*} f=${EPOCHREALTIME#*[.,]}
        NOW_MS=$(( 10#$s * 1000 + 10#${f:0:3} ))
    else
        NOW_MS=$(( $(date +%s) * 1000 ))
    fi
}

TIMEOUT_BIN=""
run_to() { local s=$1; shift; if [[ -n $TIMEOUT_BIN ]]; then "$TIMEOUT_BIN" "$s" "$@"; else "$@"; fi; }

# ── Tool detection ───────────────────────────────────────────────────────────
PING_BIN=""; CURL_BIN=""; WGET_BIN=""; IP_BIN=""; DNS_TOOL=""; SYS_DNS_TOOL=""
IW_BIN=""; IWGETID_BIN=""; NMCLI_BIN=""; PGREP_BIN=""; PKILL_BIN=""
SS_BIN=""
ICMP_OK=0; ICMP_NOTE=""

detect_tools() {
    TIMEOUT_BIN="$(command -v timeout 2>/dev/null || true)"
    PING_BIN="$(command -v ping 2>/dev/null || true)"
    CURL_BIN="$(command -v curl 2>/dev/null || true)"
    WGET_BIN="$(command -v wget 2>/dev/null || true)"
    IP_BIN="$(command -v ip 2>/dev/null || true)"
    IW_BIN="$(command -v iw 2>/dev/null || true)"
    IWGETID_BIN="$(command -v iwgetid 2>/dev/null || true)"
    NMCLI_BIN="$(command -v nmcli 2>/dev/null || true)"
    PGREP_BIN="$(command -v pgrep 2>/dev/null || true)"
    PKILL_BIN="$(command -v pkill 2>/dev/null || true)"
    SS_BIN="$(command -v ss 2>/dev/null || true)"
    DNS_TOOL=""
    local t
    for t in dig nslookup host; do
        if have "$t"; then DNS_TOOL="$t"; break; fi
    done
    SYS_DNS_TOOL=""
    for t in getent host nslookup dig; do
        if have "$t"; then SYS_DNS_TOOL="$t"; break; fi
    done
    ICMP_OK=0
    if [[ -z $PING_BIN ]]; then
        ICMP_NOTE="ping is not installed"
    elif LC_ALL=C run_to 3 "$PING_BIN" -c 1 -W 1 127.0.0.1 >/dev/null 2>&1; then
        ICMP_OK=1; ICMP_NOTE="ICMP usable"
    else
        ICMP_NOTE="ping exists but cannot send ICMP (no permission?) — HTTPS/DNS probes are used instead"
    fi
}

# Migrate the previous per-app config directory into SakuraSuit without overwriting
# any files that already exist in the new location.
migrate_legacy_config() {
    local f
    [[ -d $LEGACY_CONF_DIR ]] || return 0
    mkdir -p -- "$CONF_DIR" 2>/dev/null || return 0
    for f in settings.conf install.conf providers.conf speedtest.conf; do
        if [[ -f "$LEGACY_CONF_DIR/$f" && ! -e "$CONF_DIR/$f" ]]; then
            cp -p -- "$LEGACY_CONF_DIR/$f" "$CONF_DIR/$f" 2>/dev/null || true
        fi
    done
}

# ── Install mode ──────────────────────────────────────────────────────────────
load_install_mode() {
    local value=""
    if [[ -f $INSTALL_CONF ]]; then
        value="$(sed -n 's/^mode=//p' "$INSTALL_CONF" | head -n1)"
    fi
    case $value in system|local|demo) INSTALL_MODE=$value ;; *) INSTALL_MODE="" ;; esac
    # Upgrade path for copies installed by older NetScope versions.
    if [[ -z $INSTALL_MODE && ( -x "$LEGACY_LOCAL_PATH" || -x "$INSTALL_PATH" ) ]]; then INSTALL_MODE=local; fi
    return 0
}

save_install_mode() {
    local value=$1
    mkdir -p -- "$CONF_DIR" 2>/dev/null || return 1
    ( umask 077; printf '# Sakura NetScope installation mode\nmode=%s\n' "$value" > "$INSTALL_CONF" ) || return 1
    INSTALL_MODE=$value
    set_install_paths
}

set_install_paths() {
    case ${INSTALL_MODE:-local} in
        system)
            INSTALL_DIR=/usr/local/bin; INSTALL_PATH="$INSTALL_DIR/$APP"
            DESKTOP_DIR=/usr/share/applications; DESKTOP_FILE="$DESKTOP_DIR/$APP.desktop" ;;
        demo)
            INSTALL_DIR="$HOME/.local/bin/sakurasuit"; INSTALL_PATH="$INSTALL_DIR/$APP"
            DESKTOP_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/applications"; DESKTOP_FILE="$DESKTOP_DIR/$APP.desktop" ;;
        *)
            INSTALL_DIR="$HOME/.local/bin/sakurasuit"; INSTALL_PATH="$INSTALL_DIR/$APP"
            DESKTOP_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/applications"; DESKTOP_FILE="$DESKTOP_DIR/$APP.desktop" ;;
    esac
}

# ── Installer requirements ───────────────────────────────────────────────────
# One usable backend is enough for the monitor to start. Individual tools in
# the recommended/optional groups only unlock additional capabilities.
requirements_probe_ok() {
    (( ICMP_OK )) || [[ -n $CURL_BIN || -n $WGET_BIN || -n $DNS_TOOL ]]
}

requirement_item() { # label available detail -> REQ_LINE
    local label=$1 available=$2 detail=${3:-} icon tone
    if [[ $available == 1 ]]; then
        icon="${GREEN}${G_OK}${RESET}"; tone=$GREEN
    else
        icon="${RED}${G_BAD}${RESET}"; tone=$RED
    fi
    REQ_LINE="$icon ${tone}${label}${RESET}"
    [[ -n $detail ]] && REQ_LINE+=" ${GRAY}· ${detail}${RESET}"
}

append_requirements_box() {
    local rw i wifi_ok dns_ok proc_ok ping_note
    get_size
    rw=$(( COLS - 8 ))
    (( rw > 86 )) && rw=86
    (( rw < 42 )) && rw=$(( COLS - 4 ))
    (( rw < 32 )) && rw=32

    box_top "$rw" "Requirements" "$CYAN"; SCREEN+=("$BOX")

    box_mid "$rw" "MUST BE INSTALLED" "$CYAN"; SCREEN+=("$BOX")
    requirement_item "Bash >= 4" "$(( BASH_VERSINFO[0] >= 4 ))" "runtime"
    box_row "$rw" "$REQ_LINE" "$CYAN"; SCREEN+=("$BOX")
    if requirements_probe_ok; then i=1; else i=0; fi
    requirement_item "Probe backend" "$i" "any one: ping / curl / wget / DNS"
    box_row "$rw" "$REQ_LINE" "$CYAN"; SCREEN+=("$BOX")

    box_mid "$rw" "BETTER TO INSTALL" "$CYAN"; SCREEN+=("$BOX")
    requirement_item "curl" "$([[ -n $CURL_BIN ]] && echo 1 || echo 0)" "HTTPS probes + Speed Test"
    box_row "$rw" "$REQ_LINE" "$CYAN"; SCREEN+=("$BOX")
    ping_note="ICMP latency checks"
    [[ -n $PING_BIN && $ICMP_OK == 0 ]] && ping_note="installed; ICMP permission unavailable"
    requirement_item "ping" "$([[ -n $PING_BIN ]] && echo 1 || echo 0)" "$ping_note"
    box_row "$rw" "$REQ_LINE" "$CYAN"; SCREEN+=("$BOX")
    requirement_item "wget" "$([[ -n $WGET_BIN ]] && echo 1 || echo 0)" "HTTPS fallback"
    box_row "$rw" "$REQ_LINE" "$CYAN"; SCREEN+=("$BOX")
    requirement_item "ip" "$([[ -n $IP_BIN ]] && echo 1 || echo 0)" "iproute2 · route details"
    box_row "$rw" "$REQ_LINE" "$CYAN"; SCREEN+=("$BOX")
    requirement_item "timeout" "$([[ -n $TIMEOUT_BIN ]] && echo 1 || echo 0)" "coreutils · probe limits"
    box_row "$rw" "$REQ_LINE" "$CYAN"; SCREEN+=("$BOX")

    box_mid "$rw" "OPTIONAL" "$CYAN"; SCREEN+=("$BOX")
    dns_ok=0; [[ -n $SYS_DNS_TOOL ]] && dns_ok=1
    requirement_item "DNS lookup" "$dns_ok" "getent / dig / host / nslookup"
    box_row "$rw" "$REQ_LINE" "$CYAN"; SCREEN+=("$BOX")
    wifi_ok=0; [[ -n $IWGETID_BIN || -n $IW_BIN || -n $NMCLI_BIN ]] && wifi_ok=1
    requirement_item "Wi-Fi details" "$wifi_ok" "iwgetid / iw / nmcli"
    box_row "$rw" "$REQ_LINE" "$CYAN"; SCREEN+=("$BOX")
    requirement_item "Traffic Watch" "$([[ -n $SS_BIN ]] && echo 1 || echo 0)" "ss · live connection inventory"
    box_row "$rw" "$REQ_LINE" "$CYAN"; SCREEN+=("$BOX")
    requirement_item "OpenSSH client" "$(command -v ssh >/dev/null 2>&1 && echo 1 || echo 0)" "outgoing server connections"
    box_row "$rw" "$REQ_LINE" "$CYAN"; SCREEN+=("$BOX")
    requirement_item "OpenSSH server" "$(command -v sshd >/dev/null 2>&1 && echo 1 || echo 0)" "incoming remote access"
    box_row "$rw" "$REQ_LINE" "$CYAN"; SCREEN+=("$BOX")
    requirement_item "ssh-keygen" "$(command -v ssh-keygen >/dev/null 2>&1 && echo 1 || echo 0)" "create Ed25519 keys"
    box_row "$rw" "$REQ_LINE" "$CYAN"; SCREEN+=("$BOX")
    requirement_item "ssh-copy-id" "$(command -v ssh-copy-id >/dev/null 2>&1 && echo 1 || echo 0)" "install public keys on remote devices"
    box_row "$rw" "$REQ_LINE" "$CYAN"; SCREEN+=("$BOX")
    requirement_item "qrencode" "$(command -v qrencode >/dev/null 2>&1 && echo 1 || echo 0)" "optional SSH connection QR codes"
    box_row "$rw" "$REQ_LINE" "$CYAN"; SCREEN+=("$BOX")
    requirement_item "clipboard" "$(command -v wl-copy >/dev/null 2>&1 || command -v xclip >/dev/null 2>&1 || command -v xsel >/dev/null 2>&1)" "copy SSH commands and public keys"
    box_row "$rw" "$REQ_LINE" "$CYAN"; SCREEN+=("$BOX")
    # Keep both cleanup helpers visible, with independent install status.
    requirement_item "pgrep" "$([[ -n $PGREP_BIN ]] && echo 1 || echo 0)" "process detection"
    local pgrep_line=$REQ_LINE
    requirement_item "pkill" "$([[ -n $PKILL_BIN ]] && echo 1 || echo 0)" "cleanup"
    REQ_LINE="$pgrep_line   $REQ_LINE"
    box_row "$rw" "$REQ_LINE" "$CYAN"; SCREEN+=("$BOX")

    box_bottom "$rw" "" "$CYAN"; SCREEN+=("$BOX")
}

choose_install_mode() {
    local selected=2 redraw=1 remembered=1 choice_rc last_cols=-1 last_rows=-1
    local -a choices=("System-wide install" "Local install" "Demo mode")
    while true; do
        # Do not depend only on SIGWINCH: some terminals/multiplexers can delay
        # or drop it. Compare the actual dimensions on each installer-loop wake.
        get_size
        if (( COLS != last_cols || ROWS != last_rows )); then
            last_cols=$COLS; last_rows=$ROWS; redraw=1
        fi
        if (( RESIZED )); then RESIZED=0; redraw=1; fi
        if (( redraw )); then
            SCREEN=("${BOLD}${PINK}SAKURA NETSCOPE${RESET}" "Choose how Sakura NetScope should run on this computer.")
            append_requirements_box
            if requirements_probe_ok; then
                local i line
                for ((i=0; i<${#choices[@]}; i++)); do
                    if ((i==selected)); then line="${ROSE}${G_MARK}${RESET} ${BOLD}${choices[i]}${RESET}"; else line="  ${choices[i]}"; fi
                    SCREEN+=("$line")
                done
            else
                SCREEN+=("${RED}${G_BAD} Installation blocked: a required probe backend is missing.${RESET}")
                SCREEN+=("${GRAY}Install at least one of: working ping, curl, wget, dig, host or nslookup.${RESET}")
            fi
            draw_screen "First-run setup" "Up/Down select   Enter confirm   ,/. change theme   q quit"
            redraw=0
        fi
        if ! read_key 0.25; then
            # The next loop-top poll catches a resize even if SIGWINCH was not
            # delivered. A resize redraw must never need an arrow key.
            continue
        fi
        # A key and resize can arrive together. Preserve the key, but schedule
        # a resize redraw with the newly measured dimensions.
        get_size
        if (( RESIZED )); then RESIZED=0; redraw=1; fi
        if (( COLS != last_cols || ROWS != last_rows )); then
            last_cols=$COLS; last_rows=$ROWS; redraw=1
        fi
        case $KEY in
            THEME_CHANGED) redraw=1 ;;
            UP|k) if requirements_probe_ok; then (( selected>0 )) && selected=$((selected-1)); redraw=1; fi ;;
            DOWN|j) if requirements_probe_ok; then (( selected<2 )) && selected=$((selected+1)); redraw=1; fi ;;
            q|Q|ESC) tty_leave; return 2 ;;
            ENTER)
                requirements_probe_ok || return 1
                case $selected in 0) INSTALL_MODE=system ;; 1) INSTALL_MODE=local ;; 2) INSTALL_MODE=demo ;; esac
                tty_leave
                if [[ $INSTALL_MODE == demo ]]; then
                    ask_yes_no "Remember Demo mode for future launches?" n
                    remembered=0; [[ $REPLY == y ]] && remembered=1
                fi
                if (( remembered )); then save_install_mode "$INSTALL_MODE" || { printf 'Could not save installation mode in %s\n' "$INSTALL_CONF" >&2; return 1; }
                else rm -f -- "$INSTALL_CONF"; set_install_paths; fi
                return 0 ;;
        esac
    done
}

# Proxy editor helpers ---------------------------------------------------------
proxy_url_to_fields() { # legacy/env URL -> PROXY_TYPE / PROXY_HOST / PROXY_PORT
    local raw=${1:-} scheme=rest rest host port
    PROXY_HOST=""; PROXY_PORT=""; PROXY_TYPE="none"; PROXY_AUTHINFO=""
    [[ -n $raw ]] || { PROXY_URL=""; return 0; }
    if [[ $raw == *"://"* ]]; then
        scheme=${raw%%://*}; rest=${raw#*://}
    else
        scheme=http; rest=$raw
    fi
    rest=${rest%%/*}; rest=${rest%%\?*}; rest=${rest%%\#*}
    if [[ $rest == *@* ]]; then PROXY_AUTHINFO=${rest%@*}; rest=${rest##*@}; fi
    if [[ $rest == \[*\]:* ]]; then
        host=${rest%%]*}; host=${host#\[}; port=${rest##*:}
    elif [[ $rest == *:* ]]; then
        host=${rest%:*}; port=${rest##*:}
    else
        host=$rest; port=""
    fi
    case ${scheme,,} in
        http) PROXY_TYPE=http ;;
        https) PROXY_TYPE=https ;;
        socks|socks4|socks4a|socks5|socks5h) PROXY_TYPE=socks ;;
        *) PROXY_TYPE=none; PROXY_URL=""; return 1 ;;
    esac
    case $PROXY_TYPE in
        http)  [[ -n $port ]] || port=80 ;;
        https) [[ -n $port ]] || port=443 ;;
        socks) [[ -n $port ]] || port=1080 ;;
    esac
    PROXY_HOST=$host; PROXY_PORT=$port
    proxy_fields_to_url
}

proxy_fields_to_url() { # PROXY_TYPE / PROXY_HOST / PROXY_PORT -> PROXY_URL
    local host=$PROXY_HOST scheme=$PROXY_TYPE auth=""
    PROXY_URL=""
    case ${PROXY_TYPE,,} in
        none) return 0 ;;
        http|https|socks) ;;
        *) return 1 ;;
    esac
    [[ $host =~ ^[A-Za-z0-9._:-]+$ || $host =~ ^\[[A-Fa-f0-9:.]+\]$ ]] || return 1
    host=${host#[}; host=${host%]}
    [[ $PROXY_PORT =~ ^[0-9]+$ ]] || return 1
    (( 10#$PROXY_PORT >= 1 && 10#$PROXY_PORT <= 65535 )) || return 1
    [[ $host == *:* ]] && host="[$host]"
    [[ -n $PROXY_AUTHINFO ]] && auth="$PROXY_AUTHINFO@"
    [[ $scheme == socks ]] && scheme=socks5h
    PROXY_URL="$scheme://$auth$host:$PROXY_PORT"
}

# ── Configuration ────────────────────────────────────────────────────────────
load_settings() {
    local k v legacy_proxy_url="" proxy_fields_seen=0 speedtest_proxy_mode_seen=0 speedtest_policy_v2_seen=0 appearance_seen=0 legacy_rose_appearance=""
    if [[ -f $SETTINGS_FILE ]]; then
        while IFS='=' read -r k v || [[ -n $k ]]; do
            k="$(trim "${k%$'\r'}")"
            [[ -z $k || $k == \#* ]] && continue
            v="$(trim "${v%$'\r'}")"; v="${v#\"}"; v="${v%\"}"
            case $k in
                interval)
                    if [[ $v == 1 ]]; then INTERVAL=5; SETTINGS_MIGRATED=1; else set_num INTERVAL "$v" 2 60; fi ;;
                scan_global_providers) [[ $v == 0 || $v == 1 ]] && SCAN_GLOBAL_PROVIDERS=$v ;;
                scan_global_sites)     [[ $v == 0 || $v == 1 ]] && SCAN_GLOBAL_SITES=$v ;;
                scan_inside_providers) [[ $v == 0 || $v == 1 ]] && SCAN_INSIDE_PROVIDERS=$v ;;
                scan_inside_sites)     [[ $v == 0 || $v == 1 ]] && SCAN_INSIDE_SITES=$v ;;
                scan_global_mirrors)   [[ $v == 0 || $v == 1 ]] && SCAN_GLOBAL_MIRRORS=$v ;;
                scan_inside_mirrors)   [[ $v == 0 || $v == 1 ]] && SCAN_INSIDE_MIRRORS=$v ;;
                window)           set_num WINDOW "$v" 3 200 ;;
                min_samples)      set_num MIN_SAMPLES "$v" 1 1 ;;
                probe_timeout)    set_num PROBE_TIMEOUT "$v" 1 15 ;;
                degraded_rtt)     set_num DEGRADED_RTT "$v" 10 5000 ;;
                ip_refresh_interval) set_num IP_REFRESH_INTERVAL "$v" 10 600 ;;
                ip_family)
                    case ${v,,} in auto|ipv4|ipv6) IP_FAMILY_MODE=${v,,} ;; esac ;;
                global_via_proxy) [[ $v == 0 || $v == 1 ]] && NETSCOPE_USE_PROXY=$v && SETTINGS_MIGRATED=1 ;;
                netscope_use_proxy) [[ $v == 0 || $v == 1 ]] && NETSCOPE_USE_PROXY=$v ;;
                speedtest_proxy_mode)
                    case ${v,,} in
                        everything) SPEEDTEST_PROXY_MODE=everything; speedtest_proxy_mode_seen=1 ;;
                        failed|only_not_working) SPEEDTEST_PROXY_MODE=failed; speedtest_proxy_mode_seen=1 ;;
                        off) SPEEDTEST_PROXY_MODE=off; speedtest_proxy_mode_seen=1 ;;
                    esac ;;
                speedtest_proxy_policy_version) [[ $v == 2 ]] && speedtest_policy_v2_seen=1 ;;
                ssh_encrypted_key_backup) [[ $v == 0 || $v == 1 ]] && SSH_KEY_BACKUP=$v ;;
                proxy_host) PROXY_HOST=$v; proxy_fields_seen=1 ;;
                proxy_port) PROXY_PORT=$v; proxy_fields_seen=1 ;;
                proxy_type)
                    case ${v,,} in none|http|https|socks) PROXY_TYPE=${v,,}; proxy_fields_seen=1 ;; esac ;;
                proxy_authinfo) PROXY_AUTHINFO=$v ;;
                proxy_url) [[ -z ${NETSCOPE_PROXY:-} ]] && legacy_proxy_url=$v ;;
                ascii)            [[ $v == 0 || $v == 1 ]] && UI_ASCII=$v ;;
                theme)
                    case $v in
                        sakura) v=hanakage; SETTINGS_MIGRATED=1 ;;
                        aero-water) v=aqualume; SETTINGS_MIGRATED=1 ;;
                        red-white) v=kohaku; SETTINGS_MIGRATED=1 ;;
                        darkly-rose) v=crystal-rose; legacy_rose_appearance=dark; SETTINGS_MIGRATED=1 ;;
                        lightly-rose) v=crystal-rose; legacy_rose_appearance=light; SETTINGS_MIGRATED=1 ;;
                    esac
                    theme_index "$v" >/dev/null && THEME=$v ;;
                appearance)
                    case ${v,,} in dark|light) APPEARANCE=${v,,}; appearance_seen=1 ;; esac ;;
                dns_test_host)    [[ $v =~ ^[A-Za-z0-9][A-Za-z0-9.-]*$ ]] && DNS_TEST_HOST=$v ;;
            esac
        done < "$SETTINGS_FILE"
    fi
    if [[ -n $legacy_rose_appearance && $appearance_seen == 0 ]]; then APPEARANCE=$legacy_rose_appearance; fi
    [[ $APPEARANCE == light || $APPEARANCE == dark ]] || APPEARANCE=dark

    # Environment override > new split fields > legacy proxy_url.
    if [[ -n ${NETSCOPE_PROXY:-} ]]; then
        PROXY_ENV_OVERRIDE=1
        proxy_url_to_fields "$NETSCOPE_PROXY" || true
    elif (( proxy_fields_seen )); then
        PROXY_ENV_OVERRIDE=0
        proxy_fields_to_url || PROXY_URL=""
    elif [[ -n $legacy_proxy_url ]]; then
        PROXY_ENV_OVERRIDE=0
        proxy_url_to_fields "$legacy_proxy_url" || { PROXY_TYPE=none; PROXY_URL=""; }
        SETTINGS_MIGRATED=1
    else
        PROXY_ENV_OVERRIDE=0
        proxy_fields_to_url || PROXY_URL=""
    fi
    # v1.4.10 used ONLY NOT WORKING as the implicit default. Migrate that
    # legacy default to OFF once, while preserving explicit later choices.
    if (( ! speedtest_policy_v2_seen )); then
        if [[ $SPEEDTEST_PROXY_MODE == failed ]]; then SPEEDTEST_PROXY_MODE=off; fi
        (( speedtest_proxy_mode_seen )) || SPEEDTEST_PROXY_MODE=off
        SETTINGS_MIGRATED=1
    fi
    (( MIN_SAMPLES > WINDOW )) && MIN_SAMPLES=$WINDOW
    return 0
}

save_settings() {
    mkdir -p -- "$CONF_DIR" 2>/dev/null || return 1
    local tmp="$SETTINGS_FILE.tmp.$$"
    if ! (
        umask 077
        {
            printf '# Sakura NetScope settings\n'
            printf 'interval=%s\nwindow=%s\nmin_samples=%s\nprobe_timeout=%s\ndegraded_rtt=%s\n' \
                "$INTERVAL" "$WINDOW" "$MIN_SAMPLES" "$PROBE_TIMEOUT" "$DEGRADED_RTT"
            printf 'netscope_use_proxy=%s\nspeedtest_proxy_mode=%s\nspeedtest_proxy_policy_version=2\nip_refresh_interval=%s\nip_family=%s\nascii=%s\ntheme=%s\nappearance=%s\ndns_test_host=%s\nssh_encrypted_key_backup=%s\n' "$NETSCOPE_USE_PROXY" "$SPEEDTEST_PROXY_MODE" "$IP_REFRESH_INTERVAL" "$IP_FAMILY_MODE" "$UI_ASCII" "$THEME" "$APPEARANCE" "$DNS_TEST_HOST" "$SSH_KEY_BACKUP"
            if (( ! PROXY_ENV_OVERRIDE )); then
                printf 'proxy_host=%s\nproxy_port=%s\nproxy_type=%s\nproxy_authinfo=%s\n' "$PROXY_HOST" "$PROXY_PORT" "$PROXY_TYPE" "$PROXY_AUTHINFO"
            fi
            printf 'scan_global_providers=%s\nscan_global_sites=%s\nscan_inside_providers=%s\nscan_inside_sites=%s\nscan_global_mirrors=%s\nscan_inside_mirrors=%s\n' \
                "$SCAN_GLOBAL_PROVIDERS" "$SCAN_GLOBAL_SITES" "$SCAN_INSIDE_PROVIDERS" "$SCAN_INSIDE_SITES" "$SCAN_GLOBAL_MIRRORS" "$SCAN_INSIDE_MIRRORS"
        } > "$tmp"
    ); then
        rm -f -- "$tmp"
        return 1
    fi
    chmod 600 -- "$tmp" 2>/dev/null || { rm -f -- "$tmp"; return 1; }
    mv -f -- "$tmp" "$SETTINGS_FILE" || { rm -f -- "$tmp"; return 1; }
}

# Providers ------------------------------------------------------------------
NPROV=0
P_NAME=(); P_HOST=(); P_CHK=(); P_NOTE=(); P_CAT=(); P_GRP=()
P_HIST=(); P_IHIST=(); P_RTTS=(); P_LASTRTT=(); P_CURRTT=(); P_VIA=()
P_ICMP=(); P_HTTPS=(); P_HCODE=(); P_HMS=(); P_DNS=()
LIST0=""; LIST1=""; LIST2=""; LIST3=""
SITE_START=(-1 -1 -1 -1); LCNT=(0 0 0 0); NSEP=(0 0)
COL_G=(); COL_GS=(); COL_I=(); COL_IS=(); COL_GM=(); COL_IM=()

validate_provider() { # name host checks
    local name host chk t
    name="$(trim "$1")"; host="$(trim "$2")"; chk="${3//[[:space:]]/}"
    [[ -n $name && ${#name} -le 20 ]] || return 1
    [[ $host =~ ^([A-Za-z0-9][A-Za-z0-9._:-]*|https?://[A-Za-z0-9][A-Za-z0-9._:-]*(/[A-Za-z0-9._~:/?%+\$-]*)?)$ ]] || return 1
    [[ -n $chk ]] || chk="icmp,https"
    [[ $host == http://* || $host == https://* ]] && [[ ,$chk, != *,icmp,* ]] && return 1
    local -a toks
    IFS=',' read -ra toks <<< "$chk"
    for t in "${toks[@]}"; do
        case $t in icmp|https|dns) ;; *) return 1 ;; esac
    done
    return 0
}

collect_providers() { # text -> COL_* arrays (validated raw lines)
    COL_G=(); COL_GS=(); COL_I=(); COL_IS=(); COL_GM=(); COL_IM=()
    local sec="" line name host chk note
    while IFS= read -r line; do
        line="$(trim "${line%$'\r'}")"
        [[ -z $line || $line == \#* ]] && continue
        case "${line,,}" in
            "[global]")                             sec=g;  continue ;;
            "[global-sites]"|"[global_sites]")      sec=gs; continue ;;
            "[inside]")                             sec=i;  continue ;;
            "[inside-sites]"|"[inside_sites]")      sec=is; continue ;;
            "[mirrors-global]"|"[global-mirrors]")  sec=gm; continue ;;
            "[mirrors-inside]"|"[inside-mirrors]")  sec=im; continue ;;
        esac
        [[ -n $sec ]] || continue
        IFS='|' read -r name host chk note <<< "$line"
        validate_provider "$name" "${host:-}" "${chk:-}" || continue
        case $sec in
            g)  COL_G+=("$line") ;;
            gs) COL_GS+=("$line") ;;
            i)  COL_I+=("$line") ;;
            is) COL_IS+=("$line") ;;
            gm) COL_GM+=("$line") ;;
            im) COL_IM+=("$line") ;;
        esac
    done <<< "$1"
}

add_provider() { # cat(0 global,1 inside,2 global mirrors,3 inside mirrors) grp rawline
    local name host chk note
    IFS='|' read -r name host chk note <<< "$3"
    name="$(trim "$name")"; host="$(trim "$host")"; chk="${chk//[[:space:]]/}"
    [[ -n $chk ]] || chk="icmp,https"
    P_NAME[NPROV]=$name; P_HOST[NPROV]=$host; P_CHK[NPROV]=$chk; P_NOTE[NPROV]="$(trim "${note:-}")"
    P_CAT[NPROV]=$1; P_GRP[NPROV]=$2
    P_HIST[NPROV]=""; P_IHIST[NPROV]=""; P_RTTS[NPROV]=""; P_LASTRTT[NPROV]="-"; P_CURRTT[NPROV]="-"
    P_VIA[NPROV]="-"; P_ICMP[NPROV]=na; P_HTTPS[NPROV]=na; P_HCODE[NPROV]="-"; P_HMS[NPROV]="-"; P_DNS[NPROV]=na
    if [[ $2 == 1 && ${SITE_START[$1]} -lt 0 ]]; then SITE_START[$1]=${LCNT[$1]}; fi
    LCNT[$1]=$(( ${LCNT[$1]} + 1 ))
    case $1 in
        0) LIST0+="$NPROV " ;; 1) LIST1+="$NPROV " ;; 2) LIST2+="$NPROV " ;; *) LIST3+="$NPROV " ;;
    esac
    NPROV=$(( NPROV + 1 ))
}

load_providers() {
    local -a eg egs ei eis egm eim usergm userim legacygm legacyim legacyim_current
    local l item found local_match migrate_g=1 migrate_i=1
    collect_providers "$DEFAULT_PROVIDERS"
    eg=("${COL_G[@]}"); egs=("${COL_GS[@]}"); ei=("${COL_I[@]}"); eis=("${COL_IS[@]}")
    egm=("${COL_GM[@]}"); eim=("${COL_IM[@]}")
    # each section of providers.conf that has at least one valid entry replaces
    # the built-in list for that section only. Exact copies of v1.4's bundled
    # mirror defaults are migrated to the new six-entry lists; custom lists stay untouched.
    legacygm=(
        'Ubuntu archive|archive.ubuntu.com|icmp,https|apt: Ubuntu packages'
        'Debian|deb.debian.org|icmp,https|apt: Debian packages'
        'Fedora|dl.fedoraproject.org|icmp,https|dnf: Fedora packages'
        'Flathub|dl.flathub.org|icmp,https|Flatpak apps store'
        'Snap Store|api.snapcraft.io|icmp,https|Snap packages store'
    )
    legacyim=(
        'ArvanCloud mirror|mirror.arvancloud.ir|icmp,https|Iranian mirror (hosting not verified)'
        'Pardisco mirror|mirrors.pardisco.co|icmp,https|Iranian mirror (hosting not verified)'
        'IranServer mirror|mirror.iranserver.com|icmp,https|Iranian mirror (hosting not verified)'
        'AminIDC mirror|mirror.aminidc.com|icmp,https|Iranian mirror (hosting not verified)'
        'Mobinhost mirror|mirror.mobinhost.com|icmp,https|Iranian mirror (hosting not verified)'
    )
    # Pristine v1.9.3/v1.9.4 six-entry defaults: refresh them after the ArvanCloud mirror was replaced.
    legacyim_current=(
        'Isfahan U|repo.iut.ac.ir|https|Isfahan University of Technology; supports Arch, Debian, Ubuntu, Fedora and more'
        'Shatel|mirror.shatel.ir|https|Iranian Ubuntu and Debian mirror'
        'ArvanCloud|mirror.arvancloud.ir|https|Iranian Linux package mirrors'
        'IranServer|mirror.iranserver.com|https|Iranian Debian and Ubuntu mirrors'
        'PardisCo|mirrors.pardisco.co|https|Iranian Linux and programming package mirrors'
        'ITO|repo-portal.ito.gov.ir|https|Information Technology Organization repository portal'
    )
    if [[ -f $PROVIDERS_FILE ]]; then
        collect_providers "$(cat -- "$PROVIDERS_FILE" 2>/dev/null)"
        usergm=("${COL_GM[@]}"); userim=("${COL_IM[@]}")
        if (( ${#usergm[@]} != ${#legacygm[@]} )); then migrate_g=0; else
            for item in "${legacygm[@]}"; do found=0; for l in "${usergm[@]}"; do [[ $l == "$item" ]] && found=1; done; (( found )) || migrate_g=0; done
        fi
        migrate_i=0
        if (( ${#userim[@]} == ${#legacyim[@]} )); then
            found=1
            for item in "${legacyim[@]}"; do
                local_match=0
                for l in "${userim[@]}"; do [[ $l == "$item" ]] && local_match=1; done
                (( local_match )) || found=0
            done
            (( found )) && migrate_i=1
        fi
        if (( ! migrate_i && ${#userim[@]} == ${#legacyim_current[@]} )); then
            found=1
            for item in "${legacyim_current[@]}"; do
                local_match=0
                for l in "${userim[@]}"; do [[ $l == "$item" ]] && local_match=1; done
                (( local_match )) || found=0
            done
            (( found )) && migrate_i=1
        fi
        (( ${#COL_G[@]} ))  && eg=("${COL_G[@]}")
        (( ${#COL_GS[@]} )) && egs=("${COL_GS[@]}")
        (( ${#COL_I[@]} ))  && ei=("${COL_I[@]}")
        (( ${#COL_IS[@]} )) && eis=("${COL_IS[@]}")
        if (( ${#usergm[@]} )); then (( migrate_g )) || egm=("${usergm[@]}"); fi
        if (( ${#userim[@]} )); then (( migrate_i )) || eim=("${userim[@]}"); fi
    fi
    NPROV=0; LIST0=""; LIST1=""; LIST2=""; LIST3=""; SITE_START=(-1 -1 -1 -1); LCNT=(0 0 0 0)
    for l in "${eg[@]}";  do add_provider 0 0 "$l"; done
    for l in "${egs[@]}"; do add_provider 0 1 "$l"; done
    for l in "${ei[@]}";  do add_provider 1 0 "$l"; done
    for l in "${eis[@]}"; do add_provider 1 1 "$l"; done
    for l in "${egm[@]}"; do add_provider 2 0 "$l"; done
    for l in "${eim[@]}"; do add_provider 3 0 "$l"; done
    NSEP=(0 0)
    (( SITE_START[0] >= 0 )) && NSEP[0]=1
    (( SITE_START[1] >= 0 )) && NSEP[1]=1
    return 0
}

provider_scan_enabled() { # provider index -> success if this provider's section is active
    local i=$1 cat=${P_CAT[$1]} grp=${P_GRP[$1]}
    case "$cat:$grp" in
        0:0) (( SCAN_GLOBAL_PROVIDERS )) ;;
        0:1) (( SCAN_GLOBAL_SITES )) ;;
        1:0) (( SCAN_INSIDE_PROVIDERS )) ;;
        1:1) (( SCAN_INSIDE_SITES )) ;;
        2:*) (( SCAN_GLOBAL_MIRRORS )) ;;
        3:*) (( SCAN_INSIDE_MIRRORS )) ;;
        *) return 1 ;;
    esac
}

scan_section_label() { # panel category and group -> ACTIVE or INACTIVE
    case "$1:$2" in
        0:0) (( SCAN_GLOBAL_PROVIDERS )) && printf ACTIVE || printf INACTIVE ;;
        0:1) (( SCAN_GLOBAL_SITES )) && printf ACTIVE || printf INACTIVE ;;
        1:0) (( SCAN_INSIDE_PROVIDERS )) && printf ACTIVE || printf INACTIVE ;;
        1:1) (( SCAN_INSIDE_SITES )) && printf ACTIVE || printf INACTIVE ;;
        2:*) (( SCAN_GLOBAL_MIRRORS )) && printf ACTIVE || printf INACTIVE ;;
        3:*) (( SCAN_INSIDE_MIRRORS )) && printf ACTIVE || printf INACTIVE ;;
        *) printf INACTIVE ;;
    esac
}

write_config_template() {
    if [[ -f $PROVIDERS_FILE ]]; then
        printf 'Already exists: %s\n' "$PROVIDERS_FILE"
        return 0
    fi
    mkdir -p -- "$CONF_DIR" || return 1
    {
        printf '# Sakura NetScope providers\n'
        printf '# Format: Name|host|checks|note     checks: icmp,https,dns\n'
        printf '# Sections: [global] [global-sites] [inside] [inside-sites] [mirrors-global] [mirrors-inside]\n'
        printf '# (*-sites are drawn under a SITES line; mirrors fill the Linux Mirrors boxes)\n'
        printf '# A section that lists at least one valid entry replaces the built-in list of that section.\n'
        printf '# Only use endpoints whose owner and location you have verified.\n\n'
        printf '%s\n' "$DEFAULT_PROVIDERS"
    } > "$PROVIDERS_FILE"
    printf 'Wrote %s\n' "$PROVIDERS_FILE"
    write_speedtest_template
}

# ── Proxy resolution ─────────────────────────────────────────────────────────
EFF_PROXY=""; PROXY_EP=""; PROXY_H=""; PROXY_PORT=""
resolve_proxy() {
    EFF_PROXY=""; PROXY_EP=""; PROXY_H=""; PROXY_PORT_RESOLVED=""
    if (( PROXY_ENV_OVERRIDE )); then
        proxy_url_to_fields "$NETSCOPE_PROXY" || { PROXY_URL=""; return 1; }
    else
        proxy_fields_to_url || { PROXY_URL=""; return 1; }
    fi
    EFF_PROXY="$PROXY_URL"
    [[ -n $EFF_PROXY && $PROXY_TYPE != none ]] || return 0
    PROXY_H=$PROXY_HOST
    PROXY_PORT_RESOLVED=$PROXY_PORT
    if [[ $PROXY_H == *:* && $PROXY_H != \[*\] ]]; then PROXY_H="[$PROXY_H]"; fi
    if [[ $PROXY_PORT_RESOLVED =~ ^[0-9]+$ ]] && (( 10#$PROXY_PORT_RESOLVED >= 1 && 10#$PROXY_PORT_RESOLVED <= 65535 )); then
        PROXY_EP="$PROXY_H:$PROXY_PORT_RESOLVED"
    else
        PROXY_EP=invalid
    fi
}

normalize_curl_proxy() { # proxy URL -> CURL_PROXY_URL
    CURL_PROXY_URL=$1
    case ${CURL_PROXY_URL,,} in
        socks://*)   CURL_PROXY_URL="socks5h://${CURL_PROXY_URL#*://}" ;;
        socks5://*)  CURL_PROXY_URL="socks5h://${CURL_PROXY_URL#*://}" ;;
        socks4://*)  CURL_PROXY_URL="socks4a://${CURL_PROXY_URL#*://}" ;;
    esac
}

curl_route_args() { # NETSCOPE / DEFAULT -> CURL_ROUTE_ARGS; fail closed if NetScope proxy is requested but unset
    local route=${1:-default}
    CURL_ROUTE_ARGS=()
    if [[ $route == netscope ]]; then
        [[ -n $EFF_PROXY && $PROXY_EP != invalid ]] || return 1
        normalize_curl_proxy "$EFF_PROXY"
        CURL_ROUTE_ARGS=(--proxy "$CURL_PROXY_URL" --noproxy "")
        return 0
    fi
    # GNOME/KDE manual proxy settings are not exported to curl automatically.
    # Apply only explicit manual endpoints. PAC/WPAD remains the desktop's own concern.
    if [[ ${SYS_PROXY_STATE:-} == active && ${SYS_PROXY_SOURCE:-} == *manual* && ${SYS_PROXY_URL:-} == *://* ]]; then
        normalize_curl_proxy "$SYS_PROXY_URL"
        CURL_ROUTE_ARGS=(--proxy "$CURL_PROXY_URL" --noproxy "")
    fi
    # Otherwise curl inherits HTTP(S)_PROXY / ALL_PROXY and follows the system route (including TUN/VPN).
    return 0
}

# ── Probes (run inside background subshells) ─────────────────────────────────
probe_icmp() { # host -> prints rtt in ms
    local out i f re='time[=<]([0-9]+)(\.([0-9]+))?'
    out="$(LC_ALL=C run_to $((PROBE_TIMEOUT + 1)) "$PING_BIN" -c 1 -W "$PROBE_TIMEOUT" "$1" 2>/dev/null)" || return 1
    [[ $out =~ $re ]] || return 1
    i=${BASH_REMATCH[1]}; f=${BASH_REMATCH[3]:-0}
    i=$((10#$i))
    (( 10#${f:0:1} >= 5 )) && i=$((i + 1))
    (( i < 1 )) && i=1
    printf '%d' "$i"
}

probe_mirror_https() { # mirror host/URL [proxy] -> prints "code ms" for healthy 2xx/3xx
    local host=$1 via=${2:-} out code ms url int frac crc
    # HEAD is efficient and gives the exact request time on most mirrors.
    if out="$(probe_https "$host" "$via")"; then
        code=${out%% *}; ms=${out#* }
        if [[ $code =~ ^[23][0-9][0-9]$ && $ms =~ ^[0-9]+$ ]]; then
            printf '%s %s' "$code" "$ms"
            return 0
        fi
    fi
    # Some mirrors/CDNs reject HEAD. Ask for one byte only, with hard limits.
    [[ -n $CURL_BIN ]] || return 1
    if [[ $host == http://* || $host == https://* ]]; then url=$host; else url="https://$host/"; fi
    local -a route_args=()
    if [[ $via == proxy ]]; then curl_route_args netscope || return 1
    else curl_route_args default || return 1; fi
    route_args=("${CURL_ROUTE_ARGS[@]}")
    out="$(LC_ALL=C "$CURL_BIN" -q -sS -o /dev/null -L --range 0-0 --max-filesize 65536 \
        -w '%{http_code} %{time_total}' --connect-timeout "$PROBE_TIMEOUT" \
        --max-time "$((PROBE_TIMEOUT + 2))" "${route_args[@]}" "$url" 2>/dev/null)"
    crc=$?
    # curl exit 63 means the server ignored Range and the 64 KiB safety cap
    # stopped the body. The HTTP status is still a valid reachability result.
    (( crc == 0 || crc == 63 )) || return 1
    code=${out%% *}; out=${out#* }
    [[ $code =~ ^[23][0-9][0-9]$ ]] || return 1
    if [[ $out =~ ^([0-9]+)\.([0-9]+)$ ]]; then
        ms=$(( 10#${BASH_REMATCH[1]} * 1000 + 10#${BASH_REMATCH[2]:0:3} ))
    elif [[ $out =~ ^[0-9]+$ ]]; then ms=$(( 10#$out * 1000 ))
    else return 1; fi
    (( ms < 1 )) && ms=1
    printf '%s %s' "$code" "$ms"
}

probe_https() { # hostname or URL [proxy] -> prints "code ms"
    local host=$1 via=${2:-} out code t ms int dec url
    local -a route_args=()
    if [[ $host == http://* || $host == https://* ]]; then url=$host; else url="https://$host/"; fi
    if [[ $via == proxy ]]; then
        curl_route_args netscope || return 1
    else
        curl_route_args default || return 1
    fi
    route_args=("${CURL_ROUTE_ARGS[@]}")
    if [[ -n $CURL_BIN ]]; then
        out="$(LC_ALL=C "$CURL_BIN" -q -sS -o /dev/null -I -L -w '%{http_code} %{time_total}' \
            --connect-timeout "$PROBE_TIMEOUT" --max-time "$((PROBE_TIMEOUT + 2))" \
            "${route_args[@]}" "$url" 2>/dev/null)" || return 1
        code=${out%% *}
        [[ $code =~ ^[1-9][0-9][0-9]$ ]] || return 1
        t=${out#* }; int=${t%.*}; dec="${t#*.}000"
        [[ $int =~ ^[0-9]+$ && ${dec:0:3} =~ ^[0-9]+$ ]] || { printf '%s -' "$code"; return 0; }
        ms=$(( 10#$int * 1000 + 10#${dec:0:3} ))
        printf '%s %s' "$code" "$ms"
        return 0
    fi
    # wget cannot safely support every SOCKS proxy mode. Never silently bypass
    # an explicitly selected NetScope proxy when curl is unavailable.
    (( NETSCOPE_USE_PROXY )) && return 1
    now_ms; local t0=$NOW_MS
    local proxy_env=()
    if [[ ${SYS_PROXY_STATE:-} == active && ${SYS_PROXY_SOURCE:-} == *manual* && ${SYS_PROXY_URL:-} == *://* ]]; then
        proxy_env=("https_proxy=$SYS_PROXY_URL" "http_proxy=$SYS_PROXY_URL")
    fi
    env "${proxy_env[@]}" LC_ALL=C run_to $((PROBE_TIMEOUT + 2)) "$WGET_BIN" -q --spider -T "$PROBE_TIMEOUT" -t 1 "$url" >/dev/null 2>&1 || return 1
    now_ms; local t1=$NOW_MS
    printf '200 %s' $(( t1 - t0 ))
}

probe_route_latency() { # host route(default|netscope) -> HTTP round trip in ms (not ICMP)
    local host=$1 route=$2 url out code t int frac ms
    [[ -n $CURL_BIN ]] || return 1
    [[ $host == http://* || $host == https://* ]] && url=$host || url="https://$host/"
    curl_route_args "$route" || return 1
    out="$(LC_ALL=C "$CURL_BIN" -q -k -sS -o /dev/null -I -L -w '%{http_code} %{time_total}' \
        --connect-timeout "$PROBE_TIMEOUT" --max-time "$((PROBE_TIMEOUT + 2))" \
        "${CURL_ROUTE_ARGS[@]}" "$url" 2>/dev/null)" || return 1
    code=${out%% *}; t=${out#* }
    [[ $code =~ ^[1-9][0-9][0-9]$ ]] || return 1
    int=${t%.*}; frac="${t#*.}000"
    [[ $int =~ ^[0-9]+$ && ${frac:0:3} =~ ^[0-9]+$ ]] || return 1
    ms=$(( 10#$int * 1000 + 10#${frac:0:3} )); (( ms < 1 )) && ms=1
    printf '%s' "$ms"
}

probe_proxy_latency() { probe_route_latency "$1" netscope; }

probe_dns_via_proxy() { # known resolver address -> DoH check through NetScope proxy; rc=2 means unsupported resolver mapping
    local server=${1,,} url out
    [[ -n $CURL_BIN ]] || return 1
    case $server in
        8.8.8.8|dns.google)
            url="https://dns.google/resolve?name=${DNS_TEST_HOST}&type=A"
            ;;
        1.1.1.1|cloudflare-dns.com)
            url="https://cloudflare-dns.com/dns-query?name=${DNS_TEST_HOST}&type=A"
            ;;
        *) return 2 ;;
    esac
    curl_route_args netscope || return 1
    out="$(LC_ALL=C "$CURL_BIN" -q -fsS --connect-timeout "$PROBE_TIMEOUT" --max-time "$((PROBE_TIMEOUT + 2))" \
        -H 'Accept: application/dns-json' "${CURL_ROUTE_ARGS[@]}" "$url" 2>/dev/null)" || return 1
    [[ $out == *'"Status":0'* || $out == *'"Answer"'* ]]
}

probe_dns() { # server -> 0 if it answers an A query
    local server=$1 out q=$DNS_TEST_HOST re=$'(^|\n)[0-9]+\\.[0-9]+\\.[0-9]+\\.[0-9]+'
    case $DNS_TOOL in
        dig)
            out="$(LC_ALL=C run_to $((PROBE_TIMEOUT + 2)) dig +time="$PROBE_TIMEOUT" +tries=1 +short "@$server" "$q" A 2>/dev/null)" || true
            [[ $out =~ $re ]] ;;
        nslookup)
            out="$(LC_ALL=C run_to $((PROBE_TIMEOUT + 2)) nslookup -timeout="$PROBE_TIMEOUT" -retry=1 "$q" "$server" 2>/dev/null)" || true
            [[ $out == *Name:* ]] ;;
        host)
            out="$(LC_ALL=C run_to $((PROBE_TIMEOUT + 2)) host -W "$PROBE_TIMEOUT" -t A "$q" "$server" 2>/dev/null)" || true
            [[ $out == *"has address"* ]] ;;
        *) return 1 ;;
    esac
}

probe_provider() { # index -> $CDIR/p<i>
    local i=$1 host t out via="" drc
    local icmp=na rtt=- https=na hcode=- hms=- dns=na
    local -a toks
    host=${P_HOST[$i]}
    (( NETSCOPE_USE_PROXY )) && via=proxy
    IFS=',' read -ra toks <<< "${P_CHK[$i]}"
    for t in "${toks[@]}"; do
        case $t in
            icmp)
                if (( NETSCOPE_USE_PROXY )); then
                    # HTTP/SOCKS proxies cannot carry ICMP. Use an HTTP round-trip
                    # through the selected proxy and label it as proxy latency.
                    if rtt="$(probe_proxy_latency "$host")"; then icmp=ok; else icmp=fail; rtt=-; fi
                elif (( ICMP_OK )); then
                    if rtt="$(probe_icmp "$host")"; then icmp=ok; else icmp=fail; rtt=-; fi
                fi ;;
            https)
                if [[ -n $CURL_BIN || ( -n $WGET_BIN && $NETSCOPE_USE_PROXY == 0 ) ]]; then
                    if [[ ${P_CAT[$i]} == 2 || ${P_CAT[$i]} == 3 ]]; then
                        if out="$(probe_mirror_https "$host" "$via")"; then
                            https=ok; hcode=${out% *}; hms=${out#* }
                        elif [[ $host != http://* && $host != https://* ]] && out="$(probe_mirror_https "http://$host/" "$via")"; then
                            https=ok; hcode=${out% *}; hms=${out#* }
                        else https=fail; fi
                    elif out="$(probe_https "$host" "$via")"; then
                        https=ok; hcode=${out% *}; hms=${out#* }
                    else https=fail; fi
                fi ;;
            dns)
                if (( NETSCOPE_USE_PROXY )); then
                    probe_dns_via_proxy "$host"; drc=$?
                    case $drc in 0) dns=ok ;; 2) dns=na ;; *) dns=fail ;; esac
                elif [[ -n $DNS_TOOL ]]; then
                    if probe_dns "$host"; then dns=ok; else dns=fail; fi
                fi ;;
        esac
    done
    [[ ${SHUTTING_DOWN:-0} == 0 && -d $CDIR && ! -e $TMPD/.shutdown ]] || return 0
    local result_tmp="$CDIR/p$i.tmp.$BASHPID"
    printf 'icmp=%s rtt=%s https=%s hcode=%s hms=%s dns=%s\n' "$icmp" "$rtt" "$https" "$hcode" "$hms" "$dns" \
        > "$result_tmp" 2>/dev/null || return 0
    if [[ ${SHUTTING_DOWN:-0} == 0 && -d $CDIR && ! -e $TMPD/.shutdown ]]; then
        mv -f -- "$result_tmp" "$CDIR/p$i" 2>/dev/null || :
    else
        rm -f -- "$result_tmp"
    fi
}

# ── System inspection (runs in a background subshell each cycle) ─────────────
hex2ip() { local h=$1; printf '%d.%d.%d.%d' $((16#${h:6:2})) $((16#${h:4:2})) $((16#${h:2:2})) $((16#${h:0:2})); }

is_tunnel_if() {
    local n=$1
    [[ -e /sys/class/net/$n/tun_flags ]] && return 0
    case $n in
        tun*|tap*|wg*|tailscale*|ppp*|nordlynx|proton*|ipsec*|zt*|vti*|mullvad*|warp*|CloudflareWARP|sing*|Meta|mihomo*|xray*|utun*) return 0 ;;
    esac
    return 1
}

if_is_up() {
    local fl
    read -r fl < "/sys/class/net/$1/flags" 2>/dev/null || return 1
    [[ $fl =~ ^0x[0-9a-fA-F]+$ ]] || return 1
    (( fl & 1 ))
}

gather_env() {
    local deep=${1:-1}
    local egress="" gw="" src="" route=no phys="" type="UNKNOWN" ssid="N/A" ip4=""
    local tun="" tunstate="none" vpnname="" line k i d physgw="" dv vv
    local gwstate="${E_GWSTATE:-na}" gwrtt="${E_GWRTT:--}"
    local dnsstate="${E_DNS:-na}" dnsms="${E_DNSMS:--}" pstate="${E_PROXY:-none}"
    local rx_bytes=-1 tx_bytes=-1 sample_ms
    local -a toks defdevs=()

    if [[ -n $IP_BIN ]]; then
        line="$(LC_ALL=C "$IP_BIN" -4 route get 1.1.1.1 2>/dev/null | head -n1)"
        if [[ -n $line ]]; then
            route=yes
            read -ra toks <<< "$line"
            for (( i = 0; i < ${#toks[@]}; i++ )); do
                case ${toks[i]} in
                    via) gw=${toks[i+1]:-} ;;
                    dev) egress=${toks[i+1]:-} ;;
                    src) src=${toks[i+1]:-} ;;
                esac
            done
        fi
        while read -r line; do
            read -ra toks <<< "$line"
            dv=""; vv=""
            for (( i = 0; i < ${#toks[@]}; i++ )); do
                [[ ${toks[i]} == dev ]] && dv=${toks[i+1]:-}
                [[ ${toks[i]} == via ]] && vv=${toks[i+1]:-}
            done
            [[ -n $dv ]] && defdevs+=("$dv")
            if [[ -n $dv && -z $physgw && -n $vv ]] && ! is_tunnel_if "$dv"; then physgw=$vv; fi
        done < <(LC_ALL=C "$IP_BIN" -4 route show default 2>/dev/null)
    elif [[ -r /proc/net/route ]]; then
        local ifn dest gwhex rest
        while read -r ifn dest gwhex rest; do
            [[ $dest == 00000000 ]] || continue
            defdevs+=("$ifn")
            if [[ $route == no ]]; then
                route=yes; egress=$ifn
                [[ $gwhex != 00000000 ]] && gw="$(hex2ip "$gwhex")"
            fi
        done < <(tail -n +2 /proc/net/route)
    fi

    # physical interface = first default-route device that is not a tunnel.
    for d in ${defdevs[@]+"${defdevs[@]}"}; do
        if ! is_tunnel_if "$d"; then phys=$d; break; fi
    done
    # A full-tunnel VPN may leave only the virtual interface in the default-route
    # list. Find an UP, non-tunnel device with a global address for direct-IP checks.
    if [[ -z $phys && -n $IP_BIN ]]; then
        local nd nstate naddr
        for nd in /sys/class/net/*; do
            d=${nd##*/}
            [[ $d == lo || $d == '*' ]] && continue
            is_tunnel_if "$d" && continue
            [[ -e $nd/device ]] || continue
            nstate="$(cat "$nd/operstate" 2>/dev/null || true)"
            [[ $nstate == up || $nstate == unknown ]] || continue
            naddr="$(LC_ALL=C "$IP_BIN" -4 -o addr show dev "$d" scope global 2>/dev/null | head -n1)"
            if [[ -z $naddr ]]; then
                naddr="$(LC_ALL=C "$IP_BIN" -6 -o addr show dev "$d" scope global 2>/dev/null | awk '$4 !~ /^fe80:/ {print; exit}')"
            fi
            if [[ -n $naddr ]]; then phys=$d; break; fi
        done
    fi
    [[ -z $phys && -n $egress ]] && ! is_tunnel_if "$egress" && phys=$egress
    # when a tunnel carries the default route, show the physical gateway instead
    if [[ -n $egress ]] && is_tunnel_if "$egress" && [[ -n $physgw ]]; then gw=$physgw; fi

    if [[ -n $phys ]]; then
        if [[ -d /sys/class/net/$phys/wireless || -d /sys/class/net/$phys/phy80211 ]]; then type="Wi-Fi"
        elif is_tunnel_if "$phys"; then type="Tunnel"
        elif [[ -d /sys/class/net/$phys/bridge ]]; then type="Bridge"
        else
            case $phys in
                ww*|rmnet*|usb*) type="Mobile" ;;
                en*|eth*|em*) type="Ethernet" ;;
                wl*) type="Wi-Fi" ;;
                *) type="Other" ;;
            esac
        fi
        if [[ $type == Wi-Fi ]]; then
            if [[ -n $IWGETID_BIN ]]; then ssid="$(run_to 2 "$IWGETID_BIN" -r "$phys" 2>/dev/null)"
            elif [[ -n $IW_BIN ]]; then
                ssid="$(run_to 2 "$IW_BIN" dev "$phys" link 2>/dev/null | sed -n 's/^[[:space:]]*SSID: //p' | head -n1)"
            elif [[ -n $NMCLI_BIN ]]; then
                ssid="$(run_to 3 "$NMCLI_BIN" -t -f active,ssid dev wifi list --rescan no ifname "$phys" 2>/dev/null | sed -n 's/^yes://p' | head -n1)"
            fi
            [[ -n $ssid ]] || ssid="N/A"
        fi
        if [[ -n $IP_BIN ]]; then
            line="$(LC_ALL=C "$IP_BIN" -4 -o addr show dev "$phys" scope global 2>/dev/null | head -n1)"
            [[ $line =~ inet\ ([0-9.]+) ]] && ip4=${BASH_REMATCH[1]}
        fi
        [[ -z $ip4 && $phys == "$egress" ]] && ip4=$src
        if [[ -z $ip4 ]] && have hostname; then ip4="$(hostname -I 2>/dev/null | awk '{print $1}')"; fi
    fi

    # tunnels: prefer the one carrying the default route
    if [[ -n $egress ]] && is_tunnel_if "$egress"; then
        tun=$egress; tunstate=routing
    else
        for d in /sys/class/net/*; do
            k=${d##*/}
            [[ $k == lo || $k == '*' ]] && continue
            if is_tunnel_if "$k" && if_is_up "$k"; then tun=$k; tunstate=idle; break; fi
        done
    fi

    # Gateway, DNS and proxy checks are slower; refresh them on a slower cadence.
    if (( deep )); then
        if [[ -z $gw ]]; then
            [[ $route == yes ]] && gwstate="onlink" || gwstate="na"
            gwrtt="-"
        elif (( ICMP_OK && ! NETSCOPE_USE_PROXY )) && [[ $gw =~ ^[0-9.]+$ ]]; then
            if gwrtt="$(probe_icmp "$gw")"; then gwstate="reply"; else gwstate="noreply"; gwrtt="-"; fi
        else gwstate="na"; gwrtt="-"; fi

        # DNS follows the selected test route. DNS-over-HTTPS is used when the
        # NetScope proxy is selected; raw DNS packets must never bypass it.
        dnsstate=na; dnsms=-
        local t0 t1 out
        if (( NETSCOPE_USE_PROXY )); then
            now_ms; t0=$NOW_MS
            if probe_dns_via_proxy 8.8.8.8; then dnsstate=ok; else dnsstate=fail; fi
            now_ms; t1=$NOW_MS; dnsms=$(( t1 - t0 ))
        elif [[ -n $SYS_DNS_TOOL ]]; then
            now_ms; t0=$NOW_MS
            case $SYS_DNS_TOOL in
                getent)   out="$(run_to 5 getent ahostsv4 "$DNS_TEST_HOST" 2>/dev/null)"; [[ -n $out ]] && dnsstate=ok || dnsstate=fail ;;
                host)     out="$(run_to 5 host -W 3 "$DNS_TEST_HOST" 2>/dev/null)"; [[ $out == *"has address"* ]] && dnsstate=ok || dnsstate=fail ;;
                nslookup) out="$(run_to 5 nslookup "$DNS_TEST_HOST" 2>/dev/null)"; [[ $out == *Name:* ]] && dnsstate=ok || dnsstate=fail ;;
                dig)      out="$(run_to 5 dig +time=3 +tries=1 +short "$DNS_TEST_HOST" A 2>/dev/null)"; [[ -n $out && $out != *";;"* ]] && dnsstate=ok || dnsstate=fail ;;
            esac
            now_ms; t1=$NOW_MS; dnsms=$(( t1 - t0 ))
        fi

        # proxy reachability (TCP connect only)
        pstate=none
        if [[ -n $PROXY_EP ]]; then
            if [[ -n $PROXY_H ]] && run_to 3 bash -c 'exec 3<>"/dev/tcp/$1/$2"' _ "$PROXY_H" "$PROXY_PORT" 2>/dev/null; then pstate=ok
            else pstate=fail; fi
        fi
    elif [[ $gw != ${E_GW:-} ]]; then
        gwstate=na; gwrtt="-"
    fi

    if [[ -n $tun && -n $NMCLI_BIN && $deep == 1 ]]; then
        vpnname="$(LC_ALL=C run_to 3 "$NMCLI_BIN" -t -f NAME,TYPE,DEVICE connection show --active 2>/dev/null | awk -F: -v dev="$tun" '$3==dev {print $1; exit}')"
    fi
    [[ -n $vpnname ]] || vpnname="$tun"

    # Lightweight live throughput sampling from the routed interface counters.
    if [[ -n $egress && -r /sys/class/net/$egress/statistics/rx_bytes && -r /sys/class/net/$egress/statistics/tx_bytes ]]; then
        read -r rx_bytes < "/sys/class/net/$egress/statistics/rx_bytes" 2>/dev/null || rx_bytes=-1
        read -r tx_bytes < "/sys/class/net/$egress/statistics/tx_bytes" 2>/dev/null || tx_bytes=-1
    fi
    now_ms; sample_ms=$NOW_MS

    printf 'route=%s\negress=%s\nphys=%s\ntype=%s\nssid=%s\nip=%s\ngw=%s\ngwstate=%s\ngwrtt=%s\n' \
        "$route" "$egress" "$phys" "$type" "${ssid//[[:cntrl:]]/}" "$ip4" "$gw" "$gwstate" "$gwrtt"
    printf 'tun=%s\ntunstate=%s\nvpnname=%s\ndns=%s\ndnsms=%s\nproxy=%s\n' "$tun" "$tunstate" "$vpnname" "$dnsstate" "$dnsms" "$pstate"
    printf 'rx_bytes=%s\ntx_bytes=%s\nsample_ms=%s\n' "$rx_bytes" "$tx_bytes" "$sample_ms"
}

E_ROUTE=""; E_EGRESS=""; E_PHYS=""; E_TYPE=""; E_SSID=""; E_IP=""; E_GW=""; E_GWSTATE=""; E_GWRTT=""
E_TUN=""; E_TUNSTATE=""; E_DNS=""; E_DNSMS=""; E_PROXY=""; E_VPN_NAME=""
E_EGRESS=""; E_RX_BYTES=-1; E_TX_BYTES=-1; E_SAMPLE_MS=0
E_DOWNLOAD_BPS=0; E_UPLOAD_BPS=0; E_RATE_VALID=0
LAST_DEEP_CHECK=0
SYS_PROXY_STATE="unknown"; SYS_PROXY_SOURCE="not detected"; SYS_PROXY_URL="N/A"
SYS_PROXY_READY=0
IP_LOOKUP_URL="https://free.freeipapi.com/api/v1/json"
IP_REFRESH_INTERVAL=30
IP_FAMILY_MODE=auto       # auto (IPv4 preferred), ipv4, ipv6
IP_INFO_FILE=""; IP_INFO_PID=""; IP_NEXT_AT=0; IP_INFO_LOADED=0
IP_SYSTEM_IP=""; IP_SYSTEM_LOC=""
IP_REAL_IP=""; IP_REAL_LOC=""
IP_PROXY_IP=""; IP_PROXY_LOC=""
ENV_VALID=0

redact_proxy_url() { # URL -> URL without embedded credentials
    local u=$1 scheme rest
    [[ -n $u ]] || { printf 'N/A'; return; }
    if [[ $u == *://* ]]; then scheme=${u%%://*}://; rest=${u#*://}; else scheme=""; rest=$u; fi
    rest=${rest##*@}
    printf '%s%s' "$scheme" "$rest"
}

detect_system_proxy() {
    local mode host port url cfg ptype line val desktop="${XDG_CURRENT_DESKTOP:-} ${DESKTOP_SESSION:-}"
    desktop=${desktop,,}
    SYS_PROXY_STATE="unknown"; SYS_PROXY_SOURCE="not detected"; SYS_PROXY_URL="N/A"

    # GNOME / GTK desktops: query the desktop's actual proxy mode, not just shell variables.
    # Do not let a default GNOME schema mask Plasma's own kioslaverc settings.
    if have gsettings && [[ $desktop == *gnome* || $desktop == *cinnamon* || $desktop == *unity* || $desktop == *mate* ]]; then
        mode="$(gsettings get org.gnome.system.proxy mode 2>/dev/null || true)"
        mode=${mode//\'/}; mode=${mode//\"/}
        case $mode in
            none)
                SYS_PROXY_STATE="inactive"; SYS_PROXY_SOURCE="GNOME"; SYS_PROXY_URL="N/A"; return 0 ;;
            manual)
                for cfg in http https socks; do
                    host="$(gsettings get "org.gnome.system.proxy.$cfg" host 2>/dev/null || true)"
                    port="$(gsettings get "org.gnome.system.proxy.$cfg" port 2>/dev/null || true)"
                    host=${host//\'/}; host=${host//\"/}; port=${port//[^0-9]/}
                    if [[ -n $host ]]; then
                        [[ -n $port ]] || { [[ $cfg == socks ]] && port=1080 || port=8080; }
                        url="$cfg://$host:$port"
                        SYS_PROXY_STATE="active"; SYS_PROXY_SOURCE="GNOME manual"; SYS_PROXY_URL="$url"; return 0
                    fi
                done
                SYS_PROXY_STATE="active"; SYS_PROXY_SOURCE="GNOME manual"; SYS_PROXY_URL="configured (endpoint unavailable)"; return 0 ;;
            auto)
                url="$(gsettings get org.gnome.system.proxy autoconfig-url 2>/dev/null || true)"
                url=${url#\'}; url=${url%\'}; url=${url#\"}; url=${url%\"}
                SYS_PROXY_STATE="active"; SYS_PROXY_SOURCE="GNOME auto/PAC"; SYS_PROXY_URL="$(redact_proxy_url "${url:-automatic configuration}")"; return 0 ;;
        esac
    fi

    # KDE Plasma / KIO proxy settings.
    cfg="${XDG_CONFIG_HOME:-$HOME/.config}/kioslaverc"
    if [[ ( $desktop == *kde* || $desktop == *plasma* || ( -z ${XDG_CURRENT_DESKTOP:-} && -z ${DESKTOP_SESSION:-} ) ) && -r $cfg ]]; then
        ptype="$(awk -F= '/^\[Proxy Settings\]/{s=1;next} /^\[/{s=0} s && /^ProxyType=/{print $2;exit}' "$cfg" 2>/dev/null)"
        case $ptype in
            0) SYS_PROXY_STATE="inactive"; SYS_PROXY_SOURCE="KDE"; SYS_PROXY_URL="N/A"; return 0 ;;
            1)
                for cfg in httpProxy httpsProxy socksProxy; do
                    url="$(awk -F= -v k="$cfg" '/^\[Proxy Settings\]/{s=1;next} /^\[/{s=0} s && $1==k {sub(/^[^=]*=/,"");print;exit}' "${XDG_CONFIG_HOME:-$HOME/.config}/kioslaverc" 2>/dev/null)"
                    if [[ -n $url ]]; then SYS_PROXY_STATE="active"; SYS_PROXY_SOURCE="KDE manual"; SYS_PROXY_URL="$(redact_proxy_url "$url")"; return 0; fi
                done
                SYS_PROXY_STATE="active"; SYS_PROXY_SOURCE="KDE manual"; SYS_PROXY_URL="configured (endpoint unavailable)"; return 0 ;;
            2|3) SYS_PROXY_STATE="active"; SYS_PROXY_SOURCE="KDE automatic"; SYS_PROXY_URL="PAC/WPAD"; return 0 ;;
        esac
    fi

    # Environment proxies are real for programs inheriting this environment, but aren't proof that every desktop app uses them.
    for cfg in ALL_PROXY all_proxy HTTPS_PROXY https_proxy HTTP_PROXY http_proxy; do
        val=${!cfg:-}
        if [[ -n $val ]]; then
            SYS_PROXY_STATE="active"; SYS_PROXY_SOURCE="environment ($cfg)"; SYS_PROXY_URL="$(redact_proxy_url "$val")"; return 0
        fi
    done
    SYS_PROXY_STATE="unknown"; SYS_PROXY_SOURCE="desktop setting unavailable"; SYS_PROXY_URL="N/A"
}

json_string_field() { # JSON key -> prints its simple string value
    local json=$1 key=$2 pattern
    pattern="\"${key}\"[[:space:]]*:[[:space:]]*\"([^\"]*)\""
    if [[ $json =~ $pattern ]]; then printf '%s' "${BASH_REMATCH[1]}"; fi
}

geo_clean() { # trim spaces and trailing separators from a GeoIP field
    local value=${1:-}
    value=${value#"${value%%[![:space:]]*}"}
    value=${value%"${value##*[![:space:]]}"}
    value=${value%%+([,.;:[:space:]])}
    value=${value%"${value##*[![:space:]]}"}
    [[ $value == null || $value == Unknown || $value == unknown ]] && value=""
    GEO_CLEAN=$value
}

curl_supports_ifhost() { # curl/libcurl 8.9.0 introduced interface+source binding
    local version major minor patch
    version="$("$CURL_BIN" --version 2>/dev/null | awk 'NR==1 {print $2; exit}')"
    [[ $version =~ ^([0-9]+)\.([0-9]+)\.([0-9]+) ]] || return 1
    major=${BASH_REMATCH[1]}; minor=${BASH_REMATCH[2]}; patch=${BASH_REMATCH[3]}
    (( major > 8 || (major == 8 && minor >= 9) ))
}

direct_route_prepare() { # family(4|6) physical_interface endpoint_host -> DIRECT_SRC / DIRECT_TARGET
    local family=$1 iface=$2 host=$3 addr target=""
    DIRECT_SRC=""; DIRECT_TARGET=""
    [[ -n $IP_BIN && -n $iface && -n $host && -d /sys/class/net/$iface ]] || return 1

    # Do not use the current default route to decide whether the physical path
    # exists. A TUN client may replace the default route or install policy rules;
    # the socket below is explicitly bound to this physical device and source.
    if [[ $family == 4 ]]; then
        addr="$(LC_ALL=C "$IP_BIN" -4 -o addr show dev "$iface" scope global 2>/dev/null | awk '{for(i=1;i<=NF;i++) if($i=="inet"){split($(i+1),a,"/"); if(a[1]!=""){print a[1]; exit}}}')"
        if have getent; then
            target="$(run_to 3 getent ahostsv4 "$host" 2>/dev/null | awk 'NF {print $1; exit}')"
        fi
    else
        addr="$(LC_ALL=C "$IP_BIN" -6 -o addr show dev "$iface" scope global 2>/dev/null | awk '{for(i=1;i<=NF;i++) if($i=="inet6"){split($(i+1),a,"/"); if(a[1]!="" && a[1] !~ /^fe80:/){print a[1]; exit}}}')"
        if have getent; then
            target="$(run_to 3 getent ahostsv6 "$host" 2>/dev/null | awk 'NF {print $1; exit}')"
        fi
    fi
    [[ -n $addr ]] || return 1

    # DNS resolution is only an optimisation for --resolve. If getent is
    # unavailable or DNS is intercepted by the VPN, let curl resolve the name;
    # its HTTP socket remains bound to the physical interface either way.
    DIRECT_SRC=$addr
    DIRECT_TARGET=$target
    return 0
}

ip_lookup() { # system | direct | netscope [proxy_url] [physical_interface] -> "ip<TAB>city, country"
    local mode=$1 proxy=${2:-} iface=${3:-} json ip city region country country_code loc endpoint family host resolve_ip
    local -a args=(-fsS --connect-timeout 4 --max-time 7 -H 'Accept: application/json' -A "Sakura-NetScope/$VERSION")
    local -a endpoints=("$IP_LOOKUP_URL" "https://ipwho.is/" "https://ipapi.co/json/" "https://ipinfo.io/json" "https://api.ipify.org?format=json" "https://api.ipify.org" "https://icanhazip.com")
    local -a families=()
    case ${IP_FAMILY_MODE:-auto} in
        ipv4) families=(4) ;;
        ipv6) families=(6) ;;
        *)    families=(4 6) ;;
    esac

    case $mode in
        system)
            # Public IP uses the configured system/default route. Ignore shell
            # proxy variables; only an explicitly detected desktop-wide manual
            # proxy is applied as a system route.
            args+=(--noproxy '*')
            if [[ $SYS_PROXY_STATE == active && $SYS_PROXY_SOURCE == *manual* && $SYS_PROXY_URL == *://* ]]; then
                normalize_curl_proxy "$SYS_PROXY_URL"
                args+=(--proxy "$CURL_PROXY_URL" --noproxy "")
            fi
            ;;
        direct)
            [[ -n $iface ]] || return 1
            args+=(--noproxy '*')
            ;;
        netscope)
            [[ -n $proxy ]] || return 1
            normalize_curl_proxy "$proxy"
            [[ -n $CURL_PROXY_URL ]] || return 1
            args+=(--proxy "$CURL_PROXY_URL" --noproxy "")
            ;;
        *) return 1 ;;
    esac

    for family in "${families[@]}"; do
        for endpoint in "${endpoints[@]}"; do
            # Build fresh arguments for every endpoint. Reusing the previous
            # endpoint's --resolve/bind options could send the next lookup to
            # the wrong address or leave stale routing information behind.
            local -a request_args=("${args[@]}" "-$family")
            if [[ $mode == direct ]]; then
                host=${endpoint#*://}; host=${host%%/*}; host=${host%%:*}
                direct_route_prepare "$family" "$iface" "$host" || continue
                if curl_supports_ifhost; then
                    request_args+=(--interface "ifhost!${iface}!${DIRECT_SRC}")
                else
                    # Older curl still supports SO_BINDTODEVICE through the
                    # interface name; the kernel selects the source on that NIC.
                    request_args+=(--interface "$iface")
                fi
                if [[ -n $DIRECT_TARGET ]]; then
                    resolve_ip=$DIRECT_TARGET
                    [[ $family == 6 ]] && resolve_ip="[$resolve_ip]"
                    request_args+=(--resolve "${host}:443:${resolve_ip}")
                fi
            fi

            json="$(env -u ALL_PROXY -u all_proxy -u HTTP_PROXY -u http_proxy -u HTTPS_PROXY -u https_proxy -u NO_PROXY -u no_proxy \
                LC_ALL=C "$CURL_BIN" -q "${request_args[@]}" "$endpoint" 2>/dev/null)" || continue

            [[ $json =~ "success"[[:space:]]*:[[:space:]]*false ]] && continue
            ip="$(json_string_field "$json" ip_address)"
            [[ -z $ip ]] && ip="$(json_string_field "$json" ip)"
            [[ -z $ip ]] && ip="$(json_string_field "$json" ipAddress)"
            [[ -z $ip ]] && ip="$(json_string_field "$json" query)"
            if [[ -z $ip ]]; then
                local raw_ip="$(trim "$json")"
                [[ $raw_ip =~ ^[0-9A-Fa-f:.]+$ ]] && ip=$raw_ip
            fi
            [[ $ip =~ ^[0-9A-Fa-f:.]+$ ]] || continue
            if [[ $family == 4 ]]; then [[ $ip != *:* ]] || continue
            else [[ $ip == *:* ]] || continue
            fi

            city="$(json_string_field "$json" city)"
            [[ -z $city ]] && city="$(json_string_field "$json" cityName)"
            region="$(json_string_field "$json" region)"
            [[ -z $region ]] && region="$(json_string_field "$json" regionName)"
            country="$(json_string_field "$json" country)"
            [[ -z $country ]] && country="$(json_string_field "$json" countryName)"
            [[ -z $country ]] && country="$(json_string_field "$json" country_name)"
            country_code="$(json_string_field "$json" country_code)"
            [[ -z $country_code ]] && country_code="$(json_string_field "$json" countryCode)"

            geo_clean "$city"; city=$GEO_CLEAN
            geo_clean "$region"; region=$GEO_CLEAN
            geo_clean "$country"; country=$GEO_CLEAN
            geo_clean "$country_code"; country_code=$GEO_CLEAN
            loc=$city
            [[ -z $loc ]] && loc=$region
            [[ -z $country ]] && country=$country_code
            if [[ -n $country ]]; then
                [[ -n $loc ]] && loc+=", "
                loc+="$country"
            fi
            loc=${loc//$'\t'/ }; loc=${loc//$'\n'/ }; loc=${loc//$'\r'/ }
            loc=${loc//|/ }
            printf '%s\t%s' "$ip" "${loc:-unknown location}"
            return 0
        done
    done
    return 1
}
refresh_ip_info_job() {
    local base="$IP_INFO_FILE.work.$BASHPID" p1 p2 p3
    [[ -n $CURL_BIN ]] || return 1
    # Public IP and Direct IP are always independent measurements:
    #   system = whatever the current default/system route exposes
    #   direct = physical NIC + its assigned source address, without proxies
    # Do not infer directness from E_TUNSTATE: TUN clients often leave the
    # physical default route visible in the main table while steering sockets
    # through policy-routing rules. Reusing Public in that case reports the VPN.
    # Keep the three independent observations sequential. Small local proxy
    # daemons can reject or queue concurrent GeoIP requests; the refresh runs
    # in the background already, so serial requests do not block the TUI.
    ip_lookup system > "$base.system" 2>/dev/null || :
    if [[ -n $E_PHYS ]]; then
        ip_lookup direct "" "$E_PHYS" > "$base.real" 2>/dev/null || :
    else
        : > "$base.real"
    fi
    if [[ -n $EFF_PROXY && $EFF_PROXY != *" "* && $PROXY_EP != invalid ]]; then
        ip_lookup netscope "$EFF_PROXY" > "$base.proxy" 2>/dev/null || :
    else
        : > "$base.proxy"
    fi

    # Do not reject an independently bound physical result merely because it
    # happens to equal the system result (for example, when the VPN is idle).
    [[ -d $TMPD && ! -e $TMPD/.shutdown ]] || { rm -f "$base."*; return 0; }
    {
        printf 'ip_family\t%s\n' "$IP_FAMILY_MODE"
        printf 'system\t'; cat "$base.system" 2>/dev/null || true; printf '\n'
        printf 'real\t'; cat "$base.real" 2>/dev/null || true; printf '\n'
        printf 'proxy\t'; cat "$base.proxy" 2>/dev/null || true; printf '\n'
        printf 'proxy_url\t%s\n' "$PROXY_URL"
    } > "$IP_INFO_FILE.tmp.$BASHPID" 2>/dev/null || { rm -f "$base."*; return 1; }
    mv -f -- "$IP_INFO_FILE.tmp.$BASHPID" "$IP_INFO_FILE" 2>/dev/null || :
    rm -f "$base."*
}
start_ip_info_refresh() {
    (( PRIVACY )) && return 0
    [[ -n $CURL_BIN && -n $IP_INFO_FILE && -d $TMPD && $ENV_VALID == 1 ]] || return 0
    resolve_proxy >/dev/null 2>&1 || :
    (( SYS_PROXY_READY )) || return 0
    if [[ -n $IP_INFO_PID ]] && kill -0 "$IP_INFO_PID" 2>/dev/null; then return 0; fi
    if [[ -n $IP_INFO_PID ]]; then wait "$IP_INFO_PID" 2>/dev/null || :; IP_INFO_PID=""; fi
    (( SECONDS < IP_NEXT_AT )) && return 0
    IP_NEXT_AT=$(( SECONDS + IP_REFRESH_INTERVAL ))
    IP_INFO_LOADED=0
    rm -f -- "$IP_INFO_FILE"
    refresh_ip_info_job >/dev/null 2>&1 &
    IP_INFO_PID=$!
}

load_ip_info_result() {
    local kind ip loc saved_proxy="" saved_family="$IP_FAMILY_MODE"
    (( IP_INFO_LOADED )) && return 1
    [[ -r $IP_INFO_FILE ]] || return 1
    while IFS=$'\t' read -r kind ip loc || [[ -n $kind ]]; do
        case $kind in
            ip_family) saved_family=$ip ;;
            system)
                if [[ $ip =~ ^[0-9A-Fa-f:.]+$ ]]; then IP_SYSTEM_IP=$ip; IP_SYSTEM_LOC=${loc:-}; fi ;;
            real)
                # An empty real row is authoritative: if TUN bypass failed,
                # clear an older value instead of continuing to show a VPN IP.
                IP_REAL_IP=""; IP_REAL_LOC=""
                if [[ $ip =~ ^[0-9A-Fa-f:.]+$ ]]; then IP_REAL_IP=$ip; IP_REAL_LOC=${loc:-}; fi ;;
            proxy)
                if [[ $ip =~ ^[0-9A-Fa-f:.]+$ ]]; then IP_PROXY_IP=$ip; IP_PROXY_LOC=${loc:-}; fi ;;
            proxy_url) saved_proxy=$ip ;;
        esac
    done < "$IP_INFO_FILE"
    if [[ $saved_proxy != "$PROXY_URL" ]]; then IP_PROXY_IP=""; IP_PROXY_LOC=""; fi
    # Ignore results from a refresh that started before the user changed the
    # selected IP family. Its background worker may finish after the setting.
    if [[ $saved_family != "$IP_FAMILY_MODE" ]]; then
        IP_SYSTEM_IP=""; IP_SYSTEM_LOC=""; IP_REAL_IP=""; IP_REAL_LOC=""; IP_PROXY_IP=""; IP_PROXY_LOC=""
    fi
    IP_INFO_LOADED=1
    if [[ -n $IP_INFO_PID ]] && ! kill -0 "$IP_INFO_PID" 2>/dev/null; then
        wait "$IP_INFO_PID" 2>/dev/null || :; IP_INFO_PID=""
    fi
    return 0
}

format_ip_location() { # IP LOCATION -> IP_DISPLAY (location first)
    local ip=${1:-} loc=${2:-}
    if [[ -n $ip && $ip != - && $ip != -- ]]; then
        if [[ -n $loc && $loc != - && $loc != "unknown location" ]]; then
            IP_DISPLAY="$loc ~ $ip"
        else
            IP_DISPLAY=$ip
        fi
    else IP_DISPLAY="UNKNOWN"; fi
}

ingest_env() {
    local f="$CDIR/env" k v rx=-1 tx=-1 sample=0 old_rx=$E_RX_BYTES old_tx=$E_TX_BYTES old_ms=$E_SAMPLE_MS
    local old_egress=$E_EGRESS
    [[ -f $f ]] || return 0
    while IFS='=' read -r k v || [[ -n $k ]]; do
        case $k in
            route) E_ROUTE=$v ;; egress) E_EGRESS=$v ;; phys) E_PHYS=$v ;; type) E_TYPE=$v ;;
            ssid) E_SSID=$v ;; ip) E_IP=$v ;; gw) E_GW=$v ;; gwstate) E_GWSTATE=$v ;; gwrtt) E_GWRTT=$v ;;
            tun) E_TUN=$v ;; tunstate) E_TUNSTATE=$v ;; vpnname) E_VPN_NAME=$v ;;
            dns) E_DNS=$v ;; dnsms) E_DNSMS=$v ;; proxy) E_PROXY=$v ;;
            rx_bytes) rx=$v ;; tx_bytes) tx=$v ;; sample_ms) sample=$v ;;
        esac
    done < "$f"
    E_RATE_VALID=0; E_DOWNLOAD_BPS=0; E_UPLOAD_BPS=0
    if [[ $rx =~ ^[0-9]+$ && $tx =~ ^[0-9]+$ && $sample =~ ^[0-9]+$ ]]; then
        if [[ $old_egress == "$E_EGRESS" && $old_rx =~ ^[0-9]+$ && $old_tx =~ ^[0-9]+$ && $old_ms =~ ^[0-9]+$ ]] && (( sample > old_ms )); then
            local elapsed=$((sample - old_ms)) drx=$((rx - old_rx)) dtx=$((tx - old_tx))
            if (( drx >= 0 && dtx >= 0 )); then
                E_DOWNLOAD_BPS=$(( drx * 1000 / elapsed ))
                E_UPLOAD_BPS=$(( dtx * 1000 / elapsed ))
                E_RATE_VALID=1
            fi
        fi
        E_RX_BYTES=$rx; E_TX_BYTES=$tx; E_SAMPLE_MS=$sample
    else
        E_RX_BYTES=-1; E_TX_BYTES=-1; E_SAMPLE_MS=0
    fi
    ENV_VALID=1
}

# ── Cycle management ─────────────────────────────────────────────────────────
TMPD=""; CDIR=""; CPIDS=(); CYCLE_RUNNING=0; CYCLE_T0=0; CYCLES=0; NEXT_AT=0
CYCLE_INGESTED=(); PARTIAL_CHANGED=0
PAUSED=0; REFRESH_REQ=0; LAST_UPDATE=""
SYS_PROXY_FILE=""; SYS_PROXY_PID=""; SYS_PROXY_READY=0
SHUTTING_DOWN=0; CLEANUP_ACTIVE=0; ACTIVE_IO_PID=""

terminate_process_tree() { # terminate a tracked job and all descendants, then reap the caller's job
    local root=${1:-} pid ppid changed state attempt remaining
    local snapshot live_snapshot
    local -a descendants=() targets=()
    local -A seen=() states=()
    [[ $root =~ ^[0-9]+$ ]] || return 0
    # One process-table snapshot identifies the complete current descendant tree.
    snapshot="$(ps -eo pid=,ppid= 2>/dev/null || true)"
    seen["$root"]=1
    while :; do
        changed=0
        while read -r pid ppid; do
            [[ $pid =~ ^[0-9]+$ && $ppid =~ ^[0-9]+$ ]] || continue
            [[ -n ${seen[$ppid]:-} && -z ${seen[$pid]:-} ]] || continue
            seen["$pid"]=1; descendants+=("$pid"); changed=1
        done <<< "$snapshot"
        (( changed )) || break
    done
    targets=("${descendants[@]}" "$root")
    for pid in "${descendants[@]}"; do kill -TERM "$pid" 2>/dev/null || true; done
    kill -TERM "$root" 2>/dev/null || true
    # Give cooperative workers a short grace period, using one process snapshot
    # per pass rather than spawning ps once for every descendant.
    for (( attempt=0; attempt<5; attempt++ )); do
        live_snapshot="$(ps -eo pid=,stat= 2>/dev/null || true)"
        states=()
        while read -r pid state; do [[ $pid =~ ^[0-9]+$ ]] && states["$pid"]=$state; done <<< "$live_snapshot"
        remaining=0
        for pid in "${targets[@]}"; do
            state=${states[$pid]:-}
            [[ -n $state && $state != Z* ]] && { remaining=1; break; }
        done
        (( remaining )) || break
        sleep 0.04
    done
    live_snapshot="$(ps -eo pid=,stat= 2>/dev/null || true)"
    states=()
    while read -r pid state; do [[ $pid =~ ^[0-9]+$ ]] && states["$pid"]=$state; done <<< "$live_snapshot"
    for pid in "${targets[@]}"; do
        state=${states[$pid]:-}
        [[ -n $state && $state != Z* ]] && kill -KILL "$pid" 2>/dev/null || true
    done
}


kill_children() {
    local p job
    local -a running=() tracked=()
    # Never signal stale PIDs: only process IDs still reported as live shell jobs.
    while IFS= read -r p; do [[ -n $p ]] && running+=("$p"); done < <(jobs -pr)
    for p in "${CPIDS[@]+${CPIDS[@]}}"; do
        for job in "${running[@]}"; do
            if [[ $p == "$job" ]]; then tracked+=("$p"); break; fi
        done
    done
    for p in "${tracked[@]}"; do terminate_process_tree "$p"; done
    for p in "${CPIDS[@]+${CPIDS[@]}}"; do wait "$p" 2>/dev/null || true; done
    CPIDS=()
}

reap_children() { # wait only for scheduler/environment jobs reported complete by the cycle
    local p
    for p in "${CPIDS[@]+${CPIDS[@]}}"; do wait "$p" 2>/dev/null || true; done
    CPIDS=()
}

run_probe_pool() { # scheduler lives in the background; never blocks the keyboard/event loop
    local i active=0 p
    local -a children=()
    for (( i = 0; i < NPROV; i++ )); do
        [[ -e $TMPD/.shutdown ]] && break
        provider_scan_enabled "$i" || continue
        ( probe_provider "$i" ) &
        children+=("$!")
        active=$((active + 1))
        if (( active >= MAX_PARALLEL_PROBES )); then
            if (( BASH_VERSINFO[0] > 4 || (BASH_VERSINFO[0] == 4 && BASH_VERSINFO[1] >= 3) )); then
                wait -n 2>/dev/null || true
            else
                # Compatibility path for older Bash; any wait delay stays outside the TUI.
                p=${children[0]:-}
                [[ -n $p ]] && wait "$p" 2>/dev/null || true
            fi
            active=$((active - 1))
        fi
    done
    for p in "${children[@]}"; do wait "$p" 2>/dev/null || true; done
}

start_system_proxy_detection() { # asynchronous: a desktop D-Bus query may be slow or unavailable
    [[ ${SHUTTING_DOWN:-0} == 0 && -n $SYS_PROXY_FILE && -d $TMPD && ! -e $TMPD/.shutdown ]] || return 1
    if [[ -n $SYS_PROXY_PID ]] && kill -0 "$SYS_PROXY_PID" 2>/dev/null; then return 0; fi
    SYS_PROXY_READY=0
    rm -f -- "$SYS_PROXY_FILE" "$SYS_PROXY_FILE.tmp"
    (
        detect_system_proxy
        [[ -d $TMPD && ! -e $TMPD/.shutdown ]] || exit 0
        local_tmp="$SYS_PROXY_FILE.tmp.$BASHPID"
        printf 'state=%s\nsource=%s\nurl=%s\n' "$SYS_PROXY_STATE" "$SYS_PROXY_SOURCE" "$SYS_PROXY_URL" > "$local_tmp" 2>/dev/null || exit 0
        if [[ -d $TMPD && ! -e $TMPD/.shutdown ]]; then mv -f -- "$local_tmp" "$SYS_PROXY_FILE" 2>/dev/null || :; else rm -f -- "$local_tmp"; fi
    ) >/dev/null 2>&1 &
    SYS_PROXY_PID=$!
}

load_system_proxy_result() {
    local k v
    (( SYS_PROXY_READY )) && return 1
    [[ -r $SYS_PROXY_FILE ]] || return 1
    while IFS='=' read -r k v || [[ -n $k ]]; do
        case $k in state) SYS_PROXY_STATE=$v ;; source) SYS_PROXY_SOURCE=$v ;; url) SYS_PROXY_URL=$v ;; esac
    done < "$SYS_PROXY_FILE"
    SYS_PROXY_READY=1
    if [[ -n $SYS_PROXY_PID ]]; then wait "$SYS_PROXY_PID" 2>/dev/null || true; SYS_PROXY_PID=""; fi
    return 0
}

start_cycle() {
    local deep=0
    (( SHUTTING_DOWN )) && return 1
    [[ -n $TMPD && -d $TMPD && ! -e $TMPD/.shutdown ]] || return 1
    rm -rf -- "$CDIR"; mkdir -p -- "$CDIR" || return 1
    CPIDS=(); CYCLE_INGESTED=(); PARTIAL_CHANGED=0
    (( CYCLES == 0 || SECONDS - LAST_DEEP_CHECK >= ENV_DEEP_INTERVAL )) && deep=1
    (( deep )) && LAST_DEEP_CHECK=$SECONDS
    # The worker scheduler enforces the cap in a separate process. Start-up and
    # keyboard handling return immediately even when network endpoints time out.
    ( run_probe_pool ) &
    CPIDS+=("$!")
    (
        [[ -d $CDIR && ! -e $TMPD/.shutdown ]] || exit 0
        env_tmp="$CDIR/env.tmp.$BASHPID"
        gather_env "$deep" > "$env_tmp" 2>/dev/null || exit 0
        if [[ -d $CDIR && ! -e $TMPD/.shutdown ]]; then mv -f -- "$env_tmp" "$CDIR/env" 2>/dev/null || :; else rm -f -- "$env_tmp"; fi
    ) &
    CPIDS+=("$!")
    CYCLE_RUNNING=1; CYCLE_T0=$SECONDS; CYCLE_TIMED_OUT=0
}

CYCLE_TIMED_OUT=0
cycle_finished() {
    local i
    (( CYCLE_RUNNING )) || return 1
    if (( SECONDS - CYCLE_T0 >= CYCLE_MAX )); then CYCLE_TIMED_OUT=1; return 0; fi
    [[ -f $CDIR/env ]] || return 1
    for (( i = 0; i < NPROV; i++ )); do
        provider_scan_enabled "$i" || continue
        [[ -f $CDIR/p$i ]] || return 1
    done
    return 0
}

ingest_probe_result() { # index -> 0 if a fresh result was ingested
    local i=$1 line kv icmp rtt https hcode hms dns ok via
    local -a a
    [[ ${CYCLE_INGESTED[$i]:-0} == 1 ]] && return 1
    provider_scan_enabled "$i" || { CYCLE_INGESTED[i]=1; return 1; }
    [[ -f $CDIR/p$i ]] || return 1
    read -r line < "$CDIR/p$i" || return 1
    icmp=na; rtt=-; https=na; hcode=-; hms=-; dns=na
    for kv in $line; do
        case ${kv%%=*} in
            icmp) icmp=${kv#*=} ;; rtt) rtt=${kv#*=} ;; https) https=${kv#*=} ;;
            hcode) hcode=${kv#*=} ;; hms) hms=${kv#*=} ;; dns) dns=${kv#*=} ;;
        esac
    done
    CYCLE_INGESTED[i]=1
    ok=-1
    if [[ $icmp == ok || $https == ok || $dns == ok ]]; then ok=1
    elif [[ $icmp == fail || $https == fail || $dns == fail ]]; then ok=0; fi
    (( ok == -1 )) && return 1

    P_HIST[i]="${P_HIST[i]}$ok"
    (( ${#P_HIST[i]} > WINDOW )) && P_HIST[i]=${P_HIST[i]: -WINDOW}
    if [[ $icmp != na ]]; then
        if [[ $icmp == ok ]]; then P_IHIST[i]="${P_IHIST[i]}1"; else P_IHIST[i]="${P_IHIST[i]}0"; fi
        (( ${#P_IHIST[i]} > WINDOW )) && P_IHIST[i]=${P_IHIST[i]: -WINDOW}
    fi
    if [[ $icmp == ok && $rtt =~ ^[0-9]+$ ]]; then
        read -ra a <<< "${P_RTTS[i]} $rtt"
        (( ${#a[@]} > WINDOW )) && a=("${a[@]: -WINDOW}")
        P_RTTS[i]="${a[*]}"
        P_LASTRTT[i]=$rtt; P_CURRTT[i]=$rtt
    else
        P_CURRTT[i]="-"
    fi
    via=""
    [[ $icmp == ok ]] && via+="i"
    [[ $https == ok ]] && via+="${via:+.}h"
    [[ $dns == ok ]] && via+="${via:+.}d"
    P_VIA[i]=${via:--}
    P_ICMP[i]=$icmp; P_HTTPS[i]=$https; P_HCODE[i]=$hcode; P_HMS[i]=$hms; P_DNS[i]=$dns
    return 0
}

ingest_partial_results() { # consume each provider as soon as its result file appears
    local i changed=0
    (( CYCLE_RUNNING )) || return 1
    for (( i = 0; i < NPROV; i++ )); do
        if ingest_probe_result "$i"; then changed=1; fi
    done
    (( changed )) && PARTIAL_CHANGED=1
    return 0
}

ingest_cycle() {
    local i
    ingest_env
    # Results already shown during the cycle are marked and never counted twice.
    for (( i = 0; i < NPROV; i++ )); do ingest_probe_result "$i" || true; done
    CYCLES=$(( CYCLES + 1 ))
    printf -v LAST_UPDATE '%(%H:%M:%S)T' -1
}

# ── Metrics ──────────────────────────────────────────────────────────────────
prov_metrics() { # index -> M_SAMPLES M_ONES M_PCT M_STATE M_LASTOK
    local i=$1 h=${P_HIST[$1]} ones cur=${P_CURRTT[$1]}
    M_SAMPLES=${#h}
    ones=${h//0/}; M_ONES=${#ones}
    if (( M_SAMPLES == 0 )); then M_STATE=PENDING; M_PCT=-1; M_LASTOK=-1; return; fi
    M_LASTOK=${h: -1}
    # Show the current reachability immediately; do not hide the bar during warm-up.
    M_PCT=$(( M_ONES * 100 / M_SAMPLES ))
    if (( M_SAMPLES < MIN_SAMPLES )); then M_STATE="WARMING UP"; return; fi
    if (( M_PCT == 0 )); then M_STATE=DOWN
    elif [[ $M_LASTOK == 0 ]]; then
        if (( M_PCT >= 50 )); then M_STATE=DEGRADED; else M_STATE=DOWN; fi
    elif (( M_PCT < 80 )) || { [[ $cur != - ]] && (( cur >= DEGRADED_RTT )); }; then M_STATE=DEGRADED
    else M_STATE=UP; fi
    # The rolling percentage remains useful for history, but a current DOWN
    # result must not leave a visibly green/partially-full bar during an outage.
    [[ $M_STATE == DOWN ]] && M_PCT=0
}

QUAL_NAMES=(EXCELLENT GOOD DECENT USABLE POOR AWFUL)
SUM_CACHE_KEY=("" "")
SUM_CACHE_EL=(0 0); SUM_CACHE_RE=(0 0); SUM_CACHE_N=(0 0)
SUM_CACHE_MEAN=(N/A N/A); SUM_CACHE_MED=(N/A N/A); SUM_CACHE_LOSS=(N/A N/A)
SUM_CACHE_STATUS=(UNKNOWN UNKNOWN); SUM_CACHE_QUAL=(N/A N/A); SUM_CACHE_PCT=(-1 -1)

store_summary_cache() { # category key; cache current S_* results for reuse while rendering a frame
    local c=$1 key=$2
    SUM_CACHE_KEY[c]=$key; SUM_CACHE_EL[c]=$S_EL; SUM_CACHE_RE[c]=$S_RE; SUM_CACHE_N[c]=$S_N
    SUM_CACHE_MEAN[c]=$S_MEAN; SUM_CACHE_MED[c]=$S_MED; SUM_CACHE_LOSS[c]=$S_LOSS
    SUM_CACHE_STATUS[c]=$S_STATUS; SUM_CACHE_QUAL[c]=$S_QUAL; SUM_CACHE_PCT[c]=$S_PCT
}

cat_summary() { # category -> S_* globals; cached per cycle/settings to avoid repeated sorting
    local c=$1 key list i h el=0 re=0 n=0 sum=0 it=0 ifail=0 z
    local -a all=() sorted=()
    key="${CYCLES}:${WINDOW}:${MIN_SAMPLES}:${DEGRADED_RTT}:${SCAN_GLOBAL_PROVIDERS}${SCAN_GLOBAL_SITES}${SCAN_INSIDE_PROVIDERS}${SCAN_INSIDE_SITES}${SCAN_GLOBAL_MIRRORS}${SCAN_INSIDE_MIRRORS}"
    if [[ ${SUM_CACHE_KEY[$c]:-} == "$key" ]]; then
        S_EL=${SUM_CACHE_EL[$c]}; S_RE=${SUM_CACHE_RE[$c]}; S_N=${SUM_CACHE_N[$c]}
        S_MEAN=${SUM_CACHE_MEAN[$c]}; S_MED=${SUM_CACHE_MED[$c]}; S_LOSS=${SUM_CACHE_LOSS[$c]}
        S_STATUS=${SUM_CACHE_STATUS[$c]}; S_QUAL=${SUM_CACHE_QUAL[$c]}; S_PCT=${SUM_CACHE_PCT[$c]}
        return 0
    fi
    [[ $c == 0 ]] && list=$LIST0 || list=$LIST1
    for i in $list; do
        provider_scan_enabled "$i" || continue
        prov_metrics "$i"
        if (( M_SAMPLES >= MIN_SAMPLES )); then
            el=$((el + 1))
            (( M_LASTOK == 1 )) && re=$((re + 1))
        fi
        if [[ -n ${P_RTTS[$i]} ]]; then all+=(${P_RTTS[$i]}); fi
        h=${P_IHIST[$i]}
        if [[ -n $h ]]; then z=${h//1/}; it=$((it + ${#h})); ifail=$((ifail + ${#z})); fi
    done
    S_EL=$el; S_RE=$re; S_N=${#all[@]}
    S_MEAN="N/A"; S_MED="N/A"; S_LOSS="N/A"
    if (( S_N > 0 )); then
        for i in "${all[@]}"; do sum=$((sum + i)); done
        S_MEAN=$(( sum / S_N ))
        mapfile -t sorted < <(printf '%s\n' "${all[@]}" | sort -n)
        if (( S_N % 2 )); then S_MED=${sorted[S_N / 2]}
        else S_MED=$(( (sorted[S_N / 2 - 1] + sorted[S_N / 2]) / 2 )); fi
    fi
    (( it > 0 )) && S_LOSS=$(( ifail * 100 / it ))
    if (( el == 0 )); then
        S_STATUS=UNKNOWN; S_QUAL="N/A"; S_PCT=-1
        store_summary_cache "$c" "$key"
        return 0
    fi
    S_PCT=$(( re * 100 / el ))
    if (( re == 0 )); then S_STATUS=DISCONNECTED
    elif (( S_PCT >= 60 )); then S_STATUS=CONNECTED
    else S_STATUS=DEGRADED; fi
    if (( re == 0 )); then S_QUAL="N/A"; store_summary_cache "$c" "$key"; return 0; fi
    local qr qm=0
    if   (( S_PCT >= 95 )); then qr=0
    elif (( S_PCT >= 85 )); then qr=1
    elif (( S_PCT >= 70 )); then qr=2
    elif (( S_PCT >= 50 )); then qr=3
    elif (( S_PCT >= 25 )); then qr=4
    else qr=5; fi
    if (( S_N > 0 )); then
        if   (( S_MEAN <= 40 )); then qm=0
        elif (( S_MEAN <= 80 )); then qm=1
        elif (( S_MEAN <= 150 )); then qm=2
        elif (( S_MEAN <= 300 )); then qm=3
        elif (( S_MEAN <= 600 )); then qm=4
        else qm=5; fi
    fi
    (( qm > qr )) && qr=$qm
    S_QUAL=${QUAL_NAMES[qr]}
    store_summary_cache "$c" "$key"
}

# colour for a label (result in CLR)
clr_for() {
    case $1 in
        CONNECTED|UP|EXCELLENT|GOOD|ok|reply|working) CLR=$GREEN ;;
        DEGRADED|DECENT|USABLE|"LOCAL ONLY"|warn) CLR=$YELLOW ;;
        DISCONNECTED|DOWN|POOR|AWFUL|bad|FAILING) CLR=$RED ;;
        *) CLR=$GRAY ;;
    esac
}

# ── Frame building blocks ────────────────────────────────────────────────────
OUT=()

box_top() { # outer_w title border_colour
    local w=$1 t=$2 bc=$3 title_len
    # Titles may contain ANSI colours (e.g. INACTIVE); count visible cells only.
    vlen "$t"; title_len=$VL
    hline $(( w - title_len - 5 ))
    local title_text=${t//"$RESET"/"$RESET$BG_ELEVATED"}
    BOX="${bc}${B_TL}${B_H}${BG_ELEVATED} ${BOLD}${PINK}${title_text}${RESET}${BG_ELEVATED}${bc} ${BG_ELEVATED}${HL}${B_TR}${RESET}"
}
box_mid() { # outer_w title border_colour [right_text]
    local w=$1 t=$2 bc=$3 r=${4:-} title_len right_len
    # Keep the title/divider row on the Island surface in Light appearance.
    vlen "$t"; title_len=$VL
    local title_text=${t//"$RESET"/"$RESET$BG_ISLAND"}
    if [[ -n $r ]]; then
        vlen "$r"; right_len=$VL
        hline $(( w - title_len - 5 - right_len - 3 ))
        BOX="${bc}${B_ML}${B_H}${BG_ISLAND} ${BOLD}${PINK}${title_text}${RESET}${BG_ISLAND}${bc} ${BG_ISLAND}${HL} ${GRAY}${r}${RESET}${BG_ISLAND}${bc} ${BG_ISLAND}${B_H}${B_MR}${RESET}"
    else
        hline $(( w - title_len - 5 ))
        BOX="${bc}${B_ML}${B_H}${BG_ISLAND} ${BOLD}${PINK}${title_text}${RESET}${BG_ISLAND}${bc} ${BG_ISLAND}${HL}${B_MR}${RESET}"
    fi
}
box_bottom() { hline $(( $1 - 2 )); BOX="${3}${B_BL}${HL}${B_BR}${RESET}"; }
box_row() { # outer_w content border_colour
    padr "$2" $(( $1 - 4 ))
    if [[ -n $BG_ISLAND ]]; then
        local island_text=${PADDED//"$RESET"/"$RESET$BG_ISLAND"}
        BOX="${3}${B_V}${RESET}${BG_ISLAND} ${island_text}${BG_ISLAND} ${3}${B_V}${RESET}"
    else
        BOX="${3}${B_V}${RESET} ${PADDED} ${3}${B_V}${RESET}"
    fi
}

# key/value row: state label value
kv() {
    local st=$1 label=$2 value=$3 ic col
    case $st in
        ok)   ic="${GREEN}${G_OK}${RESET}";   col=$GREEN ;;
        warn) ic="${YELLOW}${G_WARN}${RESET}"; col=$YELLOW ;;
        bad)  ic="${RED}${G_BAD}${RESET}";     col=$RED ;;
        unk)  ic="${GRAY}${G_UNK}${RESET}";    col=$GRAY ;;
        *)    ic="${GRAY}${G_DOT}${RESET}";    col='' ;;
    esac
    printf -v KV '%s %s%-10s%s %s%s%s' "$ic" "$CYAN" "$label" "$RESET" "$col" "$value" "$RESET"
}

# Sakura logo: the same tree and title as Sakura Downloader (26 columns, 10 rows)
TREE_BIG=(
'        .@@@@@@.'
'     .@@@o@@@@@o@@.   .'
'    @@o@@@@@@@@@@o@@@'
'     ~@@@o@@@@@@@o@@~'
'  ,    ~~@@@@\|/@@@~~  .'
'     .         |         ,'
'   ,          /|\    .'
'           ___|___'
'      S A K U R A'
'        NetScope'
)
TREE_SMALL=(
'  .@@@@@.  '
' @@o@@@o@@ '
'  ~@\|/@~  '
'    \|/    '
'     |     '
'  Sakura   '
)

colorize_art() { # line -> ART
    local line=$1 out="" c i
    if [[ $line == *"S A K U R A"* || $line == *Sakura* ]]; then ART="${BOLD}${PINK}${line}${RESET}"; return; fi
    if [[ $line == *NetScope* ]]; then ART="${ROSE}${line}${RESET}"; return; fi
    for (( i = 0; i < ${#line}; i++ )); do
        c=${line:i:1}
        case $c in
            '@') out+="${PINK}@" ;;
            'o') out+="${ROSE}o" ;;
            '.'|',') out+="${PINK}${c}" ;;
            '~') out+="${ROSE}~" ;;
            '|'|'/'|'\'|'_') out+="${BROWN}${c}" ;;
            *) out+="$c" ;;
        esac
    done
    ART="${out}${RESET}"
}

print_tree() {
    local l
    printf '\n'
    for l in "${TREE_BIG[@]}"; do colorize_art "$l"; printf '  %s\n' "$ART"; done
    printf '\n'
}

internet_state() { # -> INET_LABEL INET_STATE
    cat_summary 0; local ge=$S_EL gr=$S_RE
    cat_summary 1; local ie=$S_EL ir=$S_RE
    if (( ! ENV_VALID && CYCLES == 0 )); then INET_LABEL=UNKNOWN; INET_STATE=unk; return; fi
    if [[ $E_ROUTE == no ]]; then INET_LABEL=DISCONNECTED; INET_STATE=bad; return; fi
    if (( gr > 0 )); then INET_LABEL=CONNECTED; INET_STATE=ok
    elif (( ir > 0 )); then INET_LABEL="LOCAL ONLY"; INET_STATE=warn
    elif (( ge + ie == 0 )); then INET_LABEL=UNKNOWN; INET_STATE=unk
    else INET_LABEL=DISCONNECTED; INET_STATE=bad; fi
}

# privacy helpers: hide proxy / resolvers, shorten home paths
pv() { if (( PRIVACY )); then printf 'hidden (privacy mode)'; else printf '%s' "$1"; fi; }
hp() { local t='~'; if (( PRIVACY )); then printf '%s' "${1/#$HOME/$t}"; else printf '%s' "$1"; fi; }

# Sakura grove for privacy mode (deterministic, so it never changes between frames)
declare -A FOREST_CACHE_DATA=()
FOREST_CACHE_KEYS=()
FOREST_CACHE_LIMIT=8

FT_L=(
'   .@@@@@.   '
' .@@o@@@o@@. '
'@@@o@@@@@o@@@'
' ~@@o@@@o@@~ '
'    ~\|/~    '
'      |      '
'    _/|\_    '
)
FT_M=(
' .@@@@@. '
'@@o@@@o@@'
' ~@\|/@~ '
'    |    '
'   _|_   '
)
FT_S=(
'.@@@.'
'~@|@~'
'  |  '
)

build_forest() { # inner_width -> FOREST; bounded, multi-key cache avoids rebuilding each inactive panel every frame
    local W=$1 H=$FOREST_H TARGET_W=$1 TARGET_H=$FOREST_H x y k i r c ch cl rows_n tw tx y0 th cx spec size pct line cur code cache_key cached
    (( W < 1 )) && W=1
    (( H < 1 )) && H=1
    # Avoid unbounded Bash cell arrays on unusually large terminals.
    # Normal layouts are untouched; huge canvases use a safe maximum working area.
    (( W > 320 )) && W=320
    (( H > 64 )) && H=64
    while (( W * H > 20000 )); do
        if (( W >= H && W > 80 )); then W=$(( (W + 1) / 2 )); else H=$(( (H + 1) / 2 )); fi
    done
    cache_key="${TARGET_W}:${TARGET_H}:${UI_ASCII}:${THEME}:${APPEARANCE}"
    if [[ -n ${FOREST_CACHE_DATA[$cache_key]+x} ]]; then
        mapfile -t FOREST <<< "${FOREST_CACHE_DATA[$cache_key]}"
        FOREST_CACHE_KEY=$cache_key
        return 0
    fi
    local -a CH=() CL=() occ=() rows=()
    local -a PET=('.' ',' '*' 'o' '~')
    for (( i = 0; i < W * H; i++ )); do CH[i]=' '; CL[i]=' '; done
    # petals in the air and on the ground
    for (( y = 0; y < H; y++ )); do
        for (( x = 0; x < W; x++ )); do
            i=$(( y * W + x ))
            if (( y == H - 1 )); then
                k=$(( ((x * 1103515245 + 12345) >> 8) % 13 ))
                if (( k < 9 )); then CH[i]=${PET[(((x * 1664525 + 1013904223) >> 11) % 5)]}; (( (x + k) % 2 )) && CL[i]=p || CL[i]=r; fi
            elif (( y == H - 2 )); then
                if (( (((x + 7) * 1103515245 + 12345) >> 9) % 11 < 2 )); then CH[i]=${PET[(((x + 3) * 1664525 + 1013904223) >> 12) % 5]}; (( x % 2 )) && CL[i]=p || CL[i]=r; fi
            elif (( (((x * 31 + y * 17 + 5) * 1103515245 + 12345) >> 10) % 29 == 0 )); then
                CH[i]='.'; (( y % 2 )) && CL[i]=p || CL[i]=r
            fi
        done
    done
    for (( x = 0; x < W; x++ )); do occ[x]=0; done
    # trees of different sizes (largest first, skipped when they would overlap)
    for spec in L:8 L:93 M:25 M:75 S:17 S:34 S:44 S:57 S:66 S:84 M:50; do
        size=${spec%%:*}; pct=${spec##*:}
        case $size in
            L) rows=("${FT_L[@]}") ;;
            M) rows=("${FT_M[@]}") ;;
            *) rows=("${FT_S[@]}") ;;
        esac
        th=${#rows[@]}; tw=${#rows[0]}
        cx=$(( W * pct / 100 )); tx=$(( cx - tw / 2 ))
        (( tx < 0 || tx + tw > W )) && continue
        k=0
        for (( x = tx - 1; x <= tx + tw; x++ )); do (( x >= 0 && x < W && occ[x] )) && k=1; done
        (( k )) && continue
        for (( x = tx; x < tx + tw; x++ )); do occ[x]=1; done
        y0=$(( H - 1 - th ))
        for (( r = 0; r < th; r++ )); do
            for (( c = 0; c < tw; c++ )); do
                ch=${rows[r]:c:1}
                [[ $ch == ' ' ]] && continue
                case $ch in
                    '@'|'.'|',') cl=p ;;
                    'o'|'~') cl=r ;;
                    *) cl=b ;;
                esac
                i=$(( (y0 + r) * W + tx + c )); CH[i]=$ch; CL[i]=$cl
            done
        done
    done
    FOREST=()
    for (( y = 0; y < H; y++ )); do
        line=""; cur=' '
        for (( x = 0; x < W; x++ )); do
            i=$(( y * W + x )); c=${CL[i]}
            if [[ $c != "$cur" ]]; then
                case $c in
                    p) code=$PINK ;; r) code=$ROSE ;; b) code=$BROWN ;; t) code="${BOLD}${PINK}" ;; *) code="" ;;
                esac
                line+="${RESET}${code}"; cur=$c
            fi
            line+=${CH[i]}
        done
        FOREST+=("${line}${RESET}")
    done
    # If the terminal is wider/taller than the bounded drawing canvas, pad safely.
    if (( TARGET_W > W )); then
        local padleft=$(( (TARGET_W - W) / 2 )) padded
        for (( i=0; i<${#FOREST[@]}; i++ )); do
            printf -v padded '%*s%s' "$padleft" '' "${FOREST[i]}"
            FOREST[i]=$padded
        done
    fi
    if (( TARGET_H > H )); then
        local top_pad=$(( (TARGET_H - H) / 2 )) bottom_pad
        bottom_pad=$(( TARGET_H - H - top_pad ))
        local -a padded_rows=()
        for (( i=0; i<top_pad; i++ )); do padded_rows+=(""); done
        padded_rows+=("${FOREST[@]}")
        for (( i=0; i<bottom_pad; i++ )); do padded_rows+=(""); done
        FOREST=("${padded_rows[@]}")
    fi
    # Keep a small LRU-like cache. The single-key cache caused each panel to
    # rebuild its grove on every frame because panels have different dimensions.
    FOREST_CACHE_DATA[$cache_key]=$(printf '%s\n' "${FOREST[@]}")
    FOREST_CACHE_KEYS+=("$cache_key")
    if (( ${#FOREST_CACHE_KEYS[@]} > FOREST_CACHE_LIMIT )); then
        local evict=${FOREST_CACHE_KEYS[0]}
        unset "FOREST_CACHE_DATA[$evict]"
        FOREST_CACHE_KEYS=("${FOREST_CACHE_KEYS[@]:1}")
    fi
    FOREST_CACHE_KEY=$cache_key
}

MAIN_W=80; MAIN_MINROWS=0; HINT_BESIDE=0
build_main() {
    if (( PRIVACY )); then
        local w=$MAIN_W inner=$(( MAIN_W - 4 )) y
        FOREST_H=8; (( HINT_BESIDE )) && FOREST_H=${#HINT_ROWS[@]}
        [[ $FOREST_W == "$inner:$FOREST_H" ]] || { build_forest "$inner"; FOREST_W="$inner:$FOREST_H"; }
        MAIN=()
        box_top "$w" "${G_BLOSSOM} Sakura NetScope ${G_DOT} Privacy Mode" "$PINK"; MAIN+=("$BOX")
        for (( y = 0; y < FOREST_H; y++ )); do box_row "$w" "${FOREST[y]}" "$PINK"; MAIN+=("$BOX"); done
        box_bottom "$w" "" "$PINK"; MAIN+=("$BOX")
        return
    fi
    build_main_normal
}

format_net_rate() { # bytes/sec -> MB/s (Mbps); decimal network units
    local bytes=${1:-0} mb_whole mb_frac mbps_whole mbps_frac
    [[ $bytes =~ ^[0-9]+$ ]] || bytes=0
    mb_whole=$(( bytes / 1000000 )); mb_frac=$(( (bytes % 1000000) / 10000 ))
    mbps_whole=$(( bytes * 8 / 1000000 )); mbps_frac=$(( (bytes * 8 % 1000000) / 10000 ))
    printf '%d.%02d MB/s (%d.%02d Mbps)' "$mb_whole" "$mb_frac" "$mbps_whole" "$mbps_frac"
}

build_main_normal() {
    local w=$MAIN_W inner=$(( MAIN_W - 4 ))
    local -a L=() R=()
    local lw rw gap=3 treew=0 ts=-1 k rows i v st
    local -a TREEL=()

    internet_state
    kv "$INET_STATE" "Internet:" "$INET_LABEL"; L+=("$KV")
    if (( ENV_VALID )); then
        [[ -n $E_TYPE && $E_TYPE != UNKNOWN ]] && st=ok || st=unk
        kv "$st" "Network:" "${E_TYPE:-UNKNOWN}"; L+=("$KV")
        if [[ $E_TYPE == Wi-Fi ]]; then
            [[ $E_SSID != "N/A" ]] && st=ok || st=unk
            kv "$st" "SSID:" "${E_SSID:-N/A}"
        else kv unk "SSID:" "N/A"; fi
        L+=("$KV")
        if [[ -n $E_PHYS ]]; then kv info "Interface:" "$E_PHYS"; else kv unk "Interface:" "UNKNOWN"; fi; L+=("$KV")
        if [[ -n $E_IP ]]; then kv info "Local IP:" "$E_IP"; else kv unk "Local IP:" "UNKNOWN"; fi; L+=("$KV")
        case $E_GWSTATE in
            reply)   kv ok "Gateway:" "$E_GW (reply ${E_GWRTT}ms)" ;;
            noreply) kv warn "Gateway:" "$E_GW (no ICMP reply)" ;;
            onlink)  kv ok "Gateway:" "on-link route" ;;
            *)       if [[ $E_ROUTE == no ]]; then kv bad "Gateway:" "no default route"
                     elif [[ -n $E_GW ]]; then kv info "Gateway:" "$E_GW"
                     else kv unk "Gateway:" "UNKNOWN"; fi ;;
        esac
        L+=("$KV")
    else
        for v in "Network:" "SSID:" "Interface:" "Local IP:" "Gateway:"; do kv unk "$v" "measuring..."; L+=("$KV"); done
    fi
    format_ip_location "$IP_SYSTEM_IP" "$IP_SYSTEM_LOC"
    [[ -n $IP_SYSTEM_IP ]] || { (( IP_INFO_LOADED )) && IP_DISPLAY="UNKNOWN" || IP_DISPLAY="checking..."; }
    kv info "Public IP:" "$IP_DISPLAY"; L+=("$KV")
    format_ip_location "$IP_REAL_IP" "$IP_REAL_LOC"
    [[ -n $IP_REAL_IP ]] || { (( IP_INFO_LOADED )) && IP_DISPLAY="UNKNOWN" || IP_DISPLAY="checking..."; }
    kv info "Direct IP:" "$IP_DISPLAY"; L+=("$KV")
    if [[ -n $PROXY_URL && $PROXY_TYPE != none ]]; then
        if [[ $PROXY_EP == invalid ]]; then
            kv warn "Proxy IP:" "invalid proxy settings"
        else
            format_ip_location "$IP_PROXY_IP" "$IP_PROXY_LOC"
            [[ -n $IP_PROXY_IP ]] || IP_DISPLAY="checking..."
            kv info "Proxy IP:" "$IP_DISPLAY"
        fi
    else
        kv unk "Proxy IP:" "not configured"
    fi
    L+=("$KV")

    if (( E_RATE_VALID )); then
        kv ok "Download:" "$(format_net_rate "$E_DOWNLOAD_BPS")"; R+=("$KV")
        kv ok "Upload:" "$(format_net_rate "$E_UPLOAD_BPS")"; R+=("$KV")
    elif [[ -n $E_EGRESS ]]; then
        kv unk "Download:" "sampling link rate..."; R+=("$KV")
        kv unk "Upload:" "sampling link rate..."; R+=("$KV")
    else
        kv unk "Download:" "N/A"; R+=("$KV")
        kv unk "Upload:" "N/A"; R+=("$KV")
    fi

    # Desktop system proxy is independent from NetScope's own probe proxy.
    case $SYS_PROXY_STATE in
        active)   kv ok "System proxy:" "$SYS_PROXY_SOURCE" ;;
        inactive) kv unk "System proxy:" "$SYS_PROXY_SOURCE (off)" ;;
        *)        kv unk "System proxy:" "$SYS_PROXY_SOURCE" ;;
    esac
    R+=("$KV")
    local sysurl="$SYS_PROXY_URL"
    (( PRIVACY )) && sysurl="hidden (privacy mode)"
    kv info "System endpoint:" "$sysurl"; R+=("$KV")
    if [[ -z $PROXY_EP ]]; then kv unk "NetScope proxy:" "not configured"
    elif [[ $E_PROXY == ok ]]; then kv ok "NetScope proxy:" "reachable"
    elif [[ $E_PROXY == fail ]]; then kv bad "NetScope proxy:" "UNREACHABLE"
    else kv unk "NetScope proxy:" "UNKNOWN"; fi
    R+=("$KV")
    if [[ -n $PROXY_EP ]]; then kv info "Endpoint:" "$(pv "$PROXY_EP")"; else kv unk "Endpoint:" "N/A"; fi; R+=("$KV")
    if (( NETSCOPE_USE_PROXY )); then kv ok "Use proxy for tests:" "ON"
    else kv info "Use proxy for tests:" "OFF"; fi
    R+=("$KV")
    case $E_TUNSTATE in
        routing) kv ok "VPN/Tunnel:" "ACTIVE (${E_VPN_NAME:-$E_TUN})" ;;
        idle)    kv warn "VPN/Tunnel:" "UP (${E_VPN_NAME:-$E_TUN}, not default route)" ;;
        none)    kv unk "VPN/Tunnel:" "NONE detected" ;;
        *)       kv unk "VPN/Tunnel:" "UNKNOWN" ;;
    esac
    R+=("$KV")
    if [[ -n $E_TUN ]]; then kv info "Tunnel IF:" "$(pv "$E_TUN")"; else kv unk "Tunnel IF:" "N/A"; fi; R+=("$KV")
    case $E_DNS in
        ok)   kv ok "DNS:" "working (${E_DNSMS}ms)" ;;
        fail) kv bad "DNS:" "FAILING" ;;
        *)    kv unk "DNS:" "UNKNOWN / cached" ;;
    esac
    R+=("$KV")
    local monitor_state update_state title
    if (( PAUSED )); then monitor_state="${YELLOW}PAUSED${RESET}"
    else monitor_state="${GREEN}ACTIVE${RESET}"; fi
    if [[ -n $LAST_UPDATE ]]; then update_state="UPDATED $LAST_UPDATE"; else update_state="NOT UPDATED YET"; fi
    title="${G_BLOSSOM} Sakura NetScope ${GRAY}${G_DOT}${RESET} ${monitor_state} ${GRAY}${G_DOT}${RESET} EVERY ${INTERVAL} SEC ${GRAY}${G_DOT}${RESET} ${CYAN}${update_state}${RESET}"
    vlen "$title"
    if (( VL > w - 5 )); then
        title="${G_BLOSSOM} Sakura NetScope ${GRAY}${G_DOT}${RESET} ${monitor_state} ${GRAY}${G_DOT}${RESET} ${INTERVAL}s ${GRAY}${G_DOT}${RESET} ${CYAN}${update_state#UPDATED }${RESET}"
        vlen "$title"
    fi
    if (( VL > w - 5 )); then
        title="${G_BLOSSOM} Sakura NetScope ${GRAY}${G_DOT}${RESET} ${monitor_state}"
    fi

    MAIN=()
    box_top "$w" "$title" "$PINK"; MAIN+=("$BOX")

    local hdrL="${BOLD}${PINK}CONNECTION${RESET}" hdrR="${BOLD}${PINK}ROUTING & SETTINGS${RESET}"
    if (( MAIN_W >= 76 )); then
        if   (( MAIN_W >= 116 )); then TREEL=("${TREE_BIG[@]}");   treew=26; ts=-1
        elif (( MAIN_W >= 96 ));  then TREEL=("${TREE_SMALL[@]}"); treew=11; ts=0
        fi
        if (( treew )); then lw=$(( (inner - treew - 2 * gap) / 2 )); rw=$(( inner - treew - 2 * gap - lw ))
        else lw=$(( (inner - gap) / 2 )); rw=$(( inner - gap - lw )); fi
        rows=${#L[@]}; (( ${#R[@]} > rows )) && rows=${#R[@]}
        (( treew && ${#TREEL[@]} + ts > rows )) && rows=$(( ${#TREEL[@]} + ts ))
        (( rows < MAIN_MINROWS )) && rows=$MAIN_MINROWS
        local sp l r tr
        printf -v sp '%*s' "$gap" ''
        for (( i = -1; i < rows; i++ )); do
            if (( i < 0 )); then l=$hdrL; r=$hdrR; else l=${L[i]:-}; r=${R[i]:-}; fi
            padr "$l" "$lw"; l=$PADDED
            padr "$r" "$rw"; r=$PADDED
            tr=""
            if (( treew )); then
                k=$(( i - ts ))
                if (( k >= 0 && k < ${#TREEL[@]} )); then colorize_art "${TREEL[k]}"; tr="${sp}${ART}"
                else printf -v tr '%*s' $(( treew + gap )) ''; fi
            fi
            box_row "$w" "${l}${sp}${r}${tr}" "$PINK"; MAIN+=("$BOX")
        done
    else
        box_row "$w" "$hdrL" "$PINK"; MAIN+=("$BOX")
        for v in "${L[@]}"; do box_row "$w" "$v" "$PINK"; MAIN+=("$BOX"); done
        box_row "$w" "$hdrR" "$PINK"; MAIN+=("$BOX")
        for v in "${R[@]}"; do box_row "$w" "$v" "$PINK"; MAIN+=("$BOX"); done
    fi
    box_bottom "$w" "" "$PINK"; MAIN+=("$BOX")
}

# progress bar: width pct colour -> BARSTR   (pct < 0 = unknown)
make_bar() {
    local w=$1 p=$2 col=$3 n f e
    (( w < 3 )) && w=3
    if (( p < 0 )); then n=0; col=$GRAY; else n=$(( (p * w + 50) / 100 )); fi
    (( n > w )) && n=$w
    printf -v f '%*s' "$n" ''; f=${f// /$BAR_FULL}
    printf -v e '%*s' $(( w - n )) ''; e=${e// /$BAR_EMPTY}
    BARSTR="${GRAY}[${col}${f}${GRAY}${e}]${RESET}"
}

pct_text() { if (( $1 >= 0 )); then printf -v PCTT '%3d%%' "$1"; else PCTT=' N/A'; fi; }

# "── SITES ──" separator line (result in SEPLINE)
make_sep() { # inner panel-category
    local c=$2 state lab
    state=$(scan_section_label "$c" 1)
    lab=" SITES ${G_DOT} ${state} "
    hline $(( $1 - 2 - ${#lab} ))
    SEPLINE="${GRAY}${B_H}${B_H}${RESET}${BOLD}${PINK}${lab}${RESET}${GRAY}${HL}${RESET}"
}

# does a separator go before provider row r, when the window starts at off?
sep_before() { # r off   (uses ss from build_panel)
    (( ss >= 0 )) || return 1
    (( $1 == ss )) && return 0
    (( $1 == $2 && $2 > ss )) && return 0
    return 1
}

# how many providers fit when the window starts at off (sets WV)
calc_window() { # off   (uses n ss unit budget from build_panel)
    local off=$1 r used=0 cost
    WV=0
    for (( r = off; r < n; r++ )); do
        cost=$unit
        sep_before "$r" "$off" && cost=$(( cost + 1 ))
        (( used + cost > budget )) && break
        used=$(( used + cost )); WV=$(( WV + 1 ))
    done
    (( WV < 1 )) && WV=1
    (( WV > n )) && WV=n
}

# one provider as 2 lines (full) or 1 line (compact)
provider_rows() { # idx inner nw mode selected focused  -> PROWS array
    local i=$1 inner=$2 nw=$3 mode=$4 sel=$5 foc=$6
    local mark=" " scol rtt name state need via nm metric_label="RTT" metric_value="-" mirror_metric=0
    prov_metrics "$i"
    if ! provider_scan_enabled "$i"; then
        M_STATE=INACTIVE; M_PCT=0; M_LASTOK=-1
    fi
    clr_for "$M_STATE"; scol=$CLR
    if [[ ${P_CAT[$i]} == 2 || ${P_CAT[$i]} == 3 ]]; then
        # Mirror timing is a web request round-trip (HTTPS with HTTP fallback),
        # not ICMP ping; label it honestly.
        mirror_metric=1
        metric_label="WEB"
        [[ ${P_HMS[$i]} =~ ^[0-9]+$ ]] && metric_value=${P_HMS[$i]}
    else
        [[ ${P_LASTRTT[$i]} =~ ^[0-9]+$ ]] && metric_value=${P_LASTRTT[$i]}
        (( NETSCOPE_USE_PROXY )) && metric_label="PRX"
    fi
    if (( sel && ! NOSEL )); then
        if (( foc )); then mark="${ROSE}${G_MARK}${RESET}"; else mark="${GRAY}${G_MARK}${RESET}"; fi
    fi
    printf -v name '%-*s' "$nw" "${P_NAME[$i]}"
    if (( sel && ! NOSEL )) && [[ -n $REV ]]; then          # big, solid selection bar
        local hc=$GRAY; (( foc )) && hc=$ROSE
        # Light appearances use the darker, contrast-resolved primary for selection text.
        [[ $APPEARANCE == light ]] && hc=$PINK
        mark=""; name="${REV}${BOLD}${hc}${G_MARK}${name}${RESET}"
    fi
    if [[ $M_STATE == INACTIVE ]]; then state='----------' ; else printf -v state '%-10s' "$M_STATE"; fi
    PROWS=()
    local bar_pct=$M_PCT
    if [[ $M_STATE == INACTIVE ]]; then
        rtt='none'
        pct_text -1
        bar_pct=-1
        scol=$GRAY
    else
        pct_text "$M_PCT"
    fi
    if [[ $mode == full ]]; then
        if [[ $M_STATE != INACTIVE ]]; then
            if (( mirror_metric )); then
                if [[ $metric_value =~ ^[0-9]+$ ]]; then printf -v rtt 'WEB: %4sms' "$metric_value"; else rtt='WEB:   --  '; fi
            elif [[ $metric_value =~ ^[0-9]+$ ]]; then
                printf -v rtt '%s: %4sms' "$metric_label" "$metric_value"
            else
                printf -v rtt '%s:   --  ' "$metric_label"
            fi
        fi
        via=""
        # Mirror rows use the same one-line layout as GLOBAL/INSIDE. Keep the
        # web-time field fixed-width so 3/4/5 digit timings never resize the bar.
        if (( mirror_metric )); then
            if [[ $metric_value =~ ^[0-9]+$ ]]; then
                if (( metric_value > 99999 )); then rtt=' 99999+'
                else printf -v rtt '%7s' "${metric_value}ms"; fi
            else rtt='     --'; fi
            make_bar $(( inner - (1 + nw + 1 + 10 + 1 + 7 + 1 + 1 + 4) - 2 )) "$bar_pct" "$scol"
            if [[ $M_STATE == INACTIVE ]]; then
                PROWS+=("${mark}${name} ${state} ${CYAN}${rtt}${RESET} ${BARSTR} ${scol}${PCTT}${RESET}")
            else
                PROWS+=("${mark}${name} ${scol}${state}${RESET} ${CYAN}${rtt}${RESET} ${BARSTR} ${scol}${PCTT}${RESET}")
            fi
        else
            need=$(( 1 + nw + 2 + 10 + 2 + 13 ))
            if [[ $M_STATE != INACTIVE ]] && (( inner >= need + 7 )); then
                via="  ${GRAY}[${P_VIA[$i]}]${RESET}"
            fi
            if (( inner < need )) && [[ $M_STATE != INACTIVE ]]; then
                if [[ $metric_value =~ ^[0-9]+$ ]]; then printf -v rtt '%4sms' "$metric_value"
                else rtt='   -- '; fi
            fi
            if [[ $M_STATE == INACTIVE ]]; then PROWS+=("${mark}${name}  ${state}  ${CYAN}${rtt}${RESET}${via}")
            else PROWS+=("${mark}${name}  ${scol}${state}${RESET}  ${CYAN}${rtt}${RESET}${via}"); fi
            make_bar $(( inner - 2 - 1 - 4 - 2 )) "$bar_pct" "$scol"
            PROWS+=("  ${BARSTR} ${scol}${PCTT}${RESET}")
        fi
    else
        if [[ $M_STATE != INACTIVE ]]; then
            if [[ $metric_value =~ ^[0-9]+$ ]]; then
                if (( mirror_metric )); then printf -v rtt '%7s' "${metric_value}ms"
                else printf -v rtt '%4sms' "$metric_value"; fi
            else
                if (( mirror_metric )); then printf -v rtt '%7s' '--'; else rtt='   -- '; fi
            fi
        fi
        # Mirror timing always occupies exactly seven terminal columns. The
        # value may be 3, 4, or 5 digits, but the progress bar start never moves.
        local metric_width=6
        (( mirror_metric )) && metric_width=7
        make_bar $(( inner - (1 + nw + 1 + 10 + 1 + metric_width + 1 + 1 + 4) - 2 )) "$bar_pct" "$scol"
        if [[ $M_STATE == INACTIVE ]]; then PROWS+=("${mark}${name} ${state} ${CYAN}${rtt}${RESET} ${BARSTR} ${scol}${PCTT}${RESET}")
        else PROWS+=("${mark}${name} ${scol}${state}${RESET} ${CYAN}${rtt}${RESET} ${BARSTR} ${scol}${PCTT}${RESET}"); fi
    fi
}

PRIVACY=0; FOREST_W=-1; FOREST_H=8; FOREST=(); FOREST_CACHE_KEY=""
privacy_toggle() {
    PRIVACY=$(( 1 - PRIVACY ))
    if (( PRIVACY )); then STATUS_MSG="${GREEN}privacy mode ON${RESET}"
    else STATUS_MSG="${CYAN}privacy mode off${RESET}"; fi
    MSG_UNTIL=$(( SECONDS + 3 ))
}
FORCE_REDRAW=0
NOSEL=0
TITLES=(GLOBAL INSIDE)
SEL=(0 0)
SCR=(0 0)
FOCUS=0

# build_panel cat outer_w H mode -> PANEL array of boxed lines
build_panel() {
    local c=$1 w=$2 H=$3 mode=$4 inner=$(( $2 - 4 ))
    local bc=$PINK list i n=0 nw=4 hrows vis off sel lines=0 r rt ss unit budget
    local -a idx=() body=()
    (( c == FOCUS )) && bc="${BOLD}${PINK}"
    [[ $c == 0 ]] && list=$LIST0 || list=$LIST1
    for i in $list; do
        idx+=("$i"); n=$((n + 1))
        (( ${#P_NAME[$i]} > nw )) && nw=${#P_NAME[$i]}
    done
    (( nw > 20 )) && nw=20
    cat_summary "$c"

    PANEL=()

    # --- summary: connection state in the frame, six metrics in a tidy 3x2 grid ---
    local st ql s1 s2 bw half third left right tail
    local sum_status sum_quality sum_reach sum_reach_pct sum_mean sum_med sum_loss
    clr_for "$S_STATUS"
    sum_status="${CLR}${S_STATUS}${PINK}"
    local panel_title="${TITLES[c]} ${G_DOT} ${sum_status}"
    box_top "$w" "$panel_title" "$bc"; PANEL=("$BOX")
    third=$(( (inner - 6) / 3 )); (( third < 1 )) && third=1
    local c3=$(( inner - 2*third - 6 )) qlabel='Quality:' rlabel='Reachable:' plabel='Reachability:' mlabel='Mean ping:' medlabel='Median:' llabel='Packet loss:'
    if (( NETSCOPE_USE_PROXY )); then mlabel='Mean RTT:'; llabel='Probe loss:'; fi
    # Keep the requested full labels when the panel is wide; compact them rather
    # than clipping values when both panels share a narrower terminal.
    if (( third < 16 )); then rlabel='Reach:'; plabel='Reach %:'; mlabel='Mean:'; llabel='Loss:'; fi
    clr_for "$S_QUAL"; sum_quality="${CYAN}${qlabel}${RESET} ${CLR}${S_QUAL}${RESET}"
    if (( S_EL > 0 )); then
        sum_reach="${CYAN}${rlabel}${RESET} ${S_RE}/${S_EL}"
        sum_reach_pct="${CYAN}${plabel}${RESET} ${S_PCT}%"
    else
        sum_reach="${CYAN}${rlabel}${RESET} -/-"
        sum_reach_pct="${GRAY}${plabel} N/A${RESET}"
    fi
    sum_mean="${CYAN}${mlabel}${RESET} ${S_MEAN}"; [[ $S_MEAN != "N/A" ]] && sum_mean+="ms"
    sum_med="${CYAN}${medlabel}${RESET} ${S_MED}"; [[ $S_MED != "N/A" ]] && sum_med+="ms"
    sum_loss="${CYAN}${llabel}${RESET} ${S_LOSS}"; [[ $S_LOSS != "N/A" ]] && sum_loss+="%"
    padr "$sum_quality" "$third"; left=$PADDED
    padr "$sum_reach" "$third"; right=$PADDED
    padr "$sum_reach_pct" "$c3"; tail=$PADDED
    box_row "$w" "${left}${GRAY} ${B_V} ${RESET}${right}${GRAY} ${B_V} ${RESET}${tail}" "$bc"; PANEL+=("$BOX")
    padr "$sum_mean" "$third"; left=$PADDED
    padr "$sum_med" "$third"; right=$PADDED
    padr "$sum_loss" "$c3"; tail=$PADDED
    box_row "$w" "${left}${GRAY} ${B_V} ${RESET}${right}${GRAY} ${B_V} ${RESET}${tail}" "$bc"; PANEL+=("$BOX")
    bw=$(( inner - 7 ))
    if (( S_PCT >= 0 )); then clr_for "$S_STATUS"; make_bar "$bw" "$S_PCT" "$CLR"; pct_text "$S_PCT"
    else make_bar "$bw" -1 "$GRAY"; PCTT=' N/A'; fi
    box_row "$w" "${BARSTR} ${CLR:-$GRAY}${PCTT}${RESET}" "$bc"; PANEL+=("$BOX")
    # --- providers + sites ---
    # Keep normal rows for inactive sections: status is grey, RTT says none, bars are empty.
    hrows=$(( H - 7 )); (( hrows < 2 )) && hrows=2
    ss=${SITE_START[c]}
    sel=${SEL[c]}; (( sel >= n )) && sel=$(( n - 1 )); (( sel < 0 )) && sel=0; SEL[c]=$sel
    if [[ $mode == full ]]; then unit=2; budget=100000; else unit=1; budget=$hrows; fi
    off=${SCR[c]}; (( off >= n )) && off=0
    (( sel < off )) && off=$sel
    calc_window "$off"
    while (( sel >= off + WV && off < n - 1 )); do off=$(( off + 1 )); calc_window "$off"; done
    while (( off > 0 )); do                       # use spare room: pull the window back
        calc_window $(( off - 1 ))
        if (( off - 1 + WV >= n )); then off=$(( off - 1 )); else break; fi
    done
    calc_window "$off"
    vis=$WV; SCR[c]=$off
    local rtxt=""
    if (( vis < n )); then
        rtxt="$((off + 1))-$((off + vis))/${n}"
        (( off > 0 )) && rtxt="${G_UP} ${rtxt}"
        (( off + vis < n )) && rtxt="${rtxt} ${G_DN}"
    fi
    local provider_state provider_title
    provider_state=$(scan_section_label "$c" 0)
    if [[ $provider_state == INACTIVE ]]; then provider_title="PROVIDERS ${G_DOT} INACTIVE"; else provider_title="PROVIDERS ${G_DOT} ACTIVE"; fi
    box_mid "$w" "$provider_title" "$bc" "$rtxt"; PANEL+=("$BOX")
    for (( r = off; r < off + vis; r++ )); do
        if sep_before "$r" "$off"; then
            make_sep "$inner" "$c"; box_row "$w" "$SEPLINE" "$bc"; body+=("$BOX"); lines=$((lines + 1))
        fi
        provider_rows "${idx[r]}" "$inner" "$nw" "$mode" $(( r == sel && c == FOCUS )) $(( c == FOCUS ))
        for rt in "${PROWS[@]}"; do
            box_row "$w" "$rt" "$bc"; body+=("$BOX"); lines=$((lines + 1))
        done
    done
    PANEL+=("${body[@]}")
    while (( ${#PANEL[@]} < H - 1 )); do box_row "$w" "" "$bc"; PANEL+=("$BOX"); done
    (( ${#PANEL[@]} > H - 1 )) && PANEL=("${PANEL[@]:0:H-1}")
    box_bottom "$w" "" "$bc"; PANEL+=("$BOX")
}

STATUS_MSG=""; MSG_UNTIL=0

# Dashboard key table: display key/description pairs followed by match-token/action pairs.
# Both the Hints box and on_key() read this one table so labels and handlers cannot drift.
HINT_ROWS=(
"# NAVIGATION"
"q|quit|Tab|switch panel|q,Q|QUIT|TAB,LEFT,RIGHT|FOCUS"
"Up/Dn|select item|Enter|item details|UP,DOWN|SELECT|ENTER|DETAILS"
"# MONITORING"
"Space|pause/resume|+/-|interval|SPACE|PAUSE|+,=,-,_|INTERVAL"
"w|speed test|p|privacy mode|w,W|SPEEDTEST|p,P|PRIVACY"
"# NETWORK TOOLS"
"h|SSH|v|traffic watch|h,H|SSH|v,V|TRAFFIC_WATCH"
"t|test mirrors|d|diagnostics|t,T|MIRRORS|d,D|DIAGNOSTICS"
"# THEME & SETTINGS"
"s|settings|@theme||s,S|SETTINGS||"
)
HINT_ROWS_DEFAULT=("${HINT_ROWS[@]}")

key_matches() { # pressed_key comma-separated-match-list
    local pressed=${1,,} candidate
    local -a candidates=()
    IFS=',' read -ra candidates <<< "$2"
    for candidate in "${candidates[@]}"; do
        [[ $pressed == "${candidate,,}" ]] && return 0
    done
    return 1
}

key_action_for() { # KEY -> KEY_ACTION (dashboard table is the single source of truth)
    local e k1 d1 k2 d2 match1 action1 match2 action2
    KEY_ACTION=""
    for e in "${HINT_ROWS_DEFAULT[@]}"; do
        [[ $e == \#* ]] && continue
        IFS='|' read -r k1 d1 k2 d2 match1 action1 match2 action2 <<< "$e"
        if [[ -n $match1 ]] && key_matches "$1" "$match1"; then KEY_ACTION=$action1; return 0; fi
        if [[ -n $match2 ]] && key_matches "$1" "$match2"; then KEY_ACTION=$action2; return 0; fi
    done
    return 1
}

hint_separator() { # inner_width title -> HINT_SEP; title aligned right
    local inner=$1 title="$2" remain lhs
    remain=$(( inner - ${#title} - 1 )); (( remain < 0 )) && remain=0
    hline "$remain"; lhs=$HL
    HINT_SEP="${GRAY}${lhs}${RESET}${BOLD}${PINK} ${title}${RESET}"
}

build_hints() { # outer_w total_height -> HINTS
    local w=$1 h=$2 e k1 d1 k2 d2 row keycolor1 keycolor2 left right inner cw
    inner=$(( w - 4 )); cw=$(( (inner - 3) / 2 ))
    HINTS=()
    HINT_ROWS=("${HINT_ROWS_DEFAULT[@]}")
    box_top "$w" "Hints" "$PINK"; HINTS+=("$BOX")
    for e in "${HINT_ROWS[@]}"; do
        (( ${#HINTS[@]} >= h - 1 )) && break
        if [[ $e == \#* ]]; then
            hint_separator "$inner" "${e#\#}"
            box_row "$w" "$HINT_SEP" "$PINK"; HINTS+=("$BOX")
            continue
        fi
        IFS='|' read -r k1 d1 k2 d2 match1 action1 match2 action2 <<< "$e"
        keycolor1="${BOLD}${PINK}"; keycolor2="${BOLD}${PINK}"
        [[ $k1 == p ]] && { if (( PRIVACY )); then keycolor1="${BOLD}${PINK}"; else keycolor1="${BOLD}${ROSE}"; fi; }
        [[ $k2 == p ]] && { if (( PRIVACY )); then keycolor2="${BOLD}${PINK}"; else keycolor2="${BOLD}${ROSE}"; fi; }
        printf -v left '%s%-5s%s %s%s%s' "$keycolor1" "$k1" "$RESET" "$ROSE" "$d1" "$RESET"
        if [[ $k2 == @theme ]]; then
            # Show a compact theme carousel; the active name is always live.
            right="${BOLD}${PINK}<${RESET} ${ROSE}$(theme_name "$THEME") ${BOLD}${PINK}>${RESET}"
        elif [[ -n $k2 ]]; then
            printf -v right '%s%-5s%s %s%s%s' "$keycolor2" "$k2" "$RESET" "$ROSE" "$d2" "$RESET"
        else
            right=""
        fi
        padr "$left" "$cw"; left=$PADDED
        if [[ -n $k2 ]]; then padr "$right" "$cw"; right=$PADDED
        else printf -v right '%*s' "$cw" ''; fi
        row="${left}   ${right}"
        box_row "$w" "$row" "$PINK"; HINTS+=("$BOX")
    done
    while (( ${#HINTS[@]} < h - 1 )); do box_row "$w" "" "$PINK"; HINTS+=("$BOX"); done
    box_bottom "$w" "" "$PINK"; HINTS+=("$BOX")
}

build_mirror_box() { # cat(2|3) outer_w mode(full|compact) -> MBOX
    local c=$1 w=$2 mode=${3:-full} inner=$(( $2 - 4 )) list pi row nw=4 title
    local -a ids=()
    [[ $c == 2 ]] && list=$LIST2 || list=$LIST3
    for pi in $list; do
        ids+=("$pi")
        (( ${#P_NAME[$pi]} > nw )) && nw=${#P_NAME[$pi]}
    done
    (( nw > 20 )) && nw=20
    if [[ $c == 2 ]]; then title="Global Linux Mirrors"; else title="Inside Linux Mirrors"; fi
    if [[ $(scan_section_label "$c" 0) == INACTIVE ]]; then title+=" ${G_DOT} INACTIVE"; else title+=" ${G_DOT} ACTIVE"; fi
    MBOX=()
    box_top "$w" "$title" "$PINK"; MBOX+=("$BOX")
    for pi in "${ids[@]}"; do
        # Reuse the exact row builder used by GLOBAL and INSIDE. The mirror
        # timing is a web request round-trip (HTTPS with HTTP fallback), not ICMP.
        provider_rows "$pi" "$inner" "$nw" compact 0 0
        for row in "${PROWS[@]}"; do
            box_row "$w" "$row" "$PINK"
            MBOX+=("$BOX")
        done
    done
    box_bottom "$w" "" "$PINK"; MBOX+=("$BOX")
}
compose_frame() {
    local avail n0 n1 s0 s1 H H0 H1 mode wl wr i f0 f1 fm c0 c1 cm nf mh=0 mmode=none mirror_mode=full full_mh compact_mh hw=50 hn k
    OUT=()
    if (( COLS < 40 || ROWS < 10 )); then
        OUT+=("Terminal too small: need 40x10, have ${COLS}x${ROWS}")
        return
    fi
    if (( ROWS < 14 )); then
        MAIN_W=$COLS; HINT_BESIDE=0; MAIN_MINROWS=0
        build_main
        OUT=()
        local compact_h=$(( ROWS - 1 ))
        for (( i=0; i<compact_h && i<${#MAIN[@]}; i++ )); do OUT+=("${MAIN[i]}"); done
        while (( ${#OUT[@]} < compact_h )); do box_row "$COLS" "" "$PINK"; OUT+=("$BOX"); done
        return
    fi
    hn=$(( ${#HINT_ROWS[@]} + 2 ))
    HINT_BESIDE=0; MAIN_W=$COLS; MAIN_MINROWS=0
    if (( COLS >= 118 )); then HINT_BESIDE=1; MAIN_W=$(( COLS - hw - 1 )); MAIN_MINROWS=$(( hn - 3 )); fi
    build_main
    if (( HINT_BESIDE )); then
        build_hints "$hw" "${#MAIN[@]}"
        for (( i = 0; i < ${#MAIN[@]}; i++ )); do OUT+=("${HINTS[i]} ${MAIN[i]}"); done
    else
        OUT=("${MAIN[@]}")
    fi
    # The dashboard intentionally has no command strip at the bottom; all keys
    # are documented in the grouped Hints box, and the rest of the terminal stays clear.
    nf=0
    n0=${LCNT[0]}; n1=${LCNT[1]}; s0=${NSEP[0]}; s1=${NSEP[1]}
    avail=$(( ROWS - ${#OUT[@]} - nf ))
    # Linux Mirrors boxes (only when they leave the two main panels enough room)
    if (( LCNT[2] + LCNT[3] > 0 )); then
        k=${LCNT[2]}; (( LCNT[3] > k )) && k=${LCNT[3]}
        if (( COLS >= 98 )); then
            mmode=wide
            full_mh=$(( 2 + 2 * k )); compact_mh=$(( 2 + k ))
        else
            mmode=stack
            full_mh=$(( 4 + 2 * (LCNT[2] + LCNT[3]) )); compact_mh=$(( 4 + LCNT[2] + LCNT[3] ))
        fi
        if (( avail - full_mh >= 12 )); then mh=$full_mh; mirror_mode=full
        elif (( avail - compact_mh >= 12 )); then mh=$compact_mh; mirror_mode=compact
        else mh=0; mmode=none; fi
    fi
    avail=$(( avail - mh ))
    if (( COLS >= 98 )); then
        wl=$(( (COLS - 1) / 2 )); wr=$(( COLS - 1 - wl ))
        f0=$(( 2 * n0 + s0 )); f1=$(( 2 * n1 + s1 )); fm=$f0; (( f1 > fm )) && fm=$f1
        c0=$(( n0 + s0 ));     c1=$(( n1 + s1 ));     cm=$c0; (( c1 > cm )) && cm=$c1
        if   (( 7 + fm <= avail )); then H=$(( 7 + fm )); mode=full
        elif (( 7 + cm <= avail )); then H=$(( 7 + cm )); mode=compact
        else H=$avail; mode=compact; fi
        (( H < 9 )) && H=9
        build_panel 0 "$wl" "$H" "$mode"; local -a PA=("${PANEL[@]}")
        build_panel 1 "$wr" "$H" "$mode"
        for (( i = 0; i < ${#PA[@]}; i++ )); do OUT+=("${PA[i]} ${PANEL[i]}"); done
    else
        local share=$(( avail / 2 ))
        if   (( 7 + 2 * n0 + s0 <= share )); then H0=$(( 7 + 2 * n0 + s0 )); mode=full
        elif (( 7 + n0 + s0 <= share )); then H0=$(( 7 + n0 + s0 )); mode=compact
        else H0=$share; mode=compact; fi
        (( H0 < 9 )) && H0=9
        build_panel 0 "$COLS" "$H0" "$mode"; OUT+=("${PANEL[@]}")
        local rest=$(( avail - H0 ))
        if   (( 7 + 2 * n1 + s1 <= rest )); then H1=$(( 7 + 2 * n1 + s1 )); mode=full
        elif (( 7 + n1 + s1 <= rest )); then H1=$(( 7 + n1 + s1 )); mode=compact
        else H1=$rest; mode=compact; fi
        (( H1 < 9 )) && H1=9
        build_panel 1 "$COLS" "$H1" "$mode"; OUT+=("${PANEL[@]}")
    fi
    if [[ $mmode == wide ]]; then
        build_mirror_box 2 "$wl" "$mirror_mode"; local -a MA=("${MBOX[@]}")
        build_mirror_box 3 "$wr" "$mirror_mode"
        for (( i = 0; i < mh; i++ )); do
            local a=${MA[i]:-} b=${MBOX[i]:-}
            [[ -n $a ]] || printf -v a '%*s' "$wl" ''
            [[ -n $b ]] || printf -v b '%*s' "$wr" ''
            OUT+=("$a $b")
        done
    elif [[ $mmode == stack ]]; then
        build_mirror_box 2 "$COLS" "$mirror_mode"; OUT+=("${MBOX[@]}")
        build_mirror_box 3 "$COLS" "$mirror_mode"; OUT+=("${MBOX[@]}")
    fi
}

# ── Terminal handling ────────────────────────────────────────────────────────
ROWS=24; COLS=80; FORCE_COLS=""; FORCE_ROWS=""; RESIZED=0
TTY_ACTIVE=0; STTY_SAVED=""
ACTIVE_SCREEN_ID=dashboard
# Per-screen opt-out registry; missing entries inherit the family default (enabled).
# Example owner override: THEME_SHORTCUTS_BY_SCREEN[settings]=0
# Text-input/editor screens suspend theme shortcuts regardless of this table.
declare -A THEME_SHORTCUTS_BY_SCREEN=()
# Terminal dimensions are used for layout only; no minimum-size warning/clearing guard.
get_size() {
    local r c
    if [[ -n $FORCE_COLS ]]; then COLS=$FORCE_COLS; ROWS=${FORCE_ROWS:-45}; return; fi
    if read -r r c < <(stty size 2>/dev/null) && [[ $r =~ ^[0-9]+$ && $c =~ ^[0-9]+$ ]] && (( r > 0 && c > 0 )); then
        ROWS=$r; COLS=$c
    else
        ROWS=${LINES:-24}; COLS=${COLUMNS:-80}
    fi
}

paint() { # OUT -> terminal, no flicker
    local buf=$'\e[H'"${RESET}" i n=${#OUT[@]}
    (( n > ROWS )) && n=$ROWS
    for (( i = 0; i < n; i++ )); do
        buf+="${OUT[i]}${RESET}"$'\e[K'
        (( i < n - 1 )) && buf+=$'\n'
    done
    buf+=$'\e[J'
    printf '%s' "$buf"
}

# Kitty Keyboard Protocol: request disambiguation, key event types, alternate
# (base-layout) key reporting, and CSI-u reports for printable keys. This lets
# shortcuts follow physical PC-101 positions on non-English layouts where the
# terminal supports the protocol. Older terminals keep the legacy fallback.
KEY_KITTY_SEEN=0
KEY_EVENT_TYPE=1
KEY_EVENT_PROTOCOL=0
KEY_LAST_KEY=""
KEY_LAST_PROCESSED_MS=0
KEY_CLOCK_MS=0
KEY_PROTOCOL_FLAGS=15

key_clock_now() { # monotonic milliseconds -> KEY_CLOCK_MS (no subprocess)
    local stamp sec frac
    if [[ -r /proc/uptime ]]; then
        IFS=' ' read -r stamp _ < /proc/uptime || stamp="${SECONDS}.000000"
    elif [[ -n ${EPOCHREALTIME:-} ]]; then
        stamp=$EPOCHREALTIME
    else
        stamp="${SECONDS}.000000"
    fi
    sec=${stamp%%.*}; frac=${stamp#*.}
    [[ $frac == "$stamp" ]] && frac=0
    frac="${frac}000"
    frac=${frac:0:3}
    [[ $sec =~ ^[0-9]+$ && $frac =~ ^[0-9]+$ ]] || { KEY_CLOCK_MS=$((SECONDS * 1000)); return; }
    KEY_CLOCK_MS=$((10#$sec * 1000 + 10#$frac))
}

key_is_repeatable() {
    case $1 in
        UP|DOWN|LEFT|RIGHT|HOME|END|PGUP|PGDN|k|K|j|J|h|H|l|L|,|.|/|+|=|-|_) return 0 ;;
        *) return 1 ;;
    esac
}

key_repeat_gate() { # key event-type protocol-seen; returns 0=process, 1=suppress
    local key=$1 event=${2:-1} protocol=${3:-0} delay=85
    key_clock_now
    if (( protocol )); then
        # Explicit release events end the held-key state. Non-navigation actions
        # are deliberately one-shot; only navigation/theme controls auto-repeat.
        if (( event == 3 )); then
            [[ $KEY_LAST_KEY == "$key" ]] && KEY_LAST_KEY=""
            return 1
        fi
        if (( event == 2 )); then
            key_is_repeatable "$key" || return 1
            case $key in ,|.|/) delay=140 ;; esac
            if [[ $KEY_LAST_KEY == "$key" ]] && (( KEY_CLOCK_MS - KEY_LAST_PROCESSED_MS < delay )); then return 1; fi
        fi
        KEY_LAST_KEY=$key
        KEY_LAST_PROCESSED_MS=$KEY_CLOCK_MS
        return 0
    fi

    # Legacy terminals cannot distinguish press from auto-repeat. Treat an
    # uninterrupted identical key stream as one held key. Navigation and theme
    # controls repeat at a capped rate; action shortcuts stay one-shot until an
    # input gap or a different key is observed.
    if [[ $KEY_LAST_KEY == "$key" ]]; then
        key_is_repeatable "$key" || return 1
        case $key in ,|.|/) delay=140 ;; esac
        if (( KEY_CLOCK_MS - KEY_LAST_PROCESSED_MS < delay )); then return 1; fi
    fi
    KEY_LAST_KEY=$key
    KEY_LAST_PROCESSED_MS=$KEY_CLOCK_MS
    return 0
}

key_from_codepoint() { # decimal codepoint -> KEY_CODEPOINT_CHAR (ASCII shortcuts only)
    local cp=$1
    KEY_CODEPOINT_CHAR=""
    [[ $cp =~ ^[0-9]{1,7}$ ]] || return 1
    (( cp >= 32 && cp <= 126 )) || return 1
    printf -v KEY_CODEPOINT_CHAR '%b' "\\$(printf '%03o' "$cp")"
}

parse_kitty_key() { # CSI-u payload without final u -> KEY, KEY_EVENT_TYPE
    local payload=$1 keypart modpart code shifted base mods=1 event=1 base_code
    KEY=""; KEY_EVENT_TYPE=1
    if [[ $payload == *\;* ]]; then
        keypart=${payload%%;*}; modpart=${payload#*;}
        # Flag 16 (associated text) is intentionally not requested. Still strip
        # a possible trailing text field defensively.
        modpart=${modpart%%;*}
        mods=${modpart%%:*}
        if [[ $modpart == *:* ]]; then event=${modpart#*:}; event=${event%%:*}; fi
    else
        keypart=$payload
    fi
    IFS=: read -r code shifted base <<< "$keypart"
    [[ $mods =~ ^[0-9]+$ ]] || mods=1
    [[ $event =~ ^[123]$ ]] || event=1
    KEY_EVENT_TYPE=$event
    [[ $code =~ ^[0-9]+$ ]] || return 1

    # Kitty modifier value is bitmask + 1. Ctrl+C must retain the normal clean
    # shutdown path even though all printable keys are now encoded as CSI-u.
    if (( ((mods - 1) & 4) != 0 )) && { [[ $code == 99 || $base == 99 ]]; }; then
        kill -INT "$$"
        return 1
    fi
    # Ignore Alt/Ctrl/Super/Hyper/Meta shortcuts we do not define. Shift and
    # lock modifiers are harmless because base-layout keys are unshifted.
    (( ((mods - 1) & 62) == 0 )) || return 1

    base_code=$base
    [[ $base_code =~ ^[0-9]+$ ]] || base_code=$code
    # Letters remain bound to their physical base-layout positions even with
    # Shift/Caps Lock. Punctuation keeps its shifted meaning (for example `?`
    # must not trigger the `/` shortcut, while Shift+= still produces `+`).
    if (( ((mods - 1) & 1) != 0 )) && (( ! (base_code >= 65 && base_code <= 90) && ! (base_code >= 97 && base_code <= 122) )); then
        base_code=$code
    fi
    case $base_code in
        9) KEY=TAB ;; 13) KEY=ENTER ;; 27) KEY=ESC ;; 32) KEY=SPACE ;; 127) KEY=BACKSPACE ;;
        57348) KEY=INSERT ;; 57349) KEY=DELETE ;; 57350) KEY=LEFT ;; 57351) KEY=RIGHT ;;
        57352) KEY=UP ;; 57353) KEY=DOWN ;; 57354) KEY=PGUP ;; 57355) KEY=PGDN ;;
        57356) KEY=HOME ;; 57357) KEY=END ;;
        *) key_from_codepoint "$base_code" && KEY=$KEY_CODEPOINT_CHAR ;;
    esac
    [[ -n $KEY ]]
}

read_csi_sequence() { # called after ESC[; output CSI_SEQUENCE (bounded)
    local ch count=0
    CSI_SEQUENCE=""
    while (( count < 64 )); do
        ch=""
        IFS= read -rsn1 -t 0.025 ch 2>/dev/null || break
        [[ -n $ch ]] || break
        CSI_SEQUENCE+=$ch
        ((count++))
        [[ $ch == [@-~] ]] && break
    done
}

read_key() { # timeout -> KEY ; rc 1 timeout/suppressed, 2 EOF
    local k seq rc final payload event
    KEY=""; KEY_EVENT_TYPE=1; KEY_EVENT_PROTOCOL=0
    IFS= read -rsn1 -t "$1" k; rc=$?
    if (( rc > 128 )); then KEY_LAST_KEY=""; return 1; elif (( rc != 0 )); then return 2; fi
    if [[ $k == $'\e' ]]; then
        seq=""; IFS= read -rsn1 -t 0.05 seq 2>/dev/null || seq=""
        case $seq in
            '[')
                read_csi_sequence
                [[ -n $CSI_SEQUENCE ]] || { KEY=ESC; key_repeat_gate "$KEY" 1 0 || return 1; return 0; }
                final=${CSI_SEQUENCE: -1}
                payload=${CSI_SEQUENCE:0:${#CSI_SEQUENCE}-1}
                case $final in
                    u)
                        KEY_KITTY_SEEN=1; KEY_EVENT_PROTOCOL=1
                        parse_kitty_key "$payload" || { KEY=""; return 1; }
                        ;;
                    A) KEY=UP ;; B) KEY=DOWN ;; C) KEY=RIGHT ;; D) KEY=LEFT ;;
                    H) KEY=HOME ;; F) KEY=END ;; Z) KEY="" ;;
                    '~')
                        case $payload in 2) KEY=INSERT ;; 3) KEY=DELETE ;; 5) KEY=PGUP ;; 6) KEY=PGDN ;; *) KEY="" ;; esac
                        ;;
                    *) KEY=""; return 1 ;;
                esac
                ;;
            O)
                IFS= read -rsn1 -t 0.05 seq 2>/dev/null || seq=""
                case $seq in P|Q|R|S) KEY="" ;; A) KEY=UP ;; B) KEY=DOWN ;; C) KEY=RIGHT ;; D) KEY=LEFT ;; *) KEY=ESC ;; esac
                ;;
            '') KEY=ESC ;;
            *) KEY=ESC ;;
        esac
    elif [[ -z $k ]]; then KEY=ENTER
    elif [[ $k == $'\t' ]]; then KEY=TAB
    elif [[ $k == ' ' ]]; then KEY=SPACE
    else KEY=$k; fi

    [[ -n $KEY ]] || return 1
    if [[ $KEY == '/' ]]; then
        screen_theme_shortcuts_enabled || return 1
        key_repeat_gate "$KEY" "$KEY_EVENT_TYPE" "$KEY_EVENT_PROTOCOL" || return 1
        appearance_shortcut
    elif [[ $KEY == ',' ]]; then
        screen_theme_shortcuts_enabled || return 1
        key_repeat_gate "$KEY" "$KEY_EVENT_TYPE" "$KEY_EVENT_PROTOCOL" || return 1
        theme_shortcut -1
    elif [[ $KEY == '.' ]]; then
        screen_theme_shortcuts_enabled || return 1
        key_repeat_gate "$KEY" "$KEY_EVENT_TYPE" "$KEY_EVENT_PROTOCOL" || return 1
        theme_shortcut 1
    else
        key_repeat_gate "$KEY" "$KEY_EVENT_TYPE" "$KEY_EVENT_PROTOCOL" || return 1
    fi
    return 0
}

tty_enter() {
    STTY_SAVED="$(stty -g 2>/dev/null || true)"
    # Keep terminal echo disabled for the ENTIRE TUI session, not just while
    # Bash's individual `read -s` calls are active. `read -s` restores the
    # previous termios state after every key/timeout; with the terminal's
    # normal ECHO flag enabled, auto-repeat characters can slip through during
    # the gaps between reads and get printed over the interface. Keeping
    # non-canonical one-byte input active also prevents queued repeat bytes
    # from being echoed/flushed when each read returns. ISIG stays enabled, so
    # Ctrl+C continues to use the normal clean-shutdown trap. tty_leave restores
    # the exact saved state on every normal exit/suspend path.
    if [[ -n $STTY_SAVED ]]; then
        stty -echo -icanon min 1 time 0 2>/dev/null || stty -echo 2>/dev/null || true
    fi
    # The keyboard mode is pushed on the alternate-screen stack and restored
    # with CSI < u in tty_leave(). Unsupported terminals ignore this extension.
    printf '\e[?1049h\e[?25l\e[2J\e[>%su' "$KEY_PROTOCOL_FLAGS"
    TTY_ACTIVE=1
    KEY_LAST_KEY=""; KEY_LAST_PROCESSED_MS=0
}
tty_leave() {
    (( TTY_ACTIVE )) || return 0
    printf '\e[<u\e[0m\e[?25h\e[?1049l'
    [[ -n $STTY_SAVED ]] && stty "$STTY_SAVED" 2>/dev/null
    TTY_ACTIVE=0
    KEY_LAST_KEY=""
}

screen_id_from_title() {
    case ${1:-} in
        Settings*) printf settings ;;
        Glossary*) printf glossary ;;
        Traffic\ Watch*) printf traffic_watch ;;
        SSH*) printf ssh ;;
        Speed\ test*) printf speedtest ;;
        System\ Mirrors*) printf test_mirrors ;;
        Diagnostics*) printf diagnostics ;;
        *details*|*Details*) printf details ;;
        First-run*) printf first_run ;;
        *) printf other ;;
    esac
}

screen_theme_shortcuts_enabled() {
    local screen=${ACTIVE_SCREEN_ID:-dashboard}
    [[ ${THEME_SHORTCUTS_BY_SCREEN[$screen]:-1} == 1 ]]
}


# generic responsive frame: small screens are centered; long/list screens use the terminal.
DRAW_FORCE_COMPACT=0
DRAW_FIXED_WIDTH=0
draw_screen() {
    local title=$1 foot=$2 w l i maxline=0 full=0 boxh top padx pad body_limit
    local -a CONTENT=()
    get_size
    ACTIVE_SCREEN_ID="$(screen_id_from_title "$title")"
    for l in "${SCREEN[@]}"; do
        vlen "$l"
        (( VL > maxline )) && maxline=$VL
    done
    # Long content and scrolling/list views benefit from the full terminal.
    (( ${#SCREEN[@]} >= ROWS / 2 || maxline > 100 )) && full=1
    case $title in Settings|Glossary*|Traffic\ Watch*|Diagnostics) full=1 ;; SSH*|System\ Mirrors*) full=0 ;; esac
    (( DRAW_FORCE_COMPACT )) && full=0
    if (( DRAW_FIXED_WIDTH > 0 )); then
        w=$DRAW_FIXED_WIDTH
        (( w > COLS )) && w=$COLS
        (( w < 1 )) && w=1
    elif (( full )); then
        w=$COLS; (( w < 40 )) && w=40
    else
        w=$(( maxline + 4 )); (( w < 40 )) && w=40; (( w > 110 )) && w=110; (( w > COLS )) && w=COLS
    fi
    OUT=()
    box_top "$w" "${G_BLOSSOM} $title" "$PINK"; CONTENT+=("$BOX")
    if (( full )); then
        # Keep the complete Island frame intact: fill inside the panel first,
        # then draw its bottom edge immediately above the external footer.
        body_limit=$(( ROWS - 3 ))
        (( body_limit < 0 )) && body_limit=0
        for (( i=0; i<body_limit && i<${#SCREEN[@]}; i++ )); do
            box_row "$w" "${SCREEN[i]}" "$PINK"; CONTENT+=("$BOX")
        done
        while (( ${#CONTENT[@]} < ROWS - 2 )); do
            box_row "$w" "" "$PINK"; CONTENT+=("$BOX")
        done
        box_bottom "$w" "" "$PINK"; CONTENT+=("$BOX")
        OUT=("${CONTENT[@]}" "${GRAY}${foot}${RESET}")
    else
        for l in "${SCREEN[@]}"; do box_row "$w" "$l" "$PINK"; CONTENT+=("$BOX"); done
        box_bottom "$w" "" "$PINK"; CONTENT+=("$BOX")
        boxh=${#CONTENT[@]}
        top=$(( (ROWS - boxh - 1) / 2 )); (( top < 0 )) && top=0
        padx=$(( (COLS - w) / 2 )); (( padx < 0 )) && padx=0
        printf -v pad '%*s' "$padx" ''
        for (( i=0; i<top; i++ )); do OUT+=(""); done
        for l in "${CONTENT[@]}"; do OUT+=("${pad}${l}"); done
        OUT+=("${pad}${GRAY}${foot}${RESET}")
    fi
    paint
}

# ── Diagnostics ──────────────────────────────────────────────────────────────
tool_row() { # name path purpose hint
    local ic
    if [[ -n $2 ]]; then ic="${GREEN}${G_OK}${RESET}"; printf -v TR '%s %-10s %s%s%s' "$ic" "$1" "$GRAY" "$2" "$RESET"
    else ic="${YELLOW}${G_BAD}${RESET}"; printf -v TR '%s %-10s %smissing%s %s(%s; install: %s)%s' "$ic" "$1" "$YELLOW" "$RESET" "$GRAY" "$3" "$4" "$RESET"; fi
}

build_diag() {
    SCREEN=()
    local t m config_state

    SCREEN+=("${BOLD}${PINK}TOOLS${RESET}")
    tool_row ping "$PING_BIN" "ICMP probes" "iputils / iputils-ping / inetutils-ping"; SCREEN+=("$TR")
    tool_row curl "$CURL_BIN" "HTTPS probes" "curl"; SCREEN+=("$TR")
    tool_row wget "$WGET_BIN" "HTTPS fallback" "wget"; SCREEN+=("$TR")
    tool_row ip "$IP_BIN" "routes/addresses, falls back to /proc" "iproute2 / iproute"; SCREEN+=("$TR")
    tool_row timeout "$TIMEOUT_BIN" "limits probe time" "coreutils"; SCREEN+=("$TR")
    tool_row "dns tool" "$DNS_TOOL" "DNS provider checks" "bind-utils / dnsutils / bind-tools"; SCREEN+=("$TR")
    tool_row "wifi" "${IWGETID_BIN:-${IW_BIN:-$NMCLI_BIN}}" "SSID lookup" "wireless-tools / iw / networkmanager"; SCREEN+=("$TR")
    tool_row pkill "$PKILL_BIN" "quick child clean-up" "procps / procps-ng"; SCREEN+=("$TR")
    tool_row ss "$SS_BIN" "Traffic Watch app-to-destination route table" "iproute2"; SCREEN+=("$TR")
    tool_row ssh "$(command -v ssh 2>/dev/null || true)" "outgoing SSH client" "openssh / openssh-client"; SCREEN+=("$TR")
    tool_row sshd "$(command -v sshd 2>/dev/null || true)" "incoming SSH server" "openssh / openssh-server"; SCREEN+=("$TR")
    tool_row ssh-keygen "$(command -v ssh-keygen 2>/dev/null || true)" "Ed25519 key creation" "openssh"; SCREEN+=("$TR")
    tool_row ssh-copy-id "$(command -v ssh-copy-id 2>/dev/null || true)" "install public keys on remote devices" "openssh-client"; SCREEN+=("$TR")
    tool_row qrencode "$(command -v qrencode 2>/dev/null || true)" "render Quick Connect QR codes" "qrencode"; SCREEN+=("$TR")
    tool_row clipboard "$(command -v wl-copy 2>/dev/null || command -v xclip 2>/dev/null || command -v xsel 2>/dev/null || true)" "copy commands and public keys" "wl-clipboard / xclip / xsel"; SCREEN+=("$TR")

    SCREEN+=("")
    SCREEN+=("${BOLD}${PINK}CAPABILITIES${RESET}")
    if (( ICMP_OK )); then SCREEN+=("${GREEN}${G_OK}${RESET} ${CYAN}ICMP${RESET}      usable")
    else SCREEN+=("${YELLOW}${G_BAD}${RESET} ${CYAN}ICMP${RESET}      ${YELLOW}${ICMP_NOTE}${RESET}"); fi
    if [[ -n $SS_BIN ]]; then SCREEN+=("${GREEN}${G_OK}${RESET} ${CYAN}Traffic Watch${RESET} connection inventory available")
    else SCREEN+=("${YELLOW}${G_WARN}${RESET} ${CYAN}Traffic Watch${RESET} requires iproute2 (ss)"); fi
    if [[ -n $CURL_BIN || -n $WGET_BIN ]]; then SCREEN+=("${GREEN}${G_OK}${RESET} ${CYAN}HTTPS${RESET}     available")
    else SCREEN+=("${YELLOW}${G_BAD}${RESET} ${CYAN}HTTPS${RESET}     ${YELLOW}no curl/wget: HTTPS checks are skipped${RESET}"); fi
    if (( ! ICMP_OK )) && [[ -z $CURL_BIN && -z $WGET_BIN && -z $DNS_TOOL ]]; then
        SCREEN+=("${RED}${G_BAD}${RESET} ${RED}No probe method available — install ping or curl.${RESET}")
    fi

    SCREEN+=("")
    SCREEN+=("${BOLD}${PINK}APPLICATION${RESET}")
    SCREEN+=("${CYAN}Version${RESET}       ${APP} ${VERSION}")
    SCREEN+=("${CYAN}Install mode${RESET}  $(install_mode_label)")
    if [[ $INSTALL_MODE == demo ]]; then
        SCREEN+=("${CYAN}Installed${RESET}     Demo mode — no installed copy")
    elif [[ -x $INSTALL_PATH ]]; then
        SCREEN+=("${CYAN}Installed${RESET}     $(hp "$INSTALL_PATH")")
    else
        SCREEN+=("${CYAN}Install target${RESET} $(hp "$INSTALL_PATH") (not installed)")
    fi
    SCREEN+=("${CYAN}Uninstall${RESET}     ${APP} --uninstall")
    SCREEN+=("${CYAN}Suggested size${RESET} 980x600")

    SCREEN+=("")
    SCREEN+=("${BOLD}${PINK}CONFIGURATION${RESET}")
    SCREEN+=("${CYAN}Config folder${RESET} $(hp "$CONF_DIR")")
    SCREEN+=("${CYAN}Settings${RESET}      $(hp "$SETTINGS_FILE")")
    config_state="not present"
    [[ -f $PROVIDERS_FILE ]] && config_state="present"
    SCREEN+=("${CYAN}Providers${RESET}     $(hp "$PROVIDERS_FILE") (${config_state})")
    config_state="not present"
    [[ -f $SPEED_CONF ]] && config_state="present"
    SCREEN+=("${CYAN}Speed test${RESET}    $(hp "$SPEED_CONF") (${config_state})")
    SCREEN+=("${GRAY}Create provider and speed-test templates with --write-config.${RESET}")

    SCREEN+=("")
    SCREEN+=("${BOLD}${PINK}ENVIRONMENT${RESET}")
    m="Unicode"; (( UI_ASCII )) && m="ASCII fallback"
    SCREEN+=("${CYAN}Terminal${RESET}      ${COLS}x${ROWS}, ${m}, TERM=${TERM:-unset}")
    if [[ -n $EFF_PROXY ]]; then SCREEN+=("${CYAN}Proxy${RESET}         $(pv "$PROXY_EP") (credentials hidden)")
    else SCREEN+=("${CYAN}Proxy${RESET}         not configured"); fi
    t="$(grep -E '^nameserver' /etc/resolv.conf 2>/dev/null | awk '{print $2}' | head -n3 | tr '\n' ' ')"
    SCREEN+=("${CYAN}Resolvers${RESET}     $(pv "${t:-unknown}")")
}

# ── Provider details ─────────────────────────────────────────────────────────
details_screen() {
    local c=$FOCUS list pi k
    local -a l
    [[ $c == 0 ]] && list=$LIST0 || list=$LIST1
    read -ra l <<< "$list"
    pi=${l[${SEL[c]}]:-}
    [[ -n $pi ]] || return 0
    while true; do
        prov_metrics "$pi"
        clr_for "$M_STATE"
        local h=${P_HIST[$pi]} hs="" ch s mean="N/A" mn="N/A" mx="N/A" ilos="N/A" z v sum=0 cnt=0
        for (( k = 0; k < ${#h}; k++ )); do
            ch=${h:k:1}
            if [[ $ch == 1 ]]; then hs+="${GREEN}${BAR_FULL}"; else hs+="${RED}x"; fi
        done
        hs+="${RESET}"
        for v in ${P_RTTS[$pi]}; do
            sum=$((sum + v)); cnt=$((cnt + 1))
            [[ $mn == "N/A" || v -lt mn ]] && mn=$v
            [[ $mx == "N/A" || v -gt mx ]] && mx=$v
        done
        (( cnt )) && mean=$(( sum / cnt ))
        z=${P_IHIST[$pi]}
        if [[ -n $z ]]; then s=${z//1/}; ilos=$(( ${#s} * 100 / ${#z} ))%; fi
        SCREEN=()
        local gl="provider"; [[ ${P_GRP[$pi]} == 1 ]] && gl="site"
        SCREEN+=("${BOLD}${PINK}${P_NAME[$pi]}${RESET}  ${GRAY}(${TITLES[c]} ${gl})${RESET}")
        SCREEN+=("${CYAN}Host${RESET}        ${P_HOST[$pi]}")
        SCREEN+=("${CYAN}Checks${RESET}      ${P_CHK[$pi]}")
        [[ -n ${P_NOTE[$pi]} ]] && SCREEN+=("${CYAN}Note${RESET}        ${P_NOTE[$pi]}")
        SCREEN+=("")
        SCREEN+=("${CYAN}State${RESET}       ${CLR}${M_STATE}${RESET}")
        pct_text "$M_PCT"; SCREEN+=("${CYAN}Reachability${RESET} ${PCTT# }   (${M_ONES}/${M_SAMPLES} cycles, window ${WINDOW}, warm-up ${MIN_SAMPLES})")
        if (( NETSCOPE_USE_PROXY )); then
            SCREEN+=("${CYAN}Proxy RTT${RESET}   last ${P_ICMP[$pi]}, latest ${P_LASTRTT[$pi]}ms, mean ${mean}ms, min ${mn}ms, max ${mx}ms, loss ${ilos}")
        else
            SCREEN+=("${CYAN}ICMP${RESET}        last ${P_ICMP[$pi]}, latest RTT ${P_LASTRTT[$pi]}ms, mean ${mean}ms, min ${mn}ms, max ${mx}ms, loss ${ilos}")
        fi
        SCREEN+=("${CYAN}HTTPS${RESET}       last ${P_HTTPS[$pi]}, HTTP ${P_HCODE[$pi]}, ${P_HMS[$pi]}ms")
        SCREEN+=("${CYAN}DNS${RESET}         last ${P_DNS[$pi]}")
        if (( NETSCOPE_USE_PROXY )); then
            SCREEN+=("${CYAN}Last via${RESET}    ${P_VIA[$pi]}   ${GRAY}(i = proxy HTTP round-trip, h = HTTPS, d = proxied DoH)${RESET}")
        else
            SCREEN+=("${CYAN}Last via${RESET}    ${P_VIA[$pi]}   ${GRAY}(i = ICMP, h = HTTPS, d = DNS)${RESET}")
        fi
        SCREEN+=("")
        SCREEN+=("${CYAN}History${RESET}     ${hs:-${GRAY}no samples yet${RESET}}")
        draw_screen "Provider details" "Any key: back"
        if read_key 0.5; then
            [[ $KEY == THEME_CHANGED ]] && continue
            return 0
        fi
        if cycle_finished; then
            if (( CYCLE_TIMED_OUT )); then kill_children; else reap_children; fi
            ingest_cycle; CYCLE_RUNNING=0; CYCLE_TIMED_OUT=0; NEXT_AT=$(( SECONDS + INTERVAL ))
        fi
        if (( ! CYCLE_RUNNING && ! PAUSED && SECONDS >= NEXT_AT )); then start_cycle; fi
    done
}

diag_screen() {
    local off=0 vis total maxoff rc redraw=1
    local -a ALL=()
    while true; do
        if (( redraw )); then
            build_diag
            ALL=("${SCREEN[@]}")
            get_size
            vis=$(( ROWS - 4 )); (( vis < 6 )) && vis=6
            total=${#ALL[@]}
            maxoff=$(( total - vis )); (( maxoff < 0 )) && maxoff=0
            (( off > maxoff )) && off=$maxoff
            (( off < 0 )) && off=0
            SCREEN=("${ALL[@]:off:vis}")
            draw_screen "Diagnostics" "Up/Down scroll   PgUp/PgDn page   Esc / d back"
            redraw=0
        fi
        if read_key 0.5; then
            case $KEY in
                THEME_CHANGED) redraw=1 ;;
                UP) (( off > 0 )) && off=$((off - 1)); redraw=1 ;;
                DOWN) (( off < maxoff )) && off=$((off + 1)); redraw=1 ;;
                PGUP) off=$((off - vis)); (( off < 0 )) && off=0; redraw=1 ;;
                PGDN|SPACE) off=$((off + vis)); (( off > maxoff )) && off=$maxoff; redraw=1 ;;
                HOME) off=0; redraw=1 ;;
                END) off=$maxoff; redraw=1 ;;
                q|Q|ESC|d|D) return 0 ;;
                *) return 0 ;;
            esac
        elif (( RESIZED )); then
            RESIZED=0; redraw=1
        fi
    done
}

install_mode_label() {
    case ${INSTALL_MODE:-local} in system) printf 'System-wide' ;; local) printf 'Local' ;; demo) printf 'Demo mode' ;; *) printf 'Not selected' ;; esac
}

# ── Read-only test of active system package sources (key t) ───────────────────
SYS_MIRROR_URLS=(); SYS_MIRROR_NAMES=(); SYS_MIRROR_SOURCES=(); SYS_MIRROR_STATES=(); SYS_MIRROR_CODES=(); SYS_MIRROR_TIMES=()
SYS_OS_NAME="Linux"; SYS_OS_ID="unknown"; SYS_OS_VERSION=""; SYS_ARCH=""

system_mirror_add() { # source-label url
    local src=$1 url=$2 old arch
    url="$(trim "$url")"; url=${url%,}; url=${url%\"}; url=${url#\"}
    [[ $url =~ ^https?://[^[:space:]]+$ ]] || return 0
    arch=${SYS_ARCH:-$(uname -m 2>/dev/null || printf unknown)}
    url=${url//\$repo/core}
    url=${url//\$\{arch\}/$arch}; url=${url//\$arch/$arch}
    url=${url//\$\{basearch\}/$arch}; url=${url//\$basearch/$arch}
    url=${url//\$\{releasever\}/${SYS_OS_VERSION:-current}}
    url=${url//\$releasever/${SYS_OS_VERSION:-current}}
    [[ $url == *'$'* ]] && return 0
    for old in "${SYS_MIRROR_URLS[@]}"; do [[ $old == "$url" ]] && return 0; done
    SYS_MIRROR_URLS+=("$url")
    SYS_MIRROR_NAMES+=("$src")
    SYS_MIRROR_SOURCES+=("$src")
    SYS_MIRROR_STATES+=("WAIT")
    SYS_MIRROR_CODES+=("--")
    SYS_MIRROR_TIMES+=("--")
}

read_os_identity() {
    local k v
    SYS_OS_NAME="Linux"; SYS_OS_ID="unknown"; SYS_OS_VERSION=""; SYS_ARCH="$(uname -m 2>/dev/null || printf unknown)"
    if [[ -r /etc/os-release ]]; then
        while IFS='=' read -r k v; do
            v=${v%$'\r'}; v=${v%\"}; v=${v#\"}; v=${v%\'}; v=${v#\'}
            case $k in ID) SYS_OS_ID=${v,,} ;; VERSION_ID) SYS_OS_VERSION=$v ;; PRETTY_NAME) SYS_OS_NAME=$v ;; esac
        done < /etc/os-release
    fi
}

collect_active_system_mirrors() {
    local f url pair name source value
    local -a files=()
    SYS_MIRROR_URLS=(); SYS_MIRROR_NAMES=(); SYS_MIRROR_SOURCES=(); SYS_MIRROR_STATES=(); SYS_MIRROR_CODES=(); SYS_MIRROR_TIMES=()
    read_os_identity

    # APT: classic .list syntax and Deb822 .sources syntax, ignoring comments/disabled stanzas.
    for f in /etc/apt/sources.list /etc/apt/sources.list.d/*.list; do
        [[ -r $f && -f $f ]] || continue
        while IFS= read -r url; do system_mirror_add "APT:$(basename "$f")" "$url"; done < <(awk '
            /^[[:space:]]*#/ {next}
            { if ($1 == "deb" || $1 == "deb-src") { i=2; if ($2 ~ /^\[/) i=3; if ($i ~ /^https?:\/\//) print $i } }
        ' "$f" 2>/dev/null)
    done
    for f in /etc/apt/sources.list.d/*.sources; do
        [[ -r $f && -f $f ]] || continue
        while IFS= read -r url; do system_mirror_add "APT:$(basename "$f")" "$url"; done < <(awk '
            BEGIN { enabled=1 }
            function flush(){ if (enabled) for (i=1;i<=n;i++) print uri[i]; n=0; delete uri; enabled=1; inuris=0 }
            /^[[:space:]]*#/ {next}
            /^[[:space:]]*$/ {flush(); next}
            /^[^[:space:]][^:]*:/ {
                key=tolower($1); val=$0; sub(/^[^:]*:[[:space:]]*/, "", val)
                if (key == "enabled:") { v=tolower(val); if (v=="no" || v=="false" || v=="0") enabled=0; inuris=0; next }
                if (key == "uris:") { inuris=1; gsub(/,/, " ", val); m=split(val,a,/[[:space:]]+/); for(j=1;j<=m;j++) if(a[j] ~ /^https?:\/\//) uri[++n]=a[j]; next }
                inuris=0; next
            }
            inuris { val=$0; gsub(/,/, " ", val); m=split(val,a,/[[:space:]]+/); for(j=1;j<=m;j++) if(a[j] ~ /^https?:\/\//) uri[++n]=a[j] }
            END {flush()}
        ' "$f" 2>/dev/null)
    done

    # Arch: active Server entries from pacman's standard mirrorlist and pacman.conf.
    for f in /etc/pacman.d/mirrorlist /etc/pacman.conf; do
        [[ -r $f && -f $f ]] || continue
        while IFS= read -r url; do system_mirror_add "pacman:$(basename "$f")" "$url"; done < <(sed -nE 's/^[[:space:]]*Server[[:space:]]*=[[:space:]]*(https?:\/\/[^[:space:]#]+).*/\1/p' "$f" 2>/dev/null)
    done

    # RPM repositories (Fedora/RHEL/openSUSE): use only enabled repo sections.
    for f in /etc/yum.repos.d/*.repo /etc/dnf/repos.d/*.repo /etc/zypp/repos.d/*.repo; do
        [[ -r $f && -f $f ]] || continue
        while IFS= read -r url; do system_mirror_add "repo:$(basename "$f")" "$url"; done < <(awk -F= '
            function flush(){ if (enabled) for (i=1;i<=n;i++) print urls[i]; n=0; delete urls; enabled=1 }
            /^[[:space:]]*[#;]/ {next}
            /^[[:space:]]*\[[^]]+\]/ {flush(); next}
            {
                key=tolower($1); gsub(/^[[:space:]]+|[[:space:]]+$/, "", key)
                val=$0; sub(/^[^=]*=/, "", val); gsub(/^[[:space:]]+|[[:space:]]+$/, "", val)
                if (key=="enabled" && val ~ /^0([[:space:]]|$)/) {enabled=0; next}
                if (key=="baseurl" || key=="metalink" || key=="mirrorlist") { m=split(val,a,/[[:space:]]+/); for(j=1;j<=m;j++) if(a[j] ~ /^https?:\/\//) urls[++n]=a[j] }
            }
            END {flush()}
        ' "$f" 2>/dev/null)
    done

    # Nix binary cache substituters from current config and `nix show-config`.
    for f in /etc/nix/nix.conf "${XDG_CONFIG_HOME:-$HOME/.config}/nix/nix.conf"; do
        [[ -r $f && -f $f ]] || continue
        while IFS= read -r url; do system_mirror_add "nix:$(basename "$f")" "$url"; done < <(awk -F= '/^[[:space:]]*#/ {next} tolower($1) ~ /^[[:space:]]*substituters[[:space:]]*$/ {gsub(/,/, " ", $2); n=split($2,a,/[[:space:]]+/); for(i=1;i<=n;i++) if(a[i] ~ /^https?:\/\//) print a[i]}' "$f" 2>/dev/null)
    done
    if have nix; then
        while IFS= read -r url; do system_mirror_add "nix:active-config" "$url"; done < <(nix show-config substituters 2>/dev/null | awk -F= '{gsub(/,/, " ", $2); n=split($2,a,/[[:space:]]+/); for(i=1;i<=n;i++) if(a[i] ~ /^https?:\/\//) print a[i]}')
    fi

    # Flatpak: the remotes the user actually has configured.
    if have flatpak; then
        while IFS='|' read -r name url; do
            [[ $name == Name || $name == "" ]] && continue
            system_mirror_add "flatpak:$name" "$url"
        done < <(flatpak remotes --show-details --columns=name,url 2>/dev/null | awk 'NF>=2 && $2 ~ /^https?:\/\// {print $1 "|" $2}')
    fi
}

system_mirror_probe() { # URL -> SYS_PROBE_STATE SYS_PROBE_CODE SYS_PROBE_MS
    local url=$1 out code seconds ms t0 t1
    SYS_PROBE_STATE=DOWN; SYS_PROBE_CODE="--"; SYS_PROBE_MS="--"
    if [[ -n $CURL_BIN ]]; then
        local route=default
        (( NETSCOPE_USE_PROXY )) && route=netscope
        curl_route_args "$route" || { SYS_PROBE_STATE="PROXY UNAVAILABLE"; return 1; }
        out="$(LC_ALL=C "$CURL_BIN" -q -sS -o /dev/null -I -L -w '%{http_code} %{time_total}' \
            --connect-timeout 2 --max-time 4 --max-redirs 4 "${CURL_ROUTE_ARGS[@]}" "$url" 2>/dev/null)" || out=""
        code=${out%% *}; seconds=${out#* }
        if [[ $code =~ ^[1-5][0-9][0-9]$ ]]; then
            SYS_PROBE_CODE=$code
            t=${seconds#*.}; seconds=${seconds%%.*}; t="${t}000"; [[ $seconds =~ ^[0-9]+$ ]] || seconds=0; [[ ${t:0:3} =~ ^[0-9]+$ ]] || t=000
            ms=$(( 10#$seconds * 1000 + 10#${t:0:3} )); SYS_PROBE_MS=$ms
            if (( 10#$code < 400 )); then SYS_PROBE_STATE=UP
            elif (( 10#$code < 500 )); then SYS_PROBE_STATE="HTTP $code"
            else SYS_PROBE_STATE="HTTP $code"; fi
            return 0
        fi
    elif [[ -n $WGET_BIN && $NETSCOPE_USE_PROXY == 0 ]]; then
        now_ms; t0=$NOW_MS
        local proxy_env=()
        if [[ ${SYS_PROXY_STATE:-} == active && ${SYS_PROXY_SOURCE:-} == *manual* && ${SYS_PROXY_URL:-} == *://* ]]; then
            proxy_env=("https_proxy=$SYS_PROXY_URL" "http_proxy=$SYS_PROXY_URL")
        fi
        if env "${proxy_env[@]}" LC_ALL=C run_to 4 "$WGET_BIN" -q --spider -T 3 -t 1 "$url" >/dev/null 2>&1; then
            now_ms; t1=$NOW_MS; SYS_PROBE_STATE=UP; SYS_PROBE_CODE="OK"; SYS_PROBE_MS=$((t1-t0)); return 0
        fi
    else SYS_PROBE_STATE="NO CURL/WGET"; fi
    return 1
}

system_mirror_render() { # offset message
    ACTIVE_SCREEN_ID=test_mirrors
    local off=${1:-0} message=${2:-} i n w vis inner urlw url src state statecolor code ms line sp np tp cp maxoff
    get_size; w=$COLS; (( w < 40 )) && w=40
    n=${#SYS_MIRROR_URLS[@]}; vis=$(( ROWS - 9 )); (( vis < 3 )) && vis=3
    maxoff=$(( n - vis )); (( maxoff < 0 )) && maxoff=0; (( off < 0 )) && off=0; (( off > maxoff )) && off=$maxoff
    inner=$(( w - 8 ))
    if (( w < 70 )); then urlw=$(( inner - 18 )); else urlw=$(( inner - 46 )); fi
    (( urlw < 8 )) && urlw=8
    SCREEN=("${BOLD}${PINK}${SYS_OS_NAME}${RESET}  ${GRAY}(ID=${SYS_OS_ID}${SYS_OS_VERSION:+, version $SYS_OS_VERSION}; arch=$SYS_ARCH)${RESET}" \
            "${CYAN}Read-only scan:${RESET} active package/cache URLs discovered in local configuration; nothing is changed." "")
    if (( n == 0 )); then
        SCREEN+=("${YELLOW}No active HTTP(S) package mirrors were found in supported configuration files.${RESET}" \
                 "Supported: APT sources, pacman mirrorlist, RPM .repo files, Nix substituters and Flatpak remotes." )
    else
        for (( i=off; i<off+vis && i<n; i++ )); do
            url=${SYS_MIRROR_URLS[i]}; src=${SYS_MIRROR_SOURCES[i]}; state=${SYS_MIRROR_STATES[i]}; code=${SYS_MIRROR_CODES[i]}; ms=${SYS_MIRROR_TIMES[i]}
            # Never print URL user-info (possible username/password) on the TUI.
            if [[ $url == *://*@* ]]; then local scheme=${url%%://*} rest=${url#*://}; rest=${rest#*@}; url="$scheme://$rest"; fi
            case $state in UP) statecolor=$GREEN ;; WAIT|TESTING) statecolor=$YELLOW ;; *HTTP*) statecolor=$YELLOW ;; DOWN) statecolor=$RED ;; *) statecolor=$GRAY ;; esac
            [[ ${#url} -gt $urlw ]] && url="${url:0:$((urlw-1))}…"
            if (( w < 70 )); then
                printf -v sp '%-10.10s' "$state"; printf -v tp '%5sms' "$ms"
                SCREEN+=("${statecolor}${sp}${RESET} ${CYAN}${tp}${RESET} ${url}")
            else
                printf -v sp '%-12s' "$state"; printf -v np '%-18.18s' "$src"; printf -v tp '%5sms' "$ms"; printf -v cp '%-5s' "$code"
                SCREEN+=("${statecolor}${sp}${RESET} ${GRAY}${np}${RESET} ${CYAN}${tp}${RESET} ${GRAY}${cp}${RESET} ${url}")
            fi
        done
        SCREEN+=("")
        if [[ -n $message ]]; then SCREEN+=("${BOLD}${PINK}${message}${RESET}")
        else SCREEN+=("Results are connection checks, not a package-signature or mirror-sync validation."); fi
        (( off > 0 )) && SCREEN+=("${GRAY}Showing $(($off+1))-$(( off + vis < n ? off + vis : n )) of $n endpoints.${RESET}")
    fi
    draw_screen "System Mirrors" "Up/Down scroll   r rescan   t / q / Esc back"
}

system_mirrors_screen() {
    local i off=0 n batch=0 cpid keymsg="" cancelled=0 leave=0
    collect_active_system_mirrors
    n=${#SYS_MIRROR_URLS[@]}
    system_mirror_render 0 "${n} active mirror/cache endpoint(s) found; preparing checks..."
    if (( n > 0 )); then
        for (( i=0; i<n; i++ )); do
            SYS_MIRROR_STATES[i]=TESTING
            system_mirror_render "$off" "Testing endpoint $((i+1)) of $n... (c stop, Esc stop & back)"
            # Run each probe asynchronously so key handling remains responsive.
            local result_file="$TMPD/sysmirror-result-$i"
            rm -f "$result_file"
            (
                system_mirror_probe "${SYS_MIRROR_URLS[i]}"
                [[ -d $TMPD && ! -e $TMPD/.shutdown ]] || exit 0
                local_result="$result_file.tmp.$BASHPID"
                printf '%s\n' "$SYS_PROBE_STATE|$SYS_PROBE_CODE|$SYS_PROBE_MS" > "$local_result" 2>/dev/null || exit 0
                if [[ -d $TMPD && ! -e $TMPD/.shutdown ]]; then mv -f -- "$local_result" "$result_file" 2>/dev/null || :; else rm -f -- "$local_result"; fi
            ) &
            cpid=$!
            ACTIVE_IO_PID=$cpid
            while kill -0 "$cpid" 2>/dev/null; do
                (( SHUTTING_DOWN )) && { terminate_process_tree "$cpid"; break; }
                if read_key 0.1; then
                    case $KEY in
                        c|C) cancelled=1; keymsg="Scan stopped by user."; terminate_process_tree "$cpid"; wait "$cpid" 2>/dev/null || :; ACTIVE_IO_PID=""; break ;;
                        ESC|q|Q|t|T) cancelled=1; leave=1; keymsg="Scan stopped; returning to dashboard."; terminate_process_tree "$cpid"; wait "$cpid" 2>/dev/null || :; ACTIVE_IO_PID=""; break ;;
                        r|R) keymsg="Scan is running; press c to stop or Esc to stop and return." ;;
                        UP|k) (( off > 0 )) && off=$((off-1)) ;;
                        DOWN) get_size; local vis=$(( ROWS - 9 )); (( vis < 3 )) && vis=3; (( off + vis < n )) && off=$((off+1)) ;;
                    esac
                    system_mirror_render "$off" "${keymsg:-Testing endpoint $((i+1)) of $n... (c stop, Esc stop & back)}"
                    keymsg=""
                elif (( RESIZED )); then RESIZED=0; system_mirror_render "$off" "Testing endpoint $((i+1)) of $n... (c stop, Esc stop & back)"; fi
            done
            wait "$cpid" 2>/dev/null || :
            [[ ${ACTIVE_IO_PID:-} == "$cpid" ]] && ACTIVE_IO_PID=""
            if (( leave )); then rm -f "$TMPD/sysmirror-result-"*; return 0; fi
            if (( cancelled )); then SYS_MIRROR_STATES[i]=STOPPED; break; fi
            local rf="$TMPD/sysmirror-result-$i"
            if [[ -f $rf ]]; then
                IFS='|' read -r SYS_MIRROR_STATES[i] SYS_MIRROR_CODES[i] SYS_MIRROR_TIMES[i] < "$rf"
                rm -f "$rf"
            else SYS_MIRROR_STATES[i]=DOWN; SYS_MIRROR_CODES[i]="--"; SYS_MIRROR_TIMES[i]="--"; fi
            get_size; local vis=$(( ROWS - 9 )); (( vis < 3 )) && vis=3
            (( i >= off + vis )) && off=$(( i - vis + 1 ))
            system_mirror_render "$off" "Tested $((i+1)) of $n configured endpoint(s). (c stop, Esc back)"
        done
    fi
    (( cancelled )) || system_mirror_render "$off" "Scan complete: $n endpoint(s) checked."
    while true; do
        if ! read_key 0.4; then (( RESIZED )) && { RESIZED=0; system_mirror_render "$off" "${cancelled:+Scan stopped.} Scan complete."; }; continue; fi
        case $KEY in
            THEME_CHANGED) system_mirror_render "$off" "Scan complete." ;;
            q|Q|ESC|t|T) return 0 ;;
            c|C) return 0 ;;
            UP|k) (( off > 0 )) && off=$((off-1)); system_mirror_render "$off" "Scan complete." ;;
            DOWN) get_size; local vis=$(( ROWS - 9 )); (( vis < 3 )) && vis=3; (( off + vis < n )) && off=$((off+1)); system_mirror_render "$off" "Scan complete." ;;
            r|R) system_mirrors_screen; return 0 ;;
        esac
    done
}

# ── Shared Island renderer for the SSH and Traffic Watch workspaces ──────────
# Each panel is built at its final width/height, then sibling panels are joined
# with a real gap. Content is clipped inside its Island; it never overlaps.
ISLAND_FRAME=()
island_frame_build() { # width height title border [body lines...]
    local w=$1 h=$2 title=$3 bc=$4 i body_rows
    shift 4
    local -a body=("$@")
    (( w < 12 )) && w=12
    (( h < 3 )) && h=3
    ISLAND_FRAME=()
    box_top "$w" "$title" "$bc"; ISLAND_FRAME+=("$BOX")
    body_rows=$((h - 2))
    for (( i=0; i<body_rows; i++ )); do
        box_row "$w" "${body[i]:-}" "$bc"
        ISLAND_FRAME+=("$BOX")
    done
    box_bottom "$w" "" "$bc"; ISLAND_FRAME+=("$BOX")
}

# ── SSH: server control, client connections, keys and device history ─────────
# Passwords are intentionally never persisted. Device history contains only
# host/alias, username, optional port, custom label and last-used time.
SSH_CLIENT_BIN=""; SSH_SERVER_BIN=""; SSH_ADD_BIN=""; SSH_KEYGEN_BIN=""; SSH_COPY_ID_BIN=""; SSH_QRENCODE_BIN=""
SSH_SYSTEMCTL_BIN=""; SSH_SERVICE_BIN=""; SSH_RC_SERVICE_BIN=""; SSH_RC_UPDATE_BIN=""
SSH_UPDATE_RC_D_BIN=""; SSH_CHKCONFIG_BIN=""; SSH_DOAS_BIN=""
SSH_SERVICE_MANAGER=""; SSH_SERVICE_UNIT=""; SSH_SERVER_STATE="NOT INSTALLED"; SSH_BOOT_STATE="UNKNOWN"
SSH_SERVER_PORT=22; SSH_LISTENERS="none"; SSH_AGENT_STATE="not available"; SSH_AGENT_KEYS=0
SSH_LAST_SCAN=0; SSH_SCAN_STATUS="not checked"; SSH_LAST_ACTION_RC=0
SSH_KEY_FILES=(); SSH_SESSIONS=(); SSH_LOCAL_ADDRS=(); SSH_AUTHORIZED_COUNT=0; SSH_SELECTED_PUBLIC_KEY=""
SSH_KEY_VAULT_DIR="$CONF_DIR/ssh-key-vault"
SSH_HISTORY_FILE="$CONF_DIR/ssh_history.tsv"
declare -a SSH_HISTORY_TIME=() SSH_HISTORY_HOST=() SSH_HISTORY_USER=() SSH_HISTORY_PORT=() SSH_HISTORY_CUSTOM=()
SSH_MAIN_BODY=() SSH_HISTORY_BODY=()
SSH_FOCUS="main"; SSH_MAIN_SELECTED=0; SSH_MAIN_SCROLL=0; SSH_MAIN_VISIBLE=0; SSH_HISTORY_SELECTED=0; SSH_HISTORY_SCROLL=0; SSH_HISTORY_VISIBLE=0

ssh_run_privileged() { # command and arguments; keep the user's terminal available for sudo prompts
    if (( EUID == 0 )); then "$@"
    elif have sudo; then sudo "$@"
    elif [[ -n $SSH_DOAS_BIN ]]; then "$SSH_DOAS_BIN" "$@"
    else return 127
    fi
}

ssh_detect_service() {
    local state unit load enabled out candidate rc
    SSH_CLIENT_BIN="$(command -v ssh 2>/dev/null || true)"
    SSH_SERVER_BIN="$(command -v sshd 2>/dev/null || true)"
    [[ -n $SSH_SERVER_BIN ]] || {
        for candidate in /usr/sbin/sshd /usr/bin/sshd /sbin/sshd; do
            [[ -x $candidate ]] && { SSH_SERVER_BIN=$candidate; break; }
        done
    }
    SSH_ADD_BIN="$(command -v ssh-add 2>/dev/null || true)"
    SSH_KEYGEN_BIN="$(command -v ssh-keygen 2>/dev/null || true)"
    SSH_COPY_ID_BIN="$(command -v ssh-copy-id 2>/dev/null || true)"
    SSH_QRENCODE_BIN="$(command -v qrencode 2>/dev/null || true)"
    SSH_SYSTEMCTL_BIN="$(command -v systemctl 2>/dev/null || true)"
    SSH_SERVICE_BIN="$(command -v service 2>/dev/null || true)"
    SSH_RC_SERVICE_BIN="$(command -v rc-service 2>/dev/null || true)"
    SSH_RC_UPDATE_BIN="$(command -v rc-update 2>/dev/null || true)"
    SSH_UPDATE_RC_D_BIN="$(command -v update-rc.d 2>/dev/null || true)"
    SSH_CHKCONFIG_BIN="$(command -v chkconfig 2>/dev/null || true)"
    SSH_DOAS_BIN="$(command -v doas 2>/dev/null || true)"
    SSH_SERVICE_MANAGER=""; SSH_SERVICE_UNIT=""; SSH_SERVER_STATE="NOT INSTALLED"; SSH_BOOT_STATE="UNKNOWN"
    SSH_SERVER_PORT=22; SSH_LISTENERS="none"

    if [[ -n $SSH_SERVER_BIN ]]; then
        out="$(LC_ALL=C "$SSH_SERVER_BIN" -T 2>/dev/null | awk '$1=="port" {print $2; exit}')"
        [[ $out =~ ^[0-9]+$ ]] && (( out >= 1 && out <= 65535 )) && SSH_SERVER_PORT=$out
    fi

    # Prefer systemd when a real OpenSSH unit is loaded. Do not require sshd to
    # be on the interactive PATH: distro packages sometimes expose only a unit.
    if [[ -n $SSH_SYSTEMCTL_BIN ]]; then
        for unit in ssh.service sshd.service; do
            load="$(LC_ALL=C "$SSH_SYSTEMCTL_BIN" show -p LoadState --value "$unit" 2>/dev/null || true)"
            if [[ $load == loaded || $load == masked ]]; then
                SSH_SERVICE_MANAGER=systemd; SSH_SERVICE_UNIT=$unit; break
            fi
        done
    fi

    # OpenRC is common on Alpine/Gentoo; sysvinit service scripts are the next
    # fallback. A status exit code of 3 still means the service exists but is off.
    if [[ -z $SSH_SERVICE_MANAGER && -n $SSH_RC_SERVICE_BIN ]]; then
        for unit in sshd ssh; do
            if [[ -x "/etc/init.d/$unit" ]]; then SSH_SERVICE_MANAGER=openrc; SSH_SERVICE_UNIT=$unit; break; fi
        done
    fi
    if [[ -z $SSH_SERVICE_MANAGER && -n $SSH_SERVICE_BIN ]]; then
        for unit in ssh sshd; do
            if [[ -x "/etc/init.d/$unit" ]]; then SSH_SERVICE_MANAGER=service; SSH_SERVICE_UNIT=$unit; break; fi
        done
    fi

    if [[ -n $SSH_SERVICE_MANAGER ]]; then
        case $SSH_SERVICE_MANAGER in
            systemd)
                state="$(LC_ALL=C "$SSH_SYSTEMCTL_BIN" is-active "$SSH_SERVICE_UNIT" 2>/dev/null || true)"
                case $state in
                    active) SSH_SERVER_STATE=ACTIVE ;;
                    activating|reloading) SSH_SERVER_STATE=STARTING ;;
                    deactivating) SSH_SERVER_STATE=STOPPING ;;
                    failed) SSH_SERVER_STATE=FAILED ;;
                    *) SSH_SERVER_STATE=INACTIVE ;;
                esac
                enabled="$(LC_ALL=C "$SSH_SYSTEMCTL_BIN" is-enabled "$SSH_SERVICE_UNIT" 2>/dev/null || true)"
                case $enabled in
                    enabled|enabled-runtime) SSH_BOOT_STATE=ENABLED ;;
                    disabled) SSH_BOOT_STATE=DISABLED ;;
                    static|indirect|generated) SSH_BOOT_STATE=${enabled^^} ;;
                    masked|masked-runtime) SSH_BOOT_STATE=MASKED ;;
                    *) SSH_BOOT_STATE=UNKNOWN ;;
                esac ;;
            openrc)
                out="$(LC_ALL=C "$SSH_RC_SERVICE_BIN" "$SSH_SERVICE_UNIT" status 2>&1)"; rc=$?
                if (( rc == 0 )) || [[ ${out,,} == *started* ]]; then SSH_SERVER_STATE=ACTIVE; else SSH_SERVER_STATE=INACTIVE; fi
                if [[ -z $SSH_RC_UPDATE_BIN ]]; then SSH_BOOT_STATE=UNAVAILABLE
                elif LC_ALL=C "$SSH_RC_UPDATE_BIN" show default 2>/dev/null | grep -Eq "(^|[[:space:]])${SSH_SERVICE_UNIT}([[:space:]]|$)"; then SSH_BOOT_STATE=ENABLED
                else SSH_BOOT_STATE=DISABLED; fi ;;
            service)
                out="$(LC_ALL=C "$SSH_SERVICE_BIN" "$SSH_SERVICE_UNIT" status 2>&1)"; rc=$?
                if (( rc == 0 )) || [[ ${out,,} == *running* || ${out,,} == *started* ]]; then SSH_SERVER_STATE=ACTIVE; else SSH_SERVER_STATE=INACTIVE; fi
                if [[ -n $SSH_CHKCONFIG_BIN ]]; then
                    enabled="$(LC_ALL=C "$SSH_CHKCONFIG_BIN" --list "$SSH_SERVICE_UNIT" 2>/dev/null || true)"
                    [[ $enabled == *:on* ]] && SSH_BOOT_STATE=ENABLED || SSH_BOOT_STATE=DISABLED
                elif [[ -n $SSH_UPDATE_RC_D_BIN ]]; then
                    if compgen -G "/etc/rc[0-6].d/S??${SSH_SERVICE_UNIT}" >/dev/null; then SSH_BOOT_STATE=ENABLED; else SSH_BOOT_STATE=DISABLED; fi
                else SSH_BOOT_STATE=UNAVAILABLE; fi ;;
        esac
    elif [[ -n $SSH_SERVER_BIN ]]; then
        SSH_SERVER_STATE="INSTALLED (NO SERVICE MANAGER)"
        SSH_BOOT_STATE=UNAVAILABLE
    fi

    if [[ -n $SS_BIN ]]; then
        SSH_LISTENERS="$(LC_ALL=C "$SS_BIN" -Hlnpt 2>/dev/null | awk -v p="$SSH_SERVER_PORT" '$1=="LISTEN" {ep=$4; n=split(ep,a,":"); if(a[n]==p) print ep}' | paste -sd ', ' -)"
        [[ -n $SSH_LISTENERS ]] || SSH_LISTENERS="not listening"
    else
        SSH_LISTENERS="ss unavailable"
    fi

    SSH_KEY_FILES=()
    if [[ -d $HOME/.ssh ]]; then
        local keyfile
        for keyfile in "$HOME"/.ssh/*.pub; do [[ -f $keyfile ]] && SSH_KEY_FILES+=("${keyfile##*/}"); done
    fi
    SSH_AGENT_STATE="not running"; SSH_AGENT_KEYS=0
    if [[ -n ${SSH_AUTH_SOCK:-} && -S ${SSH_AUTH_SOCK:-/nonexistent} && -n $SSH_ADD_BIN ]]; then
        SSH_AGENT_STATE="running"
        local key_output key_rc
        key_output="$("$SSH_ADD_BIN" -l 2>/dev/null)"; key_rc=$?
        if (( key_rc == 0 )); then SSH_AGENT_KEYS="$(printf '%s\n' "$key_output" | awk 'NF {n++} END {print n+0}')"
        elif (( key_rc == 1 )); then SSH_AGENT_KEYS=0
        else SSH_AGENT_STATE="unreachable"; fi
    fi
}

ssh_collect_sessions() {
    local line proto state recvq sendq localep peer rest proc pid localip localport peerip peerport direction route dev
    SSH_SESSIONS=()
    [[ -n $SS_BIN ]] || { SSH_SCAN_STATUS="ss unavailable (iproute2)"; return 0; }
    while IFS= read -r line; do
        read -r proto state recvq sendq localep peer rest <<< "$line"
        [[ $proto == tcp && ( $state == ESTAB || $state == ESTABLISHED ) ]] || continue
        [[ -n $localep && -n $peer ]] || continue
        traffic_endpoint_split "$localep"; localip=$TW_EP_IP; localport=$TW_EP_PORT
        traffic_endpoint_split "$peer"; peerip=$TW_EP_IP; peerport=$TW_EP_PORT
        proc=""; pid=""
        if [[ $rest == *users:* ]]; then
            local proc_field=${rest#*users:}; proc_field=${proc_field#*\"}; proc=${proc_field%%\"*}
            if [[ $rest == *pid=* ]]; then pid=${rest#*pid=}; pid=${pid%%[^0-9]*}; fi
        fi
        direction=""
        case ${proc,,} in
            sshd) direction=INCOMING ;;
            ssh|autossh) direction=OUTGOING ;;
            *)
                if [[ $localport == "$SSH_SERVER_PORT" && $SSH_SERVER_STATE == ACTIVE ]]; then direction=INCOMING
                elif [[ $peerport == 22 ]]; then direction=OUTGOING; proc="ssh?"; fi ;;
        esac
        [[ -n $direction ]] || continue
        route="--"
        if [[ $direction == OUTGOING ]]; then
            if traffic_route_device "$peerip"; then
                dev=$TW_ROUTE_DEV
                if traffic_is_tunnel_device "$dev"; then route="TUN ($dev)"
                elif [[ $E_TUNSTATE == routing ]]; then route="BYPASS ($dev)"
                else route="DIRECT ($dev)"; fi
            else route=UNKNOWN; fi
        else route="INCOMING (:$localport)"; fi
        SSH_SESSIONS+=("$direction|${proc:-unknown}|${pid:---}|$peerip|$peerport|$localport|$route")
        (( ${#SSH_SESSIONS[@]} >= 40 )) && break
    done < <(LC_ALL=C "$SS_BIN" -Hntup state established 2>/dev/null)
    SSH_SCAN_STATUS="updated $(date +%H:%M:%S)"
}

ssh_history_load() {
    local stamp host user port custom
    SSH_HISTORY_TIME=(); SSH_HISTORY_HOST=(); SSH_HISTORY_USER=(); SSH_HISTORY_PORT=(); SSH_HISTORY_CUSTOM=()
    [[ -r $SSH_HISTORY_FILE ]] || return 0
    while IFS='|' read -r stamp host user port custom _; do
        [[ $host =~ ^[A-Za-z0-9._:-]+$ && $host != -* ]] || continue
        [[ -z $user || ( $user =~ ^[A-Za-z0-9._-]+$ && $user != -* ) ]] || continue
        if [[ -n $port && $port != - ]]; then
            [[ $port =~ ^[0-9]{1,5}$ ]] || continue
            (( 10#$port >= 1 && 10#$port <= 65535 )) || continue
        fi
        [[ $stamp =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}[[:space:]][0-9]{2}:[0-9]{2}$ ]] || continue
        # Custom labels are deliberately plain ASCII so table widths remain exact
        # in every terminal and the TSV format cannot be injected with delimiters.
        [[ $custom =~ ^[A-Za-z0-9._\ -]{1,32}$ ]] || custom=""
        SSH_HISTORY_TIME+=("$stamp"); SSH_HISTORY_HOST+=("$host"); SSH_HISTORY_USER+=("$user")
        SSH_HISTORY_PORT+=("${port:--}"); SSH_HISTORY_CUSTOM+=("$custom")
        (( ${#SSH_HISTORY_HOST[@]} >= 12 )) && break
    done < "$SSH_HISTORY_FILE"
    if (( SSH_HISTORY_SELECTED >= ${#SSH_HISTORY_HOST[@]} )); then SSH_HISTORY_SELECTED=0; SSH_HISTORY_SCROLL=0; fi
    (( SSH_HISTORY_SCROLL > SSH_HISTORY_SELECTED )) && SSH_HISTORY_SCROLL=$SSH_HISTORY_SELECTED
    return 0
}

ssh_history_write() { # lines are passed as arguments, newest first
    local tmp old_umask
    mkdir -m 700 -p -- "$CONF_DIR" 2>/dev/null || return 1
    chmod 700 -- "$CONF_DIR" 2>/dev/null || :
    old_umask=$(umask); umask 077
    tmp="$SSH_HISTORY_FILE.tmp.$$"
    : > "$tmp" || { umask "$old_umask"; return 1; }
    local entry count=0
    for entry in "$@"; do
        printf '%s\n' "$entry" >> "$tmp" || { rm -f -- "$tmp"; umask "$old_umask"; return 1; }
        (( count += 1 )); (( count >= 12 )) && break
    done
    chmod 600 "$tmp" 2>/dev/null || :
    mv -f -- "$tmp" "$SSH_HISTORY_FILE" || { rm -f -- "$tmp"; umask "$old_umask"; return 1; }
    umask "$old_umask"
}

ssh_history_add() { # host user port; no password or secret fields
    local host=$1 user=$2 port=${3:-} stamp entry i custom=""
    [[ $host =~ ^[A-Za-z0-9._:-]+$ && $host != -* ]] || return 1
    [[ -z $user || ( $user =~ ^[A-Za-z0-9._-]+$ && $user != -* ) ]] || return 1
    if [[ -n $port ]]; then
        [[ $port =~ ^[0-9]{1,5}$ ]] || return 1
        (( 10#$port >= 1 && 10#$port <= 65535 )) || return 1
    fi
    ssh_history_load
    for (( i=0; i<${#SSH_HISTORY_HOST[@]}; i++ )); do
        if [[ ${SSH_HISTORY_HOST[i]} == "$host" && ${SSH_HISTORY_USER[i]} == "$user" && ${SSH_HISTORY_PORT[i]} == "${port:--}" ]]; then
            custom=${SSH_HISTORY_CUSTOM[i]}; continue
        fi
    done
    stamp="$(date '+%Y-%m-%d %H:%M')"
    local -a entries=("$stamp|$host|$user|${port:--}|$custom")
    for (( i=0; i<${#SSH_HISTORY_HOST[@]}; i++ )); do
        [[ ${SSH_HISTORY_HOST[i]} == "$host" && ${SSH_HISTORY_USER[i]} == "$user" && ${SSH_HISTORY_PORT[i]} == "${port:--}" ]] && continue
        entries+=("${SSH_HISTORY_TIME[i]}|${SSH_HISTORY_HOST[i]}|${SSH_HISTORY_USER[i]}|${SSH_HISTORY_PORT[i]}|${SSH_HISTORY_CUSTOM[i]}")
    done
    ssh_history_write "${entries[@]}" && ssh_history_load
}

ssh_history_delete() { # index
    local remove=$1 i
    (( remove >= 0 && remove < ${#SSH_HISTORY_HOST[@]} )) || return 1
    local -a entries=()
    for (( i=0; i<${#SSH_HISTORY_HOST[@]}; i++ )); do
        (( i == remove )) && continue
        entries+=("${SSH_HISTORY_TIME[i]}|${SSH_HISTORY_HOST[i]}|${SSH_HISTORY_USER[i]}|${SSH_HISTORY_PORT[i]}|${SSH_HISTORY_CUSTOM[i]}")
    done
    ssh_history_write "${entries[@]}" && ssh_history_load
}

ssh_history_rename() { # index custom label
    local replace=$1 custom=$2 i
    (( replace >= 0 && replace < ${#SSH_HISTORY_HOST[@]} )) || return 1
    [[ $custom =~ ^[A-Za-z0-9._\ -]{1,32}$ ]] || return 1
    local -a entries=()
    for (( i=0; i<${#SSH_HISTORY_HOST[@]}; i++ )); do
        if (( i == replace )); then
            entries+=("${SSH_HISTORY_TIME[i]}|${SSH_HISTORY_HOST[i]}|${SSH_HISTORY_USER[i]}|${SSH_HISTORY_PORT[i]}|$custom")
        else
            entries+=("${SSH_HISTORY_TIME[i]}|${SSH_HISTORY_HOST[i]}|${SSH_HISTORY_USER[i]}|${SSH_HISTORY_PORT[i]}|${SSH_HISTORY_CUSTOM[i]}")
        fi
    done
    ssh_history_write "${entries[@]}" && ssh_history_load
}

ssh_history_rename_prompt() {
    local current="${SSH_HISTORY_CUSTOM[SSH_HISTORY_SELECTED]}" label
    (( SSH_HISTORY_SELECTED < ${#SSH_HISTORY_HOST[@]} )) || return 1
    tty_leave
    printf '%sSakura NetScope — rename SSH device%s\n\n' "$PINK" "$RESET"
    printf 'Custom name (1-32 ASCII letters, numbers, spaces, . _ -)\n'
    printf 'Leave blank to clear the custom name.\n\n'
    printf 'Name [%s]: ' "${current:-none}"
    IFS= read -r label || label="$current"
    if [[ -z $label ]]; then
        # Empty label is represented as an empty fifth TSV field.
        local -a entries=() ; local i
        for (( i=0; i<${#SSH_HISTORY_HOST[@]}; i++ )); do
            entries+=("${SSH_HISTORY_TIME[i]}|${SSH_HISTORY_HOST[i]}|${SSH_HISTORY_USER[i]}|${SSH_HISTORY_PORT[i]}|${SSH_HISTORY_CUSTOM[i]}")
        done
        entries[SSH_HISTORY_SELECTED]="${SSH_HISTORY_TIME[SSH_HISTORY_SELECTED]}|${SSH_HISTORY_HOST[SSH_HISTORY_SELECTED]}|${SSH_HISTORY_USER[SSH_HISTORY_SELECTED]}|${SSH_HISTORY_PORT[SSH_HISTORY_SELECTED]}|"
        ssh_history_write "${entries[@]}" && ssh_history_load
    elif [[ $label =~ ^[A-Za-z0-9._\ -]{1,32}$ ]]; then
        ssh_history_rename "$SSH_HISTORY_SELECTED" "$label"
    else
        printf '\n%sInvalid name. Use up to 32 ASCII letters, numbers, spaces, dot, underscore or hyphen.%s\n' "$YELLOW" "$RESET"
        printf 'Press Enter to return...'; IFS= read -r _ || true
    fi
    tty_enter
}

ssh_collect_local_addresses() {
    local ipbin="${IP_BIN:-$(command -v ip 2>/dev/null || true)}" addr
    SSH_LOCAL_ADDRS=()
    if [[ -n $ipbin ]]; then
        while IFS= read -r addr; do
            [[ -n $addr ]] || continue
            case $addr in 127.*|169.254.*|fe80:*|::1) continue ;; esac
            SSH_LOCAL_ADDRS+=("$addr")
        done < <(LC_ALL=C "$ipbin" -o -4 addr show up scope global 2>/dev/null | awk '{split($4,a,"/"); print a[1]}'
                  LC_ALL=C "$ipbin" -o -6 addr show up scope global 2>/dev/null | awk '{split($4,a,"/"); print a[1]}')
    fi
    if (( ${#SSH_LOCAL_ADDRS[@]} == 0 )) && have hostname; then
        while read -r addr; do
            [[ -n $addr ]] || continue
            case $addr in 127.*|169.254.*|fe80:*|::1) continue ;; esac
            SSH_LOCAL_ADDRS+=("$addr")
        done < <(hostname -I 2>/dev/null | tr ' ' '\n' | awk 'NF && !seen[$0]++')
    fi
}

ssh_count_authorized_keys() {
    local file="$HOME/.ssh/authorized_keys"
    SSH_AUTHORIZED_COUNT=0
    [[ -r $file ]] || return 0
    SSH_AUTHORIZED_COUNT="$(awk 'NF && $1 !~ /^#/ {n++} END {print n+0}' "$file" 2>/dev/null)"
    [[ $SSH_AUTHORIZED_COUNT =~ ^[0-9]+$ ]] || SSH_AUTHORIZED_COUNT=0
}

ssh_refresh() {
    ssh_detect_service
    ssh_collect_sessions
    ssh_collect_local_addresses
    ssh_count_authorized_keys
    SSH_LAST_SCAN=$SECONDS
}

ssh_service_change() { # start|stop|enable|disable
    local action=$1 description cmdrc=0 operation_help="" service="$SSH_SERVICE_UNIT"
    [[ -n $SSH_SERVICE_MANAGER && -n $service ]] || {
        STATUS_MSG="${YELLOW}No supported SSH service manager was found${RESET}"; MSG_UNTIL=$((SECONDS + 6)); return 1;
    }
    case $action in
        start) [[ $SSH_SERVER_STATE == ACTIVE ]] && return 0; description="Start the SSH server? Remote users may be able to log in to this computer." ;;
        stop) description="Stop the SSH server? Existing incoming SSH sessions may be disconnected." ;;
        enable|unmask-enable) description="Enable the SSH server at boot? It will start automatically." ;;
        disable) description="Disable automatic SSH server startup at boot?" ;;
        *) return 1 ;;
    esac
    tty_leave
    ask_yes_no "$description" n
    if [[ $REPLY == y ]]; then
        printf '\n%sSSH service: %s %s (%s)%s\n' "$PINK" "$action" "$service" "$SSH_SERVICE_MANAGER" "$RESET"
        case "$SSH_SERVICE_MANAGER:$action" in
            systemd:unmask-enable)
                ssh_run_privileged "$SSH_SYSTEMCTL_BIN" unmask "$service"; cmdrc=$?
                (( cmdrc == 0 )) && { ssh_run_privileged "$SSH_SYSTEMCTL_BIN" enable "$service"; cmdrc=$?; } ;;
            systemd:start)
                if [[ $SSH_BOOT_STATE == MASKED ]]; then
                    ssh_run_privileged "$SSH_SYSTEMCTL_BIN" unmask "$service"; cmdrc=$?
                fi
                (( cmdrc == 0 )) && { ssh_run_privileged "$SSH_SYSTEMCTL_BIN" start "$service"; cmdrc=$?; } ;;
            systemd:*) ssh_run_privileged "$SSH_SYSTEMCTL_BIN" "$action" "$service"; cmdrc=$? ;;
            openrc:start|openrc:stop) ssh_run_privileged "$SSH_RC_SERVICE_BIN" "$service" "$action"; cmdrc=$? ;;
            openrc:enable) ssh_run_privileged "$SSH_RC_UPDATE_BIN" add "$service" default; cmdrc=$? ;;
            openrc:disable) ssh_run_privileged "$SSH_RC_UPDATE_BIN" del "$service" default; cmdrc=$? ;;
            service:start|service:stop) ssh_run_privileged "$SSH_SERVICE_BIN" "$service" "$action"; cmdrc=$? ;;
            service:enable)
                if [[ -n $SSH_CHKCONFIG_BIN ]]; then ssh_run_privileged "$SSH_CHKCONFIG_BIN" "$service" on; cmdrc=$?
                elif [[ -n $SSH_UPDATE_RC_D_BIN ]]; then ssh_run_privileged "$SSH_UPDATE_RC_D_BIN" "$service" defaults; cmdrc=$?
                else cmdrc=127; fi ;;
            service:disable)
                if [[ -n $SSH_CHKCONFIG_BIN ]]; then ssh_run_privileged "$SSH_CHKCONFIG_BIN" "$service" off; cmdrc=$?
                elif [[ -n $SSH_UPDATE_RC_D_BIN ]]; then ssh_run_privileged "$SSH_UPDATE_RC_D_BIN" -f "$service" remove; cmdrc=$?
                else cmdrc=127; fi ;;
        esac
        if (( cmdrc == 0 )); then
            printf '\n%sSSH service command completed.%s\n' "$GREEN" "$RESET"
        elif (( cmdrc == 127 )); then
            printf '\n%sRequired privilege/service command is unavailable for this operation.%s\n' "$RED" "$RESET"
        else
            printf '\n%sSSH service operation failed (exit %s).%s\n' "$RED" "$cmdrc" "$RESET"
        fi
    else
        cmdrc=1
        printf '\n%sCancelled. No SSH service changes were made.%s\n' "$YELLOW" "$RESET"
    fi
    printf '\nPress Enter to return to Sakura NetScope...'
    IFS= read -r _ || true
    tty_enter
    # A synchronous service command can return before the listener is visible.
    if [[ $action == start || $action == stop ]]; then sleep 0.25; fi
    ssh_refresh
    SSH_LAST_ACTION_RC=$cmdrc
    (( cmdrc == 0 ))
}

ssh_launch_separate_terminal() { # label host user port; each call gets its own terminal window
    [[ -n $SSH_CLIENT_BIN ]] || return 1
    local label=$1 host=$2 user=$3 port=${4:-} term title session_dir wrapper old_umask arg
    local -a ssh_args=(-o ConnectTimeout=10)
    [[ -n $port ]] && ssh_args+=(-p "$port")
    [[ $host == *:* ]] && host="[$host]"
    local destination=$host
    [[ -n $user ]] && destination="$user@$host"
    ssh_args+=("$destination")

    session_dir="$CONF_DIR/ssh-sessions"
    mkdir -m 700 -p -- "$session_dir" 2>/dev/null || return 1
    chmod 700 -- "$session_dir" 2>/dev/null || :
    old_umask=$(umask); umask 077
    wrapper=$(mktemp "$session_dir/session.XXXXXX.sh") || { umask "$old_umask"; return 1; }
    {
        printf '#!/usr/bin/env bash\n'
        printf 'SSH_CLIENT_BIN=%q\n' "$SSH_CLIENT_BIN"
        printf 'SSH_ARGS=('; for arg in "${ssh_args[@]}"; do printf ' %q' "$arg"; done; printf ' )\n'
        printf '\n'
        printf 'printf "\\033]2;SSH — %s\\007"\n' "${label//%/%%}"
        printf '"$SSH_CLIENT_BIN" "${SSH_ARGS[@]}"\n'
        printf 'rc=$?\n'
        printf 'printf "\\n\\033[1;36mSSH session ended (exit %%s).\\033[0m\\n" "$rc"\n'
        printf 'read -r -p "Press Enter to close this SSH terminal... " _\n'
        printf 'rm -f -- "$0" 2>/dev/null || :\n'
        printf 'exit "$rc"\n'
    } > "$wrapper" || { rm -f -- "$wrapper"; umask "$old_umask"; return 1; }
    chmod 700 -- "$wrapper" 2>/dev/null || :
    umask "$old_umask"
    title="SSH - $label"
    if have kitty; then
        nohup kitty --title "$title" "$wrapper" >/dev/null 2>&1 </dev/null &
    elif have ghostty; then
        nohup ghostty --title "$title" -e "$wrapper" >/dev/null 2>&1 </dev/null &
    elif have foot; then
        nohup foot --title "$title" "$wrapper" >/dev/null 2>&1 </dev/null &
    elif have alacritty; then
        nohup alacritty --title "$title" -e "$wrapper" >/dev/null 2>&1 </dev/null &
    elif have wezterm; then
        nohup wezterm start --always-new-process -- "$wrapper" >/dev/null 2>&1 </dev/null &
    elif have konsole; then
        nohup konsole --separate -p "tabtitle=$title" -e "$wrapper" >/dev/null 2>&1 </dev/null &
    elif have gnome-terminal; then
        nohup gnome-terminal --title="$title" -- "$wrapper" >/dev/null 2>&1 </dev/null &
    elif have xfce4-terminal; then
        nohup xfce4-terminal --disable-server --title="$title" --command="$wrapper" >/dev/null 2>&1 </dev/null &
    elif have mate-terminal; then
        nohup mate-terminal --title="$title" -- "$wrapper" >/dev/null 2>&1 </dev/null &
    elif have tilix; then
        nohup tilix --new-window --title="$title" -e "$wrapper" >/dev/null 2>&1 </dev/null &
    elif have xterm; then
        nohup xterm -T "$title" -e "$wrapper" >/dev/null 2>&1 </dev/null &
    elif have urxvt; then
        nohup urxvt -title "$title" -e "$wrapper" >/dev/null 2>&1 </dev/null &
    elif have kgx; then
        nohup kgx --title="$title" -- "$wrapper" >/dev/null 2>&1 </dev/null &
    elif have ptyxis; then
        nohup ptyxis --new-window --title="$title" -- "$wrapper" >/dev/null 2>&1 </dev/null &
    elif have x-terminal-emulator; then
        nohup x-terminal-emulator -T "$title" -e "$wrapper" >/dev/null 2>&1 </dev/null &
    elif have st; then
        nohup st -t "$title" -e "$wrapper" >/dev/null 2>&1 </dev/null &
    else
        rm -f -- "$wrapper"
        return 2
    fi
    SSH_LAUNCH_PID=$!
    return 0
}

ssh_connect_from_history() {
    local idx=$1 host user port label
    (( idx >= 0 && idx < ${#SSH_HISTORY_HOST[@]} )) || return 1
    host=${SSH_HISTORY_HOST[idx]}; user=${SSH_HISTORY_USER[idx]}; port=${SSH_HISTORY_PORT[idx]}
    [[ $port == - ]] && port=""
    label=${SSH_HISTORY_CUSTOM[idx]}
    [[ -n $label ]] || label="${user:+$user@}$host"
    if ssh_launch_separate_terminal "$label" "$host" "$user" "$port"; then
        ssh_history_add "$host" "$user" "$port"
        STATUS_MSG="${GREEN}Opened a separate SSH terminal for ${label}${RESET}"; MSG_UNTIL=$((SECONDS + 5))
        return 0
    else
        local launch_rc=$?
        if (( launch_rc == 2 )); then
            STATUS_MSG="${YELLOW}No supported terminal emulator found; opening SSH in this terminal${RESET}"; MSG_UNTIL=$((SECONDS + 5))
            ssh_connect_prompt "$host" "$user" "$port"
            return $?
        fi
        STATUS_MSG="${RED}Could not create a separate SSH terminal${RESET}"; MSG_UNTIL=$((SECONDS + 5))
        return 1
    fi
}

ssh_connect_prompt() { # optional preset host user port; uses normal OpenSSH config and auth
    local host=${1:-} user=${2:-} port=${3:-} destination rc history_host
    local preset=0
    local -a ssh_args=(-o ConnectTimeout=10)
    [[ -n $host ]] && preset=1
    if [[ -z $SSH_CLIENT_BIN ]]; then
        STATUS_MSG="${YELLOW}OpenSSH client is not installed (ssh command unavailable)${RESET}"; MSG_UNTIL=$((SECONDS + 6)); return 1
    fi
    tty_leave
    printf '%sSakura NetScope — SSH connection%s\n\n' "$PINK" "$RESET"
    if (( ! preset )); then
        printf 'Host or SSH config alias: '; IFS= read -r host || host=""
        if [[ ! $host =~ ^[A-Za-z0-9._:-]+$ ]]; then
            printf '\n%sInvalid host or SSH alias.%s\n' "$RED" "$RESET"
            printf 'Press Enter to return...'; IFS= read -r _ || true; tty_enter; return 1
        fi
        printf 'Username (empty = current SSH default): '; IFS= read -r user || user=""
        if [[ -n $user && ! $user =~ ^[A-Za-z0-9._-]+$ ]]; then
            printf '\n%sInvalid SSH username.%s\n' "$RED" "$RESET"
            printf 'Press Enter to return...'; IFS= read -r _ || true; tty_enter; return 1
        fi
        printf 'Port (blank = SSH config/default): '; IFS= read -r port || port=""
    fi
    if [[ ! $host =~ ^[A-Za-z0-9._:-]+$ || $host == -* ]]; then
        printf '\n%sInvalid host or SSH config alias.%s\n' "$RED" "$RESET"
        printf 'Press Enter to return...'; IFS= read -r _ || true; tty_enter; return 1
    fi
    if [[ -n $user && ( ! $user =~ ^[A-Za-z0-9._-]+$ || $user == -* ) ]]; then
        printf '\n%sInvalid SSH username.%s\n' "$RED" "$RESET"
        printf 'Press Enter to return...'; IFS= read -r _ || true; tty_enter; return 1
    fi
    if [[ -n $port ]]; then
        if [[ ! $port =~ ^[0-9]{1,5}$ ]] || (( 10#$port < 1 || 10#$port > 65535 )); then
            printf '\n%sInvalid SSH port (use 1-65535).%s\n' "$RED" "$RESET"
            printf 'Press Enter to return...'; IFS= read -r _ || true; tty_enter; return 1
        fi
        ssh_args+=(-p "$port")
    fi
    [[ $host == *:* ]] && host="[$host]"
    destination=$host
    [[ -n $user ]] && destination="$user@$host"
    if [[ -n $port ]]; then printf '\n%sConnecting to %s:%s...%s\n' "$CYAN" "$destination" "$port" "$RESET"
    else printf '\n%sConnecting to %s using SSH config/default port...%s\n' "$CYAN" "$destination" "$RESET"; fi
    printf '%sHost verification and authentication use your normal OpenSSH configuration, keys and agent. Passwords are never saved by NetScope.%s\n\n' "$GRAY" "$RESET"
    "$SSH_CLIENT_BIN" "${ssh_args[@]}" "$destination"
    rc=$?
    printf '\n%sSSH session ended (exit %s).%s\n' "$CYAN" "$rc" "$RESET"
    history_host=$host
    if [[ $history_host == \[*\] ]]; then history_host=${history_host:1:${#history_host}-2}; fi
    (( rc == 0 )) && ssh_history_add "$history_host" "$user" "$port"
    printf 'Press Enter to return to Sakura NetScope...'; IFS= read -r _ || true
    tty_enter
    ssh_refresh
    return "$rc"
}

ssh_backup_generated_key() { # private-key path; make an optional encrypted backup only
    local keypath=$1 gpg_bin dest base rc old_gpg_tty
    (( SSH_KEY_BACKUP )) || return 0
    gpg_bin="$(command -v gpg 2>/dev/null || true)"
    if [[ -z $gpg_bin ]]; then
        printf '\n%sGPG is unavailable; the original key is safe in ~/.ssh, no backup was made.%s\n' "$YELLOW" "$RESET"
        return 1
    fi
    if ! mkdir -m 700 -p -- "$SSH_KEY_VAULT_DIR"; then
        printf '\n%sCould not create the private-key backup directory.%s\n' "$RED" "$RESET"
        return 1
    fi
    chmod 700 -- "$SSH_KEY_VAULT_DIR" 2>/dev/null || :
    base=${keypath##*/}
    dest="$SSH_KEY_VAULT_DIR/$base.gpg"
    [[ -e $dest ]] && dest="$SSH_KEY_VAULT_DIR/${base}-$(date +%Y%m%d-%H%M%S).gpg"
    old_gpg_tty=${GPG_TTY:-}
    GPG_TTY="$(tty 2>/dev/null || true)"; export GPG_TTY
    printf '\n%sCreating an encrypted GPG/AES-256 backup. Enter a strong backup passphrase in GPG.%s\n' "$CYAN" "$RESET"
    "$gpg_bin" --no-symkey-cache --symmetric --cipher-algo AES256 --output "$dest" "$keypath"
    rc=$?
    if [[ -n $old_gpg_tty ]]; then GPG_TTY=$old_gpg_tty; export GPG_TTY; else unset GPG_TTY; fi
    if (( rc == 0 )) && [[ -s $dest ]]; then
        chmod 600 -- "$dest" 2>/dev/null || :
        printf '%sEncrypted backup saved:%s %s\n' "$GREEN" "$RESET" "$dest"
        printf '%sThe original OpenSSH key remains in ~/.ssh and is not moved.%s\n' "$GRAY" "$RESET"
        return 0
    fi
    rm -f -- "$dest" 2>/dev/null || :
    printf '%sEncrypted backup failed; the original key remains unchanged.%s\n' "$YELLOW" "$RESET"
    return 1
}

ssh_generate_key() {
    local keydir="$HOME/.ssh" keypath="$HOME/.ssh/id_ed25519" comment rc=1 suffix=1
    [[ -n $SSH_KEYGEN_BIN ]] || { STATUS_MSG="${YELLOW}ssh-keygen is unavailable${RESET}"; MSG_UNTIL=$((SECONDS + 5)); return 1; }
    if [[ -e $keypath || -e $keypath.pub ]]; then
        keypath="$HOME/.ssh/id_ed25519_sakura"
        while [[ -e $keypath || -e $keypath.pub ]]; do keypath="$HOME/.ssh/id_ed25519_sakura_$suffix"; ((suffix+=1)); done
    fi
    comment="${USER:-user}@$(hostname -s 2>/dev/null || hostname 2>/dev/null || printf device)"
    tty_leave
    ask_yes_no "Generate a new Ed25519 SSH key at $keypath? Existing keys will not be changed." n
    if [[ $REPLY == y ]]; then
        if [[ ! -d $keydir ]] && ! mkdir -m 700 -p -- "$keydir"; then
            printf '%sCould not prepare %s%s\n' "$RED" "$keydir" "$RESET"; rc=1
        else
            printf '\n%sGenerating an Ed25519 key. You may set a passphrase when prompted.%s\n' "$PINK" "$RESET"
            "$SSH_KEYGEN_BIN" -t ed25519 -a 64 -C "$comment" -f "$keypath"; rc=$?
        fi
        if (( rc == 0 )); then
            printf '\n%sPublic key: %s.pub%s\n' "$GREEN" "$keypath" "$RESET"
            ssh_backup_generated_key "$keypath" || true
        else printf '\n%sKey generation failed (exit %s).%s\n' "$RED" "$rc" "$RESET"; fi
    else printf '\n%sCancelled. No key was created.%s\n' "$YELLOW" "$RESET"; fi
    printf '\nPress Enter to return to Sakura NetScope...'; IFS= read -r _ || true
    tty_enter
    ssh_refresh
}

# --- SSH convenience, key/access management and safe server setup ----------
ssh_copy_to_clipboard() { # text -> clipboard; never writes to disk
    local value=$1
    if have wl-copy; then printf '%s' "$value" | wl-copy 2>/dev/null
    elif have xclip; then printf '%s' "$value" | xclip -selection clipboard >/dev/null 2>&1
    elif have xsel; then printf '%s' "$value" | xsel --clipboard --input >/dev/null 2>&1
    else return 1
    fi
}

ssh_quick_connect() {
    local idx choice addr host command uri user="${USER:-$(id -un 2>/dev/null || printf user)}" port=${SSH_SERVER_PORT:-22}
    tty_leave
    printf '%sSakura NetScope — Quick Connect%s\n\n' "$PINK" "$RESET"
    if (( PRIVACY )); then
        printf '%sPrivacy mode is ON. Local addresses are hidden; press p in SSH Control to reveal them.%s\n' "$YELLOW" "$RESET"
        printf '\nPress Enter to return...'; IFS= read -r _ || true; tty_enter; return 0
    fi
    ssh_collect_local_addresses
    if (( ${#SSH_LOCAL_ADDRS[@]} == 0 )); then
        printf '%sNo active LAN address was found. Check that Wi-Fi/Ethernet is connected.%s\n' "$YELLOW" "$RESET"
        printf '\nPress Enter to return...'; IFS= read -r _ || true; tty_enter; return 1
    fi
    printf 'SSH server: %s  |  Port: %s  |  User: %s\n' "$SSH_SERVER_STATE" "$port" "$user"
    printf 'The SSH server must be running before another device can connect.\n\n'
    for ((idx=0; idx<${#SSH_LOCAL_ADDRS[@]}; idx++)); do printf '  %d) %s\n' "$((idx+1))" "${SSH_LOCAL_ADDRS[idx]}"; done
    printf '\nChoose an address (1-%d, Enter to cancel): ' "${#SSH_LOCAL_ADDRS[@]}"
    IFS= read -r choice || choice=""
    [[ $choice =~ ^[0-9]+$ ]] && (( choice >= 1 && choice <= ${#SSH_LOCAL_ADDRS[@]} )) || { tty_enter; return 1; }
    addr=${SSH_LOCAL_ADDRS[choice-1]}
    host=$addr; [[ $host == *:* ]] && host="[$host]"
    command="ssh -p $port $user@$host"
    uri="ssh://$user@$host:$port"
    printf '\n%sConnection command:%s\n  %s\n' "$GREEN" "$RESET" "$command"
    printf '\n%s  c  Copy command to clipboard%s\n' "$CYAN" "$RESET"
    printf '%s  q  Display QR code%s\n' "$CYAN" "$RESET"
    printf '%s  b  Both (copy + QR)%s\n' "$CYAN" "$RESET"
    printf '%s  Enter  Return%s\n\nAction: ' "$GRAY" "$RESET"
    IFS= read -r choice || choice=""
    case ${choice,,} in
        c|b)
            if ssh_copy_to_clipboard "$command"; then printf '%s✓ Connection command copied.%s\n' "$GREEN" "$RESET"
            else printf '%sClipboard utility not found (install wl-clipboard, xclip or xsel).%s\n' "$YELLOW" "$RESET"; fi ;;
    esac
    case ${choice,,} in
        q|b)
            if [[ -n $SSH_QRENCODE_BIN ]]; then
                printf '\n%sScan this SSH address:%s\n' "$PINK" "$RESET"
                "$SSH_QRENCODE_BIN" -t ANSIUTF8 -m 1 "$uri" 2>/dev/null || "$SSH_QRENCODE_BIN" -t ANSI "$uri" 2>/dev/null || printf '%sQR rendering failed in this terminal.%s\n' "$YELLOW" "$RESET"
            else printf '\n%sqrencode is not installed. Install it to display QR codes.%s\n' "$YELLOW" "$RESET"; fi ;;
    esac
    printf '\n%sThe QR contains the address only, never a password or private key.%s\n' "$GRAY" "$RESET"
    printf 'Press Enter to return...'; IFS= read -r _ || true
    tty_enter
}

ssh_key_list_files() {
    local f i=0 fp
    [[ -n $SSH_KEYGEN_BIN ]] || { printf '%sssh-keygen is unavailable; fingerprints cannot be calculated.%s\n' "$YELLOW" "$RESET"; return 1; }
    shopt -s nullglob
    local -a pubs=("$HOME"/.ssh/*.pub)
    shopt -u nullglob
    if (( ${#pubs[@]} == 0 )); then printf '%sNo public keys found in ~/.ssh.%s\n' "$YELLOW" "$RESET"; return 0; fi
    for f in "${pubs[@]}"; do
        fp="$("$SSH_KEYGEN_BIN" -lf "$f" 2>/dev/null | awk 'NR==1 {print $2}')"
        if (( PRIVACY )); then printf '  %d) key details hidden by privacy mode\n' "$((++i))"
        else printf '  %d) %-28s %s\n' "$((++i))" "${f##*/}" "${fp:-fingerprint unavailable}"; fi
    done
}

ssh_choose_public_key() { # sets SSH_SELECTED_PUBLIC_KEY
    local -a pubs=() f choice
    shopt -s nullglob; pubs=("$HOME"/.ssh/*.pub); shopt -u nullglob
    SSH_SELECTED_PUBLIC_KEY=""
    (( ${#pubs[@]} > 0 )) || { printf '%sNo public keys found in ~/.ssh.%s\n' "$YELLOW" "$RESET"; return 1; }
    local i=0
    for f in "${pubs[@]}"; do
        if (( PRIVACY )); then printf '  %d) key details hidden\n' "$((++i))"
        else printf '  %d) %s\n' "$((++i))" "${f##*/}"; fi
    done
    printf 'Select key (1-%d): ' "${#pubs[@]}"; IFS= read -r choice || choice=""
    [[ $choice =~ ^[0-9]+$ ]] && (( choice >= 1 && choice <= ${#pubs[@]} )) || return 1
    SSH_SELECTED_PUBLIC_KEY=${pubs[choice-1]}
    return 0
}

ssh_generate_key_from_manager() {
    local keydir="$HOME/.ssh" keypath="$HOME/.ssh/id_ed25519" comment suffix=1
    [[ -n $SSH_KEYGEN_BIN ]] || { printf '%sssh-keygen is unavailable.%s\n' "$YELLOW" "$RESET"; return 1; }
    if [[ -e $keypath || -e $keypath.pub ]]; then
        keypath="$HOME/.ssh/id_ed25519_sakura"
        while [[ -e $keypath || -e $keypath.pub ]]; do keypath="$HOME/.ssh/id_ed25519_sakura_$suffix"; ((suffix+=1)); done
    fi
    comment="${USER:-user}@$(hostname -s 2>/dev/null || hostname 2>/dev/null || printf device)"
    mkdir -m 700 -p -- "$keydir" || return 1; chmod 700 "$keydir" 2>/dev/null || :
    printf 'A new Ed25519 key will be created at:\n  %s\n' "$keypath"
    printf 'You can set a passphrase when ssh-keygen asks.\n'
    ask_yes_no "Generate this key?" n
    [[ $REPLY == y ]] || { printf '%sCancelled.%s\n' "$YELLOW" "$RESET"; return 0; }
    "$SSH_KEYGEN_BIN" -t ed25519 -a 64 -C "$comment" -f "$keypath" || return 1
    chmod 600 "$keypath" 2>/dev/null || :; chmod 644 "$keypath.pub" 2>/dev/null || :
    printf '\n%s✓ Public key created: %s.pub%s\n' "$GREEN" "$keypath" "$RESET"
    ssh_backup_generated_key "$keypath" || true
}

ssh_copy_public_key_action() {
    [[ -n $SSH_KEYGEN_BIN ]] || { printf '%sssh-keygen is unavailable.%s\n' "$YELLOW" "$RESET"; return 1; }
    ssh_choose_public_key || return 1
    if ssh_copy_to_clipboard "$(cat -- "$SSH_SELECTED_PUBLIC_KEY")"; then
        printf '%s✓ Public key copied to clipboard:%s %s\n' "$GREEN" "$RESET" "$SSH_SELECTED_PUBLIC_KEY"
    else
        if (( PRIVACY )); then printf '%sClipboard utility not found. Turn off privacy mode to reveal the public key.%s\n' "$YELLOW" "$RESET"
        else printf '%sClipboard utility not found. Public key follows:%s\n%s\n' "$YELLOW" "$RESET" "$(cat -- "$SSH_SELECTED_PUBLIC_KEY")"; fi
    fi
}

ssh_install_public_key_remote() {
    local pub host user port dest
    [[ -n $SSH_COPY_ID_BIN ]] || { printf '%sssh-copy-id is unavailable; install the OpenSSH client utilities package.%s\n' "$YELLOW" "$RESET"; return 1; }
    ssh_choose_public_key || return 1; pub=$SSH_SELECTED_PUBLIC_KEY
    printf 'Remote host/IP: '; IFS= read -r host || host=""
    [[ $host =~ ^[A-Za-z0-9._:%-]+$ && $host != -* ]] || { printf '%sInvalid host.%s\n' "$RED" "$RESET"; return 1; }
    printf 'Remote username: '; IFS= read -r user || user=""
    [[ $user =~ ^[A-Za-z0-9._-]+$ && $user != -* ]] || { printf '%sInvalid username.%s\n' "$RED" "$RESET"; return 1; }
    printf 'Remote SSH port [22]: '; IFS= read -r port || port=""
    [[ -n $port ]] || port=22
    [[ $port =~ ^[0-9]{1,5}$ ]] && (( 10#$port >= 1 && 10#$port <= 65535 )) || { printf '%sInvalid port.%s\n' "$RED" "$RESET"; return 1; }
    [[ $host == *:* ]] && host="[$host]"
    dest="$user@$host"
    printf '\nThe remote host will prompt for its normal password or key authentication. NetScope never stores it.\n'
    "$SSH_COPY_ID_BIN" -i "$pub" -p "$port" -o ConnectTimeout=10 "$dest"
}

ssh_authorized_key_parse() { # line -> SSH_AK_TYPE / SSH_AK_DATA / SSH_AK_COMMENT
    local raw=$1; local -a fields=(); local j
    SSH_AK_TYPE=""; SSH_AK_DATA=""; SSH_AK_COMMENT=""
    read -r -a fields <<< "$raw"
    for (( j=0; j+1<${#fields[@]}; j++ )); do
        if [[ ${fields[j]} =~ ^(ssh-|ecdsa-|sk-) ]] && [[ ${fields[j+1]} =~ ^[A-Za-z0-9+/=]+$ ]]; then
            SSH_AK_TYPE=${fields[j]}; SSH_AK_DATA=${fields[j+1]}
            (( j+2 < ${#fields[@]} )) && SSH_AK_COMMENT="${fields[*]:j+2}"
            return 0
        fi
    done
    return 1
}

ssh_authorized_add_device() {
    local keydir="$HOME/.ssh" file="$HOME/.ssh/authorized_keys" input tmp backup label keycheck
    printf '%sPaste the complete public key from the device that should be allowed to connect:%s\n' "$PINK" "$RESET"
    printf '%sOn that device, run: cat ~/.ssh/id_ed25519.pub%s\n' "$GRAY" "$RESET"
    printf 'Public key: '; IFS= read -r input || input=""
    [[ -n $input ]] || { printf '%sNo key supplied.%s\n' "$YELLOW" "$RESET"; return 1; }
    ssh_authorized_key_parse "$input" || { printf '%sThis does not look like a supported SSH public key.%s\n' "$RED" "$RESET"; return 1; }
    [[ -n $SSH_AK_TYPE && -n $SSH_AK_DATA ]] || return 1
    [[ -n $SSH_KEYGEN_BIN ]] || { printf '%sssh-keygen is required to validate public keys safely.%s\n' "$YELLOW" "$RESET"; return 1; }
    keycheck="$(mktemp "${TMPDIR:-/tmp}/sakura-public-key-check.XXXXXX")" || return 1
    chmod 600 "$keycheck" 2>/dev/null || :
    printf '%s %s\n' "$SSH_AK_TYPE" "$SSH_AK_DATA" > "$keycheck"
    if ! "$SSH_KEYGEN_BIN" -lf "$keycheck" >/dev/null 2>&1; then
        rm -f -- "$keycheck"
        printf '%sThe supplied public key failed OpenSSH validation; nothing was changed.%s\n' "$RED" "$RESET"
        return 1
    fi
    rm -f -- "$keycheck"
    printf 'Optional device name (e.g. phone, work-laptop; blank keeps the key comment): '
    IFS= read -r label || label=""
    if [[ -n $label ]]; then
        [[ $label =~ ^[A-Za-z0-9._\ -]{1,32}$ ]] || { printf '%sInvalid device name. Use up to 32 simple ASCII characters.%s\n' "$RED" "$RESET"; return 1; }
        SSH_AK_COMMENT=$label
    fi
    if [[ -L $keydir || -L $file ]]; then
        printf '%sRefusing to modify a symbolic-link .ssh/authorized_keys path for safety.%s\n' "$RED" "$RESET"; return 1
    fi
    if [[ -r $file ]] && grep -Fq -- "$SSH_AK_DATA" "$file"; then
        printf '%sThis public key is already present in authorized_keys.%s\n' "$YELLOW" "$RESET"; return 0
    fi
    ask_yes_no "Allow this public key to log in to this device?" n
    [[ $REPLY == y ]] || { printf '%sCancelled; no access was added.%s\n' "$YELLOW" "$RESET"; return 0; }
    mkdir -m 700 -p -- "$keydir" || return 1
    chmod 700 "$keydir" 2>/dev/null || :
    mkdir -m 700 -p -- "$CONF_DIR" || return 1
    if [[ -e $file ]]; then
        backup="$CONF_DIR/authorized_keys-backup-$(date +%Y%m%d-%H%M%S)-add.bak"
        cp -p -- "$file" "$backup" || { printf '%sCould not create a backup; no change made.%s\n' "$RED" "$RESET"; return 1; }
        chmod 600 "$backup" 2>/dev/null || :
    fi
    tmp="$(mktemp "${file}.tmp.XXXXXX")" || return 1
    if [[ -f $file ]]; then cat -- "$file" > "$tmp" || { rm -f -- "$tmp"; return 1; }; fi
    printf '%s %s %s\n' "$SSH_AK_TYPE" "$SSH_AK_DATA" "$SSH_AK_COMMENT" >> "$tmp"
    chmod 600 "$tmp"; mv -f -- "$tmp" "$file" || { rm -f -- "$tmp"; return 1; }
    printf '%s✓ Device key added to authorized_keys.%s\n' "$GREEN" "$RESET"
    [[ -n ${backup:-} ]] && printf 'Backup: %s\n' "$backup"
    return 0
}

ssh_authorized_devices_manager() {
    local file="$HOME/.ssh/authorized_keys" line n=0 tmp fp choice sel backup removed=0
    local -a line_numbers=() labels=() fingerprints=()
    printf '%sIncoming access — authorized devices%s\n' "$PINK" "$RESET"
    [[ -n $SSH_KEYGEN_BIN ]] || { printf '%sssh-keygen is unavailable; install OpenSSH key utilities first.%s\n' "$YELLOW" "$RESET"; return 1; }
    if [[ ! -r $file ]]; then printf '%sNo authorized_keys file exists. No public-key device has been granted access yet.%s\n' "$GRAY" "$RESET"; return 0; fi
    tmp="$(mktemp "${TMPDIR:-/tmp}/sakura-authorized-key.XXXXXX")" || return 1
    chmod 600 "$tmp" 2>/dev/null || :
    while IFS= read -r line || [[ -n $line ]]; do
        ((n+=1)); [[ -n $line && $line != \#* ]] || continue
        if ssh_authorized_key_parse "$line"; then
            printf '%s %s %s\n' "$SSH_AK_TYPE" "$SSH_AK_DATA" "$SSH_AK_COMMENT" > "$tmp"
            fp="$("$SSH_KEYGEN_BIN" -lf "$tmp" 2>/dev/null | awk 'NR==1 {print $2}')"
            labels+=("${SSH_AK_COMMENT:-no comment}"); fingerprints+=("${fp:-unknown fingerprint}"); line_numbers+=("$n")
        else
            labels+=("unrecognized key line $n"); fingerprints+=("not parsed"); line_numbers+=("$n")
        fi
    done < "$file"
    rm -f -- "$tmp"
    if (( ${#line_numbers[@]} == 0 )); then printf '%sNo active public keys found in authorized_keys.%s\n' "$GRAY" "$RESET"; return 0; fi
    for ((n=0; n<${#line_numbers[@]}; n++)); do
        if (( PRIVACY )); then printf '  %d) line %-4s device details hidden\n' "$((n+1))" "${line_numbers[n]}"
        else printf '  %d) line %-4s %-24.24s %s\n' "$((n+1))" "${line_numbers[n]}" "${labels[n]}" "${fingerprints[n]}"; fi
    done
    printf '\nEnter a row number to revoke, or press Enter to return: '; IFS= read -r choice || choice=""
    [[ $choice =~ ^[0-9]+$ ]] && (( choice >= 1 && choice <= ${#line_numbers[@]} )) || return 0
    sel=$((choice-1))
    if (( PRIVACY )); then printf '\nSelected authorized key line %s (details hidden).\n' "${line_numbers[sel]}"
    else printf '\nSelected: %s (%s)\n' "${labels[sel]}" "${fingerprints[sel]}"; fi
    ask_yes_no "Revoke this key and remove it from authorized_keys?" n
    [[ $REPLY == y ]] || { printf '%sNo access was changed.%s\n' "$YELLOW" "$RESET"; return 0; }
    mkdir -m 700 -p -- "$CONF_DIR" || return 1
    backup="$(mktemp "$CONF_DIR/authorized_keys-backup.XXXXXX.bak")" || return 1
    cp -p -- "$file" "$backup" || { rm -f -- "$backup"; printf '%sCould not create a backup; nothing was changed.%s\n' "$RED" "$RESET"; return 1; }
    chmod 600 "$backup" 2>/dev/null || :
    tmp="$(mktemp "${file}.tmp.XXXXXX")" || return 1
    awk -v skip="${line_numbers[sel]}" 'NR != skip {print}' "$file" > "$tmp" || { rm -f -- "$tmp"; return 1; }
    chmod 600 "$tmp"; mv -f -- "$tmp" "$file" || { rm -f -- "$tmp"; return 1; }
    printf '%s✓ Access key revoked. Backup: %s%s\n' "$GREEN" "$backup" "$RESET"
}

ssh_key_access_manager() {
    local choice
    tty_leave
    while true; do
        printf '\033[2J\033[H%sSakura NetScope — Key & Access Manager%s\n\n' "$PINK" "$RESET"
        printf '  1) Generate a new Ed25519 key\n'
        printf '  2) List local public keys and fingerprints\n'
        printf '  3) Copy a public key to clipboard\n'
        printf '  4) Install a public key on a remote device (ssh-copy-id)\n'
        printf '  5) Add an authorized device (paste public key)\n'
        printf '  6) Manage/revoke incoming authorized devices\n'
        printf '  0) Return\n\nChoice: '
        IFS= read -r choice || choice=0
        case $choice in
            1) ssh_generate_key_from_manager; printf '\nPress Enter...'; IFS= read -r _ || : ;;
            2) ssh_key_list_files; printf '\nPress Enter...'; IFS= read -r _ || : ;;
            3) ssh_copy_public_key_action; printf '\nPress Enter...'; IFS= read -r _ || : ;;
            4) ssh_install_public_key_remote; printf '\nPress Enter...'; IFS= read -r _ || : ;;
            5) ssh_authorized_add_device; printf '\nPress Enter...'; IFS= read -r _ || : ;;
            6) ssh_authorized_devices_manager; printf '\nPress Enter...'; IFS= read -r _ || : ;;
            0|'') break ;;
            *) printf '%sUnknown choice.%s\n' "$YELLOW" "$RESET"; sleep 1 ;;
        esac
    done
    tty_enter
    ssh_refresh
}

ssh_security_value() { # effective sshd -T output + key -> value
    awk -v key="$2" '$1==key {print $2; exit}' <<< "$1"
}

ssh_security_audit() {
    local cfg="" permitroot passwordauth pubkey maxtries x11 port listen_report hostkey fp hostkey_list=""
    if [[ -z $SSH_SERVER_BIN ]]; then printf '%sOpenSSH server is not installed.%s\n' "$YELLOW" "$RESET"; return 1; fi
    cfg="$("$SSH_SERVER_BIN" -T 2>/dev/null || true)"
    if [[ -z $cfg ]]; then cfg="$(ssh_run_privileged "$SSH_SERVER_BIN" -T 2>/dev/null || true)"; fi
    if [[ -z $cfg ]]; then printf '%sCould not read effective sshd configuration. Check sshd -T manually.%s\n' "$YELLOW" "$RESET"; return 1; fi
    permitroot=$(ssh_security_value "$cfg" permitrootlogin); passwordauth=$(ssh_security_value "$cfg" passwordauthentication)
    pubkey=$(ssh_security_value "$cfg" pubkeyauthentication); maxtries=$(ssh_security_value "$cfg" maxauthtries)
    x11=$(ssh_security_value "$cfg" x11forwarding); port=$(ssh_security_value "$cfg" port)
    printf '%sEffective SSH security settings%s\n\n' "$PINK" "$RESET"
    printf '  PermitRootLogin       %-18s %s\n' "${permitroot:-unknown}" "$([[ $permitroot == no || $permitroot == prohibit-password ]] && printf '✓' || printf '! review')"
    printf '  PubkeyAuthentication  %-18s %s\n' "${pubkey:-unknown}" "$([[ $pubkey == yes ]] && printf '✓' || printf '! enable')"
    printf '  PasswordAuthentication %-17s %s\n' "${passwordauth:-unknown}" "$([[ $passwordauth == no ]] && printf '✓ key-only' || printf '! password login enabled')"
    printf '  MaxAuthTries          %-18s %s\n' "${maxtries:-unknown}" "$([[ $maxtries =~ ^[1-6]$ ]] && printf '✓' || printf '! consider 4')"
    printf '  X11Forwarding         %-18s %s\n' "${x11:-unknown}" "$([[ $x11 == no ]] && printf '✓' || printf '! review')"
    printf '  Port                  %s\n' "${port:-unknown}"
    listen_report=${SSH_LISTENERS:-not detected}
    (( PRIVACY )) && listen_report='hidden by privacy mode'
    printf '  Listen sockets        %s\n' "$listen_report"
    if (( PRIVACY )); then
        hostkey_list='hidden by privacy mode'
    elif [[ -n $SSH_KEYGEN_BIN ]]; then
        while IFS= read -r hostkey; do
            [[ -n $hostkey ]] || continue
            if [[ -r ${hostkey}.pub ]]; then
                fp="$("$SSH_KEYGEN_BIN" -lf "${hostkey}.pub" 2>/dev/null | awk 'NR==1 {print $2}')"
                [[ -n $fp ]] && hostkey_list+="${hostkey##*/}: $fp; "
            fi
        done < <(awk '$1=="hostkey" {print $2}' <<< "$cfg")
        [[ -n $hostkey_list ]] || hostkey_list='public host-key fingerprints unavailable'
    else hostkey_list='ssh-keygen unavailable'; fi
    printf '  Host key fingerprints %s\n' "$hostkey_list"
    local firewall='not detected / unknown' fwout
    if have ufw; then
        fwout="$(ufw status 2>/dev/null || true)"
        if grep -Eiq '^Status:[[:space:]]*active' <<< "$fwout"; then firewall='UFW active (review inbound SSH rule)'
        elif grep -Eiq '^Status:[[:space:]]*inactive' <<< "$fwout"; then firewall='UFW inactive'
        else firewall='UFW status unavailable (unknown)'; fi
    elif have firewall-cmd; then
        if fwout="$(firewall-cmd --state 2>/dev/null)"; then
            [[ $fwout == running ]] && firewall='firewalld running (review inbound SSH rule)' || firewall="firewalld: ${fwout:-unknown}"
        else firewall='firewalld state unavailable (unknown)'; fi
    fi
    printf '  Firewall              %s\n' "$firewall"
    printf '\n%sNetScope reports firewall state only; it never opens ports or changes firewall rules automatically.%s\n' "$GRAY" "$RESET"
    printf '%sThe safe baseline leaves PasswordAuthentication unchanged; disable it only after key login is verified.%s\n' "$GRAY" "$RESET"
}

ssh_reload_server_config() {
    case $SSH_SERVICE_MANAGER in
        systemd) ssh_run_privileged "$SSH_SYSTEMCTL_BIN" reload "$SSH_SERVICE_UNIT" ;;
        openrc) ssh_run_privileged "$SSH_RC_SERVICE_BIN" "$SSH_SERVICE_UNIT" reload ;;
        service) ssh_run_privileged "$SSH_SERVICE_BIN" "$SSH_SERVICE_UNIT" reload ;;
        *) return 1 ;;
    esac
}

ssh_apply_security_baseline() {
    local maincfg=/etc/ssh/sshd_config dropdir=/etc/ssh/sshd_config.d dropin=/etc/ssh/sshd_config.d/00-sakura-netscope.conf
    local stage backup old=0 valid=0 effective permitroot pubkey maxtries x11
    [[ -n $SSH_SERVER_BIN ]] || { printf '%sInstall OpenSSH server before applying a server profile.%s\n' "$YELLOW" "$RESET"; return 1; }
    if [[ ! -r $maincfg ]] || ! grep -Eiq '^[[:space:]]*Include[[:space:]]+/etc/ssh/sshd_config\.d/\*\.conf' "$maincfg"; then
        printf '%sThis system does not expose the standard sshd_config.d include. No file was changed.%s\n' "$YELLOW" "$RESET"
        printf 'Use the security audit and configure the equivalent directives in your SSH server configuration.\n'
        return 1
    fi
    mkdir -m 700 -p -- "$CONF_DIR" || return 1
    backup="$(mktemp "$CONF_DIR/sshd-dropin-backup.XXXXXX")" || return 1
    if ssh_run_privileged test -e "$dropin"; then
        old=1
        ssh_run_privileged cat "$dropin" > "$backup" || { rm -f -- "$backup"; printf '%sCould not back up the existing profile; no change made.%s\n' "$RED" "$RESET"; return 1; }
        chmod 600 "$backup" 2>/dev/null || :
    else
        rm -f -- "$backup"; backup=""
    fi
    stage="$(mktemp "${TMPDIR:-/tmp}/sakura-sshd-profile.XXXXXX")" || return 1
    cat > "$stage" <<'EOF'
# Managed by Sakura NetScope — safe SSH baseline
PermitRootLogin no
PubkeyAuthentication yes
PermitEmptyPasswords no
MaxAuthTries 4
LoginGraceTime 30
X11Forwarding no
EOF
    chmod 600 "$stage"
    if ! ssh_run_privileged install -d -m 755 "$dropdir" || ! ssh_run_privileged install -m 644 "$stage" "$dropin"; then
        rm -f -- "$stage"
        if (( old )); then ssh_run_privileged install -m 644 "$backup" "$dropin" || :
        else ssh_run_privileged rm -f -- "$dropin" || :; fi
        printf '%sCould not install the SSH profile; previous configuration restored where applicable.%s\n' "$RED" "$RESET"; return 1
    fi
    rm -f -- "$stage"
    if ! ssh_run_privileged "$SSH_SERVER_BIN" -t >/dev/null 2>&1; then valid=0
    else
        effective="$(ssh_run_privileged "$SSH_SERVER_BIN" -T 2>/dev/null || true)"
        permitroot=$(ssh_security_value "$effective" permitrootlogin); pubkey=$(ssh_security_value "$effective" pubkeyauthentication)
        maxtries=$(ssh_security_value "$effective" maxauthtries); x11=$(ssh_security_value "$effective" x11forwarding)
        [[ $permitroot == no && $pubkey == yes && $maxtries == 4 && $x11 == no ]] && valid=1
    fi
    if (( ! valid )); then
        if (( old )); then ssh_run_privileged install -m 644 "$backup" "$dropin" || :
        else ssh_run_privileged rm -f -- "$dropin" || :; fi
        printf '%sSSH configuration validation failed; the previous configuration was restored.%s\n' "$RED" "$RESET"
        return 1
    fi
    printf '%s✓ Safe SSH profile installed and validated.%s\n' "$GREEN" "$RESET"
    if (( old )); then printf 'Previous profile backup: %s\n' "$backup"; fi
    if ssh_reload_server_config; then printf '%sSSH service reloaded with the new profile.%s\n' "$GREEN" "$RESET"
    else printf '%sProfile is valid, but automatic reload was unavailable. Restart the SSH service to apply it.%s\n' "$YELLOW" "$RESET"; fi
    ssh_refresh
}

ssh_setup_wizard() {
    local choice
    tty_leave
    while true; do
        printf '\033[2J\033[H%sSakura NetScope — SSH Setup & Security Wizard%s\n\n' "$PINK" "$RESET"
        printf '  1) Run a security and configuration audit\n'
        printf '  2) Apply the safe SSH server baseline\n'
        printf '  0) Return\n\nChoice: '
        IFS= read -r choice || choice=0
        case $choice in
            1) ssh_security_audit; printf '\nPress Enter...'; IFS= read -r _ || : ;;
            2)
                printf 'This will create/update %s and disable root SSH login. PasswordAuthentication is left unchanged.\n' '/etc/ssh/sshd_config.d/00-sakura-netscope.conf'
                ask_yes_no 'Apply this safe baseline? A backup is made for an existing managed drop-in.' n
                if [[ $REPLY == y ]]; then ssh_apply_security_baseline; else printf '%sCancelled; no change made.%s\n' "$YELLOW" "$RESET"; fi
                printf '\nPress Enter...'; IFS= read -r _ || : ;;
            0|'') break ;;
            *) printf '%sUnknown choice.%s\n' "$YELLOW" "$RESET"; sleep 1 ;;
        esac
    done
    tty_enter
    ssh_refresh
}

ssh_build_screen() { # focus(main|history) main_selected history_selected
    local focus=$1 selected=$2 hselected=$3 i direction proc pid peer peerport localport route counts_in=0 counts_out=0
    local statuscolor server_action boot_action line hostline userline portline mark session_count
    local count_text client_text service_text listener_text
    local hist_h hist_body_cap main_body_cap action_slots action_end action_display_end
    local -a actions=()
    SSH_MAIN_BODY=(); SSH_HISTORY_BODY=()
    if [[ -n $SSH_SERVICE_MANAGER ]]; then
        [[ $SSH_SERVER_STATE == ACTIVE || $SSH_SERVER_STATE == STARTING ]] && server_action="Stop SSH server" || server_action="Start SSH server"
        case $SSH_BOOT_STATE in ENABLED) boot_action="Disable start at boot" ;; MASKED) boot_action="Unmask and enable at boot" ;; *) boot_action="Enable start at boot" ;; esac
    else
        server_action="SSH server service unavailable"; boot_action="Boot control unavailable"
    fi
    actions=("$server_action" "$boot_action" "Quick Connect / QR" "Connect to SSH device" "Key & Access Manager" "Setup & Security Wizard")
    case $SSH_SERVER_STATE in
        ACTIVE) statuscolor=$GREEN ;; INACTIVE|STOPPING|FAILED) statuscolor=$YELLOW ;; STARTING) statuscolor=$CYAN ;; *) statuscolor=$GRAY ;;
    esac
    for line in "${SSH_SESSIONS[@]}"; do
        IFS='|' read -r direction proc pid peer peerport localport route <<< "$line"
        [[ $direction == INCOMING ]] && ((counts_in+=1)) || ((counts_out+=1))
    done
    client_text="$([[ -n $SSH_CLIENT_BIN ]] && printf 'available' || printf 'missing')"
    service_text="${SSH_SERVICE_UNIT:-not detected} (${SSH_SERVICE_MANAGER:-no manager})"
    listener_text="${SSH_LISTENERS:-unknown}"
    (( PRIVACY )) && listener_text="hidden by privacy mode"
    count_text="Incoming ${counts_in} · Outgoing ${counts_out}"

    # Calculate the vertical composition before choosing the density of the main panel.
    get_size
    ssh_layout_calculate
    if (( ROWS < 38 || COLS < 108 )); then
        main_body_cap=$(( SSH_LAYOUT_MAIN_H - 2 )); (( main_body_cap < 1 )) && main_body_cap=1
        action_slots=$(( main_body_cap - 1 )); (( action_slots < 1 )) && action_slots=1
        (( action_slots > ${#actions[@]} )) && action_slots=${#actions[@]}
        (( SSH_MAIN_SCROLL < 0 )) && SSH_MAIN_SCROLL=0
        (( selected < SSH_MAIN_SCROLL )) && SSH_MAIN_SCROLL=$selected
        (( selected >= SSH_MAIN_SCROLL + action_slots )) && SSH_MAIN_SCROLL=$(( selected - action_slots + 1 ))
        (( SSH_MAIN_SCROLL + action_slots > ${#actions[@]} )) && SSH_MAIN_SCROLL=$(( ${#actions[@]} - action_slots ))
        (( SSH_MAIN_SCROLL < 0 )) && SSH_MAIN_SCROLL=0
        SSH_MAIN_VISIBLE=$action_slots
        action_end=$(( SSH_MAIN_SCROLL + action_slots - 1 ))
        action_display_end=$(( action_end + 1 )); (( action_display_end > ${#actions[@]} )) && action_display_end=${#actions[@]}
        for (( i=SSH_MAIN_SCROLL; i<=action_end && i<${#actions[@]}; i++ )); do
            if (( i == selected )); then
                if [[ $focus == main ]]; then SSH_MAIN_BODY+=("${REV}${BOLD}${ROSE}${G_MARK} ${actions[i]}${RESET}")
                else SSH_MAIN_BODY+=("${GRAY}> ${actions[i]}${RESET}"); fi
            else SSH_MAIN_BODY+=("  ${actions[i]}"); fi
        done
        SSH_MAIN_BODY+=("Server: ${statuscolor}${SSH_SERVER_STATE}${RESET} · Boot: ${SSH_BOOT_STATE} · Port ${SSH_SERVER_PORT} · Menu $((SSH_MAIN_SCROLL+1))-${action_display_end}/${#actions[@]}")
        if (( main_body_cap >= 9 && action_slots == ${#actions[@]} )); then
            SSH_MAIN_BODY+=("Client: ${client_text} · Agent: ${SSH_AGENT_STATE} (${SSH_AGENT_KEYS}) · Keys: ${#SSH_KEY_FILES[@]}")
        fi
        if (( main_body_cap >= 10 && action_slots == ${#actions[@]} )); then SSH_MAIN_BODY+=("${count_text} · ${listener_text} · Authorized: ${SSH_AUTHORIZED_COUNT}"); fi
    else
        SSH_MAIN_VISIBLE=${#actions[@]}; SSH_MAIN_SCROLL=0
        SSH_MAIN_BODY+=("${BOLD}${CYAN}OPTIONS${RESET}")
        for (( i=0; i<${#actions[@]}; i++ )); do
            if (( i == selected )); then
                if [[ $focus == main ]]; then SSH_MAIN_BODY+=("${REV}${BOLD}${ROSE}${G_MARK} ${actions[i]}${RESET}")
                else SSH_MAIN_BODY+=("${GRAY}> ${actions[i]}${RESET}"); fi
            else SSH_MAIN_BODY+=("  ${actions[i]}"); fi
        done
        SSH_MAIN_BODY+=("${GRAY}────────────────────────────────────────────────────────${RESET}")
        SSH_MAIN_BODY+=("${BOLD}${CYAN}SERVER INFORMATION${RESET}")
        SSH_MAIN_BODY+=("Server: ${statuscolor}${SSH_SERVER_STATE}${RESET}   ${CYAN}Boot:${RESET} ${SSH_BOOT_STATE}")
        SSH_MAIN_BODY+=("Service: ${service_text}  · Port ${SSH_SERVER_PORT}")
        SSH_MAIN_BODY+=("Listen: ${listener_text}")
        SSH_MAIN_BODY+=("Client: ${client_text}  · Agent: ${SSH_AGENT_STATE} (${SSH_AGENT_KEYS})")
        SSH_MAIN_BODY+=("Public keys: ${#SSH_KEY_FILES[@]}  · Authorized devices: ${SSH_AUTHORIZED_COUNT}")
        SSH_MAIN_BODY+=("${BOLD}${CYAN}ACTIVE SESSIONS${RESET}")
        SSH_MAIN_BODY+=("${count_text}")
        session_count=0
        for line in "${SSH_SESSIONS[@]}"; do
            (( session_count >= 2 )) && break
            IFS='|' read -r direction proc pid peer peerport localport route <<< "$line"
            if (( PRIVACY )); then proc=hidden; pid=--; peer=hidden; route=hidden; fi
            SSH_MAIN_BODY+=("${direction}  ${proc} [${pid}]  ${peer}:${peerport}  ${route}")
            (( session_count+=1 ))
        done
        (( ${#SSH_SESSIONS[@]} == 0 )) && SSH_MAIN_BODY+=("${GRAY}No active SSH sessions.${RESET}")
    fi

    # Device History occupies the entire lower width. Its fixed columns are
    # deliberately rendered as a table so every endpoint remains easy to scan.
    hist_h=$SSH_LAYOUT_BOTTOM_H
    hist_body_cap=$(( hist_h - 2 )); (( hist_body_cap < 1 )) && hist_body_cap=1
    (( SSH_HISTORY_SCROLL < 0 )) && SSH_HISTORY_SCROLL=0
    (( SSH_HISTORY_SELECTED < SSH_HISTORY_SCROLL )) && SSH_HISTORY_SCROLL=$SSH_HISTORY_SELECTED
    SSH_HISTORY_VISIBLE=0
    SSH_HISTORY_BODY=()

    local table_w=$(( COLS - 6 )) port_w=10 date_w=16 real_w custom_w remaining
    (( table_w < 36 )) && table_w=36
    remaining=$(( table_w - port_w - date_w - 6 ))
    real_w=$(( remaining * 58 / 100 )); (( real_w < 12 )) && real_w=12
    custom_w=$(( remaining - real_w )); (( custom_w < 8 )) && { custom_w=8; real_w=$(( remaining - custom_w )); }
    local header row realname customname porttext datetext portcell mark
    header="$(printf "%-${port_w}s  %-${date_w}s  %-${real_w}s  %-${custom_w}s" "  PORT" "LAST DATE" "REAL NAME" "CUSTOM NAME")"
    SSH_HISTORY_BODY+=("${BOLD}${CYAN}${header}${RESET}")
    if (( ${#SSH_HISTORY_HOST[@]} == 0 )); then
        (( hist_body_cap >= 2 )) && SSH_HISTORY_BODY+=("${GRAY}No devices yet. Successful SSH connections will appear here.${RESET}")
    else
        if (( hist_body_cap >= 3 )); then hline "$table_w"; SSH_HISTORY_BODY+=("${GRAY}${HL}${RESET}"); fi
        for (( i=SSH_HISTORY_SCROLL; i<${#SSH_HISTORY_HOST[@]}; i++ )); do
            (( ${#SSH_HISTORY_BODY[@]} >= hist_body_cap )) && break
            porttext=${SSH_HISTORY_PORT[i]}; [[ $porttext == - ]] && porttext="default"
            datetext=${SSH_HISTORY_TIME[i]}
            realname=${SSH_HISTORY_HOST[i]}
            [[ -n ${SSH_HISTORY_USER[i]} ]] && realname="${SSH_HISTORY_USER[i]}@${realname}"
            customname=${SSH_HISTORY_CUSTOM[i]}; [[ -n $customname ]] || customname="-"
            if (( PRIVACY )); then
                realname="hidden"; customname="hidden"
            fi
            mark=" "
            (( i == hselected )) && mark='>' 
            portcell="$mark $porttext"
            row="$(printf '%-*.*s  %-*.*s  %-*.*s  %-*.*s' "$port_w" "$port_w" "$portcell" "$date_w" "$date_w" "$datetext" "$real_w" "$real_w" "$realname" "$custom_w" "$custom_w" "$customname")"
            if (( i == hselected )) && [[ $focus == history ]]; then SSH_HISTORY_BODY+=("${REV}${BOLD}${ROSE}${row}${RESET}")
            elif (( i == hselected )); then SSH_HISTORY_BODY+=("${GRAY}${row}${RESET}")
            else SSH_HISTORY_BODY+=("${row}")
            fi
            (( SSH_HISTORY_VISIBLE += 1 ))
        done
        (( SSH_HISTORY_VISIBLE < 1 )) && SSH_HISTORY_VISIBLE=1
    fi

}

SSH_LAYOUT_TOTAL_H=0; SSH_LAYOUT_MAIN_H=0; SSH_LAYOUT_BOTTOM_H=0
ssh_layout_calculate() {
    local total main bottom
    get_size
    total=$(( ROWS - 2 )); (( total < 8 )) && total=8
    if (( total >= 30 )); then main=$(( total * 56 / 100 ))
    elif (( total >= 20 )); then main=$(( total * 52 / 100 ))
    else main=$(( total * 48 / 100 )); fi
    (( main < 7 )) && main=7
    (( main > total - 5 )) && main=$(( total - 5 ))
    (( main < 6 )) && main=6
    bottom=$(( total - main - 1 ))
    (( bottom < 4 )) && { bottom=4; main=$(( total - bottom - 1 )); }
    SSH_LAYOUT_TOTAL_H=$total
    SSH_LAYOUT_MAIN_H=$main
    SSH_LAYOUT_BOTTOM_H=$bottom
}

ssh_draw_screen() {
    local total_h main_w main_h lower_h i foot main_border hist_border
    local -a main_frame=() history_frame=()
    get_size
    if (( COLS < 48 || ROWS < 14 )); then OUT=("Terminal too small: need 48x14, have ${COLS}x${ROWS}"); paint; return; fi
    ssh_layout_calculate
    total_h=$SSH_LAYOUT_TOTAL_H; main_h=$SSH_LAYOUT_MAIN_H; lower_h=$SSH_LAYOUT_BOTTOM_H
    main_w=$(( COLS - 2 ))
    foot="Tab main/history   Up/Down select   Enter action/connect   n rename device   d remove history   p privacy   r refresh   Esc/q back"
    if [[ -n ${STATUS_MSG:-} && $SECONDS -lt ${MSG_UNTIL:-0} ]]; then foot=$STATUS_MSG; fi
    main_border=$PINK; hist_border=$PINK
    [[ $SSH_FOCUS == main ]] && main_border=$BOLD$PINK
    [[ $SSH_FOCUS == history ]] && hist_border=$BOLD$PINK
    island_frame_build "$main_w" "$main_h" "SSH Control" "$main_border" "${SSH_MAIN_BODY[@]}"; main_frame=("${ISLAND_FRAME[@]}")
    island_frame_build "$main_w" "$lower_h" "Device History" "$hist_border" "${SSH_HISTORY_BODY[@]}"; history_frame=("${ISLAND_FRAME[@]}")
    OUT=()
    for (( i=0; i<main_h; i++ )); do OUT+=("${main_frame[i]}"); done
    OUT+=("")
    for (( i=0; i<lower_h; i++ )); do OUT+=("${history_frame[i]}"); done
    padr "${GRAY}${foot}${RESET}" "$COLS"; foot=$PADDED
    OUT+=("$foot")
    paint
}

ssh_screen() {
    local redraw=1 rc
    ACTIVE_SCREEN_ID=ssh
    SSH_FOCUS=main; SSH_MAIN_SELECTED=0; SSH_MAIN_SCROLL=0; SSH_MAIN_VISIBLE=0; SSH_HISTORY_SELECTED=0; SSH_HISTORY_SCROLL=0; SSH_HISTORY_VISIBLE=0; ssh_history_load
    ssh_refresh
    while true; do
        if (( SECONDS - SSH_LAST_SCAN >= 2 )); then ssh_refresh; redraw=1; fi
        if (( redraw )); then
            ssh_build_screen "$SSH_FOCUS" "$SSH_MAIN_SELECTED" "$SSH_HISTORY_SELECTED"
            ssh_draw_screen
            redraw=0
        fi
        read_key 0.25; rc=$?
        (( rc == 2 )) && break
        if (( rc == 1 )); then
            if (( RESIZED )); then RESIZED=0; redraw=1; fi
            continue
        fi
        case $KEY in
            THEME_CHANGED) redraw=1 ;;
            ESC|q|Q|h|H) break ;;
            TAB)
                [[ $SSH_FOCUS == main ]] && SSH_FOCUS=history || SSH_FOCUS=main
                (( SSH_HISTORY_SELECTED < SSH_HISTORY_SCROLL )) && SSH_HISTORY_SCROLL=$SSH_HISTORY_SELECTED
                (( SSH_HISTORY_VISIBLE < 1 )) && SSH_HISTORY_VISIBLE=1
                (( SSH_HISTORY_SELECTED >= SSH_HISTORY_SCROLL + SSH_HISTORY_VISIBLE )) && SSH_HISTORY_SCROLL=$(( SSH_HISTORY_SELECTED - SSH_HISTORY_VISIBLE + 1 ))
                redraw=1 ;;
            UP|k)
                if [[ $SSH_FOCUS == main ]]; then
                    (( SSH_MAIN_SELECTED > 0 )) && SSH_MAIN_SELECTED=$((SSH_MAIN_SELECTED-1))
                    (( SSH_MAIN_SELECTED < SSH_MAIN_SCROLL )) && SSH_MAIN_SCROLL=$SSH_MAIN_SELECTED
                else
                    (( SSH_HISTORY_SELECTED > 0 )) && SSH_HISTORY_SELECTED=$((SSH_HISTORY_SELECTED-1))
                    (( SSH_HISTORY_SELECTED < SSH_HISTORY_SCROLL )) && SSH_HISTORY_SCROLL=$SSH_HISTORY_SELECTED
                fi
                redraw=1 ;;
            DOWN|j)
                if [[ $SSH_FOCUS == main ]]; then
                    (( SSH_MAIN_SELECTED < 5 )) && SSH_MAIN_SELECTED=$((SSH_MAIN_SELECTED+1))
                    (( SSH_MAIN_VISIBLE < 1 )) && SSH_MAIN_VISIBLE=1
                    (( SSH_MAIN_SELECTED >= SSH_MAIN_SCROLL + SSH_MAIN_VISIBLE )) && SSH_MAIN_SCROLL=$(( SSH_MAIN_SELECTED - SSH_MAIN_VISIBLE + 1 ))
                else
                    (( SSH_HISTORY_SELECTED + 1 < ${#SSH_HISTORY_HOST[@]} )) && SSH_HISTORY_SELECTED=$((SSH_HISTORY_SELECTED+1))
                    (( SSH_HISTORY_VISIBLE < 1 )) && SSH_HISTORY_VISIBLE=1
                    (( SSH_HISTORY_SELECTED >= SSH_HISTORY_SCROLL + SSH_HISTORY_VISIBLE )) && SSH_HISTORY_SCROLL=$(( SSH_HISTORY_SELECTED - SSH_HISTORY_VISIBLE + 1 ))
                fi
                redraw=1 ;;
            r|R) ssh_refresh; ssh_history_load; redraw=1 ;;
            p|P) privacy_toggle; redraw=1 ;;
            n|N)
                if [[ $SSH_FOCUS == history && ${#SSH_HISTORY_HOST[@]} -gt 0 ]]; then
                    ssh_history_rename_prompt
                    redraw=1
                fi ;;
            d|D)
                if [[ $SSH_FOCUS == history && ${#SSH_HISTORY_HOST[@]} -gt 0 ]]; then
                    ssh_history_delete "$SSH_HISTORY_SELECTED"
                    (( SSH_HISTORY_SELECTED >= ${#SSH_HISTORY_HOST[@]} )) && SSH_HISTORY_SELECTED=$(( ${#SSH_HISTORY_HOST[@]} > 0 ? ${#SSH_HISTORY_HOST[@]} - 1 : 0 ))
                    (( SSH_HISTORY_SCROLL > SSH_HISTORY_SELECTED )) && SSH_HISTORY_SCROLL=$SSH_HISTORY_SELECTED
                    redraw=1
                fi ;;
            ENTER)
                if [[ $SSH_FOCUS == history ]]; then
                    if (( SSH_HISTORY_SELECTED < ${#SSH_HISTORY_HOST[@]} )); then
                        ssh_connect_from_history "$SSH_HISTORY_SELECTED"
                        ssh_history_load
                        redraw=1
                    fi
                else
                    case $SSH_MAIN_SELECTED in
                        0)
                            if [[ -z $SSH_SERVICE_MANAGER ]]; then
                                STATUS_MSG="${YELLOW}OpenSSH server service was not detected; install its server package and service first${RESET}"; MSG_UNTIL=$((SECONDS + 7))
                            elif [[ $SSH_SERVER_STATE == ACTIVE || $SSH_SERVER_STATE == STARTING ]]; then ssh_service_change stop
                            else ssh_service_change start; fi
                            redraw=1 ;;
                        1)
                            if [[ -z $SSH_SERVICE_MANAGER || $SSH_BOOT_STATE == UNAVAILABLE ]]; then
                                STATUS_MSG="${YELLOW}Boot control is unavailable for this service manager${RESET}"; MSG_UNTIL=$((SECONDS + 6))
                            elif [[ $SSH_BOOT_STATE == ENABLED ]]; then ssh_service_change disable
                            elif [[ $SSH_BOOT_STATE == MASKED ]]; then ssh_service_change unmask-enable
                            else ssh_service_change enable; fi
                            redraw=1 ;;
                        2) ssh_quick_connect; redraw=1 ;;
                        3) ssh_connect_prompt; ssh_history_load; SSH_HISTORY_SELECTED=0; SSH_HISTORY_SCROLL=0; redraw=1 ;;
                        4) ssh_key_access_manager; redraw=1 ;;
                        5) ssh_setup_wizard; redraw=1 ;;
                    esac
                fi ;;
        esac
    done
    ACTIVE_SCREEN_ID=dashboard
}
# ── Traffic Watch: process-to-destination route monitor ───────────────────────
# Uses the kernel socket table (ss) and per-destination route lookups (ip).
# It does not capture packet payloads, inspect TLS, or store traffic content.
TW_SS_FILE=""; TW_SS_TMP=""; TW_SS_ERR=""; TW_SS_PID=""
TW_LAST_LAUNCH_MS=0; TW_SS_STATUS="not started"
TW_PAUSED=0; TW_SELECTED=0; TW_FILTER="ALL"; TW_SCROLL=0; TW_VISIBLE_ROWS=18
TW_COUNT=0; TW_TUN_COUNT=0; TW_PROXY_COUNT=0; TW_BYPASS_COUNT=0; TW_DIRECT_COUNT=0
TW_ROUTE_DEV=""
declare -a TW_PROTO=() TW_STATE=() TW_LOCAL_EP=() TW_PEER_EP=()
declare -a TW_LOCAL_IP=() TW_LOCAL_PORT=() TW_PEER_IP=() TW_PEER_PORT=()
declare -a TW_PROCESS=() TW_PID=() TW_ROUTE=() TW_ROUTE_IF=() TW_DEST=()
declare -a TW_VIEW_REF=() TW_VIEW_KIND=()
declare -A TW_PROXY_ADDRS=() TW_ROUTE_CACHE=() TW_ROUTE_CACHE_AT=()

traffic_endpoint_split() { # endpoint -> TW_EP_IP / TW_EP_PORT
    local ep=$1
    if [[ $ep == \[*\]:* ]]; then
        TW_EP_IP=${ep#\[}; TW_EP_IP=${TW_EP_IP%%]*}; TW_EP_PORT=${ep##*:}
    elif [[ $ep == *:* ]]; then
        TW_EP_IP=${ep%:*}; TW_EP_PORT=${ep##*:}
    else
        TW_EP_IP=$ep; TW_EP_PORT=""
    fi
}

traffic_init_local_addrs() {
    TW_PROXY_ADDRS=()
    [[ -n ${PROXY_HOST:-} && ${PROXY_TYPE:-none} != none ]] || return 0
    local resolved
    case ${PROXY_HOST,,} in
        localhost) TW_PROXY_ADDRS[127.0.0.1]=1; TW_PROXY_ADDRS[::1]=1 ;;
        127.*|[0-9]*.[0-9]*.[0-9]*.[0-9]*) TW_PROXY_ADDRS[$PROXY_HOST]=1 ;;
        *:*) resolved=${PROXY_HOST#[}; resolved=${resolved%]}; TW_PROXY_ADDRS[$resolved]=1 ;;
    esac
    if have getent; then
        while IFS= read -r resolved; do
            resolved=${resolved%%[[:space:]]*}
            [[ -n $resolved ]] && TW_PROXY_ADDRS[$resolved]=1
        done < <(run_to 3 getent ahosts "$PROXY_HOST" 2>/dev/null | awk '!seen[$1]++ {print $1}')
    fi
}

traffic_launch_ss() {
    [[ -n $SS_BIN ]] || { TW_SS_STATUS="ss unavailable (install iproute2)"; return 1; }
    [[ -n $TW_SS_PID ]] && kill -0 "$TW_SS_PID" 2>/dev/null && return 0
    [[ -n $TW_SS_PID ]] && { wait "$TW_SS_PID" 2>/dev/null || :; TW_SS_PID=""; }
    local tmp="${TW_SS_TMP}.$$" err="${TW_SS_ERR}.$$"
    ( LC_ALL=C "$SS_BIN" -Hntup > "$tmp" 2>"$err" || :; mv -f -- "$tmp" "$TW_SS_FILE"; mv -f -- "$err" "$TW_SS_ERR" ) &
    TW_SS_PID=$!
}

traffic_route_device() { # peer_ip -> TW_ROUTE_DEV
    local peer=$1 family=4 out cached
    TW_ROUTE_DEV=""
    [[ -n $IP_BIN && -n $peer ]] || return 1
    local cached_at=${TW_ROUTE_CACHE_AT[$peer]:-0}
    if [[ ${TW_ROUTE_CACHE[$peer]+_} && $cached_at =~ ^[0-9]+$ ]] && (( SECONDS - cached_at < 5 )); then
        TW_ROUTE_DEV=${TW_ROUTE_CACHE[$peer]}
        [[ -n $TW_ROUTE_DEV ]]
        return $?
    fi
    [[ $peer == *:* ]] && family=6
    out="$(LC_ALL=C "$IP_BIN" "-$family" route get "$peer" 2>/dev/null | head -n1)"
    [[ -n $out ]] || { TW_ROUTE_CACHE[$peer]=""; TW_ROUTE_CACHE_AT[$peer]=$SECONDS; return 1; }
    local -a fields
    read -ra fields <<< "$out"
    local i
    for (( i=0; i<${#fields[@]}; i++ )); do
        if [[ ${fields[i]} == dev ]]; then TW_ROUTE_DEV=${fields[i+1]:-}; break; fi
    done
    TW_ROUTE_CACHE[$peer]=$TW_ROUTE_DEV
    TW_ROUTE_CACHE_AT[$peer]=$SECONDS
    [[ -n $TW_ROUTE_DEV ]]
}

traffic_is_tunnel_device() { # interface name
    local dev=${1:-}
    [[ -n $dev ]] || return 1
    [[ -n ${E_TUN:-} && $dev == "$E_TUN" ]] && return 0
    case ${dev,,} in
        tun*|tap*|wg*|ppp*|tailscale*|zt*|utun*|sing*|mihomo*|meta|clash*|warp*|cloudflarewarp|nordlynx|proton*|ipsec*|vti*|mullvad*) return 0 ;;
    esac
    return 1
}

traffic_classify_route() { # process peer_ip peer_port local_ip -> TW_CLASS / TW_CLASS_IF
    local proc=$1 peer=$2 port=$3 localip=$4 route_dev=""
    TW_CLASS_IF=""
    # An application connected to the explicitly configured proxy endpoint.
    if [[ -n $PROXY_PORT && $port == "$PROXY_PORT" && ${TW_PROXY_ADDRS[$peer]:-0} == 1 ]]; then
        TW_CLASS=PROXY; TW_CLASS_IF="local/remote proxy endpoint"; return 0
    fi
    if [[ $peer == 127.* || $peer == ::1 ]]; then
        if [[ -n $PROXY_PORT && $port == "$PROXY_PORT" ]]; then
            TW_CLASS=PROXY; TW_CLASS_IF="local proxy";
        else
            TW_CLASS=LOCAL; TW_CLASS_IF="loopback";
        fi
        return 0
    fi
    # The proxy engine's own outbound socket is the upstream leg, not an app bypass.
    if [[ ${proc,,} =~ (throne|mihomo|sing-box|singbox|xray|v2ray|clash|nekoray|hiddify|nekobox|naiveproxy|shadowsocks|ss-local|ssr|outline|brook|hysteria|tuic|wireproxy|gost) ]]; then
        TW_CLASS="PROXY UPSTREAM"; TW_CLASS_IF="proxy process"; return 0
    fi
    if traffic_route_device "$peer"; then route_dev=$TW_ROUTE_DEV; fi
    TW_CLASS_IF=${route_dev:-unknown}
    if traffic_is_tunnel_device "$route_dev"; then
        TW_CLASS=TUN
    elif [[ $E_TUNSTATE == routing ]]; then
        # A tunnel is active, but the kernel routes this particular socket elsewhere.
        TW_CLASS=BYPASS
    elif [[ -n $route_dev ]]; then
        TW_CLASS=DIRECT
    else
        TW_CLASS=UNKNOWN
    fi
}

traffic_parse_connections() {
    local line proto state recvq sendq lep pep rest proc pid localip localport peerip peerport route dest
    TW_COUNT=0; TW_TUN_COUNT=0; TW_PROXY_COUNT=0; TW_BYPASS_COUNT=0; TW_DIRECT_COUNT=0
    TW_PROTO=(); TW_STATE=(); TW_LOCAL_EP=(); TW_PEER_EP=()
    TW_LOCAL_IP=(); TW_LOCAL_PORT=(); TW_PEER_IP=(); TW_PEER_PORT=()
    TW_PROCESS=(); TW_PID=(); TW_ROUTE=(); TW_ROUTE_IF=(); TW_DEST=()
    [[ -r $TW_SS_FILE ]] || { TW_SS_STATUS="waiting for ss"; return 0; }
    TW_SS_STATUS="socket inventory active"
    while IFS= read -r line; do
        read -r proto state recvq sendq lep pep rest <<< "$line"
        [[ $proto == tcp || $proto == udp ]] || continue
        [[ -n $lep && -n $pep && $pep != '*:*' ]] || continue
        traffic_endpoint_split "$lep"; localip=$TW_EP_IP; localport=$TW_EP_PORT
        traffic_endpoint_split "$pep"; peerip=$TW_EP_IP; peerport=$TW_EP_PORT
        [[ -n $peerip && -n $peerport && $peerport != '*' ]] || continue
        [[ $state == LISTEN ]] && continue
        proc="unknown"; pid=""
        if [[ $rest == *users:* ]]; then
            local proc_field=${rest#*users:}
            proc_field=${proc_field#*\"}
            proc=${proc_field%%\"*}
            [[ -n $proc ]] || proc="unknown"
        fi
        if [[ $rest == *pid=* ]]; then
            pid=${rest#*pid=}; pid=${pid%%[^0-9]*}
            [[ $pid =~ ^[0-9]+$ ]] || pid=""
        fi
        traffic_classify_route "$proc" "$peerip" "$peerport" "$localip"
        route=$TW_CLASS
        dest="$peerip:$peerport"
        [[ $route == PROXY ]] && (( TW_PROXY_COUNT += 1 ))
        [[ $route == PROXY\ UPSTREAM ]] && (( TW_PROXY_COUNT += 1 ))
        [[ $route == TUN ]] && (( TW_TUN_COUNT += 1 ))
        [[ $route == BYPASS ]] && (( TW_BYPASS_COUNT += 1 ))
        [[ $route == DIRECT ]] && (( TW_DIRECT_COUNT += 1 ))
        TW_PROTO+=("$proto"); TW_STATE+=("$state"); TW_LOCAL_EP+=("$lep"); TW_PEER_EP+=("$pep")
        TW_LOCAL_IP+=("$localip"); TW_LOCAL_PORT+=("$localport"); TW_PEER_IP+=("$peerip"); TW_PEER_PORT+=("$peerport")
        TW_PROCESS+=("$proc"); TW_PID+=("${pid:-N/A}"); TW_ROUTE+=("$route"); TW_ROUTE_IF+=("${TW_CLASS_IF:-unknown}"); TW_DEST+=("$dest")
        (( TW_COUNT += 1 ))
        (( TW_COUNT >= 100 )) && break
    done < "$TW_SS_FILE"
}

traffic_refresh_complete() {
    if [[ -n $TW_SS_PID ]] && ! kill -0 "$TW_SS_PID" 2>/dev/null; then
        wait "$TW_SS_PID" 2>/dev/null || :; TW_SS_PID=""; traffic_parse_connections; return 0
    fi
    return 1
}

traffic_watch_stop() {
    local p
    p=${TW_SS_PID:-}
    if [[ $p =~ ^[0-9]+$ ]] && kill -0 "$p" 2>/dev/null; then terminate_process_tree "$p"; wait "$p" 2>/dev/null || true; fi
    TW_SS_PID=""
}

traffic_init() {
    TW_SS_FILE="$TMPD/traffic-ss"; TW_SS_TMP="$TMPD/traffic-ss.tmp"; TW_SS_ERR="$TMPD/traffic-ss.err"
    TW_COUNT=0; TW_TUN_COUNT=0; TW_PROXY_COUNT=0; TW_BYPASS_COUNT=0; TW_DIRECT_COUNT=0
    TW_PROTO=(); TW_STATE=(); TW_LOCAL_EP=(); TW_PEER_EP=(); TW_LOCAL_IP=(); TW_LOCAL_PORT=(); TW_PEER_IP=(); TW_PEER_PORT=()
    TW_PROCESS=(); TW_PID=(); TW_ROUTE=(); TW_ROUTE_IF=(); TW_DEST=()
    TW_ROUTE_CACHE=(); TW_ROUTE_CACHE_AT=()
    TW_SS_STATUS="not started"; TW_LAST_LAUNCH_MS=0
    traffic_init_local_addrs
}

# Traffic Watch uses a large connection table and a full-width Info Island below it.
# Selecting a row updates the lower property panel immediately. Refreshing
# remains available through the dedicated r shortcut, not a non-selectable tab.
TW_MAIN_BODY=(); TW_INFO_BODY=(); TW_FILTERS=(ALL PROXY TUN BYPASS DIRECT)
TW_CONTROL_FOCUS=0; TW_VISIBLE_ROWS=10

tw_filter_match() { # route -> success if it belongs to the current filter
    case $TW_FILTER in
        ALL) return 0 ;;
        PROXY) [[ $1 == PROXY || $1 == "PROXY UPSTREAM" ]] ;;
        TUN) [[ $1 == TUN ]] ;;
        BYPASS) [[ $1 == BYPASS ]] ;;
        DIRECT) [[ $1 == DIRECT ]] ;;
        *) return 1 ;;
    esac
}

tw_table_separator() { # process, destination, route, protocol, state widths -> TW_SEP
    local a=$1 b=$2 c=$3 d=$4 e=$5 part
    local -a pieces=("$a" "$b" "$c" "$d" "$e")
    TW_SEP=""
    for part in "${pieces[@]}"; do
        printf -v seg '%*s' "$part" ''
        seg=${seg// /$B_H}
        [[ -n $TW_SEP ]] && TW_SEP+="+"
        TW_SEP+="$seg"
    done
}

traffic_build_screen() { # main width/height -> main/info body; view arrays are rebuilt from current sample
    local w=$1 h=$2 inner=$(( $1 - 4 )) data_rows i route proc dest state line total=0
    local pw=16 dw=25 rw=12 prw=5 sw=6 avail extra
    local explanation selected_ref idx localep peer pid iface
    local -a refs=() rows=()
    TW_MAIN_BODY=(); TW_INFO_BODY=(); TW_VIEW_KIND=(); TW_VIEW_REF=()
    (( inner < 48 )) && inner=48
    avail=$(( inner - 4 ))
    if (( avail >= 52 )); then
        # Allocate the available width across all columns. The destination
        # gets the first expansion, followed by process and route.
        extra=$(( avail - pw - dw - rw - prw - sw ))
        (( extra > 0 )) && { local add=$(( 45 - dw )); (( add > extra )) && add=$extra; (( add < 0 )) && add=0; dw=$((dw+add)); extra=$((extra-add)); }
        (( extra > 0 )) && { local add=$(( 24 - pw )); (( add > extra )) && add=$extra; (( add < 0 )) && add=0; pw=$((pw+add)); extra=$((extra-add)); }
        (( extra > 0 )) && { local add=$(( 20 - rw )); (( add > extra )) && add=$extra; (( add < 0 )) && add=0; rw=$((rw+add)); extra=$((extra-add)); }
        (( extra > 0 )) && { local add=$(( 10 - sw )); (( add > extra )) && add=$extra; (( add < 0 )) && add=0; sw=$((sw+add)); extra=$((extra-add)); }
        (( extra > 0 )) && prw=$((prw+extra))
    else
        # Compact but retain all five columns; reserve two process cells for
        # the selection marker so the final STATE column remains visible.
        pw=10; rw=8; prw=3; sw=4
        dw=$(( avail - pw - rw - prw - sw ))
        (( dw < 5 )) && { pw=8; rw=7; prw=3; sw=3; dw=$((avail-pw-rw-prw-sw)); }
        (( dw < 3 )) && dw=3
    fi
    (( sw < 3 )) && sw=3
    (( prw < 3 )) && prw=3
    (( pw < 8 )) && pw=8
    (( dw < 3 )) && dw=3
    (( rw < 7 )) && rw=7
    tw_table_separator "$pw" "$dw" "$rw" "$prw" "$sw"

    # The title is a property chain: live count, route counts and pause state.
    local pause_property=OFF
    (( TW_PAUSED )) && pause_property=ON
    local title="Traffic Watch · LIVE ${TW_COUNT} | PROXY ${TW_PROXY_COUNT} TUN ${TW_TUN_COUNT} BYPASS ${TW_BYPASS_COUNT} DIRECT ${TW_DIRECT_COUNT} | PAUSED ${pause_property}"
    (( w < 116 )) && title="Traffic · LIVE ${TW_COUNT} P${TW_PROXY_COUNT} T${TW_TUN_COUNT} B${TW_BYPASS_COUNT} D${TW_DIRECT_COUNT} | PAUSED ${pause_property}"
    local -a labels=(ALL PROXY TUN BYPASS DIRECT)
    local filter_line="" segment fi
    for (( fi=0; fi<${#labels[@]}; fi++ )); do
        segment="[${labels[fi]}]"
        if (( fi == TW_CONTROL_FOCUS )); then segment="${REV}${BOLD}${ROSE}${segment}${RESET}"
        elif [[ ${labels[fi]} == "$TW_FILTER" ]]; then segment="${BOLD}${PINK}${segment}${RESET}"
        else segment="${GRAY}${segment}${RESET}"; fi
        [[ -n $filter_line ]] && filter_line+="  "
        filter_line+="$segment"
    done
    TW_MAIN_BODY+=("$filter_line")
    local h1 h2 h3 h4 h5
    padr "${CYAN}PROCESS${RESET}" "$pw"; h1=$PADDED
    padr "${CYAN}DESTINATION${RESET}" "$dw"; h2=$PADDED
    padr "${CYAN}ROUTE${RESET}" "$rw"; h3=$PADDED
    padr "${CYAN}PROTO${RESET}" "$prw"; h4=$PADDED
    padr "${CYAN}STATE${RESET}" "$sw"; h5=$PADDED
    TW_MAIN_BODY+=("${GRAY}${h1}${B_V}${RESET}${h2}${GRAY}${B_V}${RESET}${h3}${GRAY}${B_V}${RESET}${h4}${GRAY}${B_V}${RESET}${h5}")
    TW_MAIN_BODY+=("${GRAY}${TW_SEP}${RESET}")

    for (( i=0; i<TW_COUNT; i++ )); do
        route=${TW_ROUTE[i]}
        tw_filter_match "$route" || continue
        proc=${TW_PROCESS[i]}; dest=${TW_DEST[i]}; state=${TW_STATE[i]}
        if (( PRIVACY )); then proc=hidden; dest=hidden; route=hidden; state=hidden; fi
        padr "  $proc" "$pw"; h1=$PADDED
        padr "$dest" "$dw"; h2=$PADDED
        padr "$route" "$rw"; h3=$PADDED
        padr "${TW_PROTO[i]}" "$prw"; h4=$PADDED
        padr "$state" "$sw"; h5=$PADDED
        line="${h1}${GRAY}${B_V}${RESET}${h2}${GRAY}${B_V}${RESET}${h3}${GRAY}${B_V}${RESET}${h4}${GRAY}${B_V}${RESET}${h5}"
        refs+=("$i"); rows+=("$line")
    done
    total=${#refs[@]}
    (( TW_SELECTED >= total )) && TW_SELECTED=$(( total > 0 ? total - 1 : 0 ))
    (( TW_SELECTED < 0 )) && TW_SELECTED=0
    data_rows=$(( h - 2 - 3 )); (( data_rows < 1 )) && data_rows=1
    TW_VISIBLE_ROWS=$data_rows
    (( TW_SCROLL > TW_SELECTED )) && TW_SCROLL=$TW_SELECTED
    (( TW_SELECTED >= TW_SCROLL + TW_VISIBLE_ROWS )) && TW_SCROLL=$(( TW_SELECTED - TW_VISIBLE_ROWS + 1 ))
    (( TW_SCROLL < 0 )) && TW_SCROLL=0
    (( TW_SCROLL + TW_VISIBLE_ROWS > total )) && TW_SCROLL=$(( total > TW_VISIBLE_ROWS ? total - TW_VISIBLE_ROWS : 0 ))
    for (( i=0; i<total; i++ )); do
        TW_VIEW_KIND+=(CONNECTION); TW_VIEW_REF+=("${refs[i]}")
        if (( i >= TW_SCROLL && i < TW_SCROLL + TW_VISIBLE_ROWS )); then
            line=${rows[i]}
            if (( i == TW_SELECTED )); then
                line=${line/"  "/"${G_MARK} "}
                TW_MAIN_BODY+=("${REV}${BOLD}${ROSE}${line}${RESET}")
            else TW_MAIN_BODY+=("$line"); fi
        fi
    done
    (( total == 0 )) && TW_MAIN_BODY+=("${GRAY}No matching connections in this sample.${RESET}")

    if (( total > 0 )); then
        idx=${refs[TW_SELECTED]}
        proc=${TW_PROCESS[idx]}; pid=${TW_PID[idx]}; localep=${TW_LOCAL_EP[idx]}; peer=${TW_PEER_EP[idx]}
        dest=${TW_DEST[idx]}; route=${TW_ROUTE[idx]}; iface=${TW_ROUTE_IF[idx]}
        if (( PRIVACY )); then
            proc=hidden; pid=hidden; localep=hidden; peer=hidden; dest=hidden; route=hidden; iface=hidden
        fi
        case $route in
            PROXY) explanation="Socket to the configured proxy endpoint." ;;
            "PROXY UPSTREAM") explanation="Outbound socket owned by the proxy engine." ;;
            TUN) explanation="Kernel route uses a tunnel interface." ;;
            BYPASS) explanation="Tunnel is active; this socket uses another interface." ;;
            DIRECT) explanation="Socket uses the normal network route." ;;
            LOCAL) explanation="Local loopback connection." ;;
            hidden) explanation="Details hidden by privacy mode." ;;
            *) explanation="Route could not be determined from current tables." ;;
        esac
        TW_INFO_BODY+=("${BOLD}${CYAN}SELECTED CONNECTION${RESET}")
        TW_INFO_BODY+=("Process: ${proc}")
        TW_INFO_BODY+=("PID: ${pid}")
        TW_INFO_BODY+=("Protocol: ${TW_PROTO[idx]}   State: ${TW_STATE[idx]}")
        TW_INFO_BODY+=("Local: ${localep}")
        TW_INFO_BODY+=("Destination: ${dest}")
        TW_INFO_BODY+=("Route: ${route}")
        TW_INFO_BODY+=("Interface: ${iface}")
        TW_INFO_BODY+=("")
        TW_INFO_BODY+=("${GRAY}${explanation}${RESET}")
    else
        TW_INFO_BODY+=("${GRAY}Select a connection")
        TW_INFO_BODY+=("with Up / Down.")
        TW_INFO_BODY+=("")
        TW_INFO_BODY+=("The details of")
        TW_INFO_BODY+=("the selected row")
        TW_INFO_BODY+=("appear here.")
    fi
    # The title string is consumed by traffic_draw_screen after both panels have
    # their final widths, so keep it in a dedicated global instead of SCREEN.
    TW_ISLAND_TITLE=$title
}

traffic_draw_screen() {
    local total_h main_w main_h info_h i foot
    local -a main_frame=() info_frame=()
    get_size
    if (( COLS < 58 || ROWS < 14 )); then OUT=("Terminal too small: need 58x14, have ${COLS}x${ROWS}"); paint; return; fi
    total_h=$(( ROWS - 2 )); (( total_h < 8 )) && total_h=8
    main_w=$(( COLS - 2 ))
    if (( total_h >= 28 )); then main_h=$(( total_h * 60 / 100 ))
    elif (( total_h >= 18 )); then main_h=$(( total_h * 56 / 100 ))
    else main_h=$(( total_h * 50 / 100 )); fi
    (( main_h < 7 )) && main_h=7
    (( main_h > total_h - 5 )) && main_h=$(( total_h - 5 ))
    (( main_h < 6 )) && main_h=6
    info_h=$(( total_h - main_h - 1 )); (( info_h < 4 )) && info_h=4
    traffic_build_screen "$main_w" "$main_h"
    island_frame_build "$main_w" "$main_h" "$TW_ISLAND_TITLE" "$PINK" "${TW_MAIN_BODY[@]}"; main_frame=("${ISLAND_FRAME[@]}")
    island_frame_build "$main_w" "$info_h" "Info" "$PINK" "${TW_INFO_BODY[@]}"; info_frame=("${ISLAND_FRAME[@]}")
    OUT=()
    for (( i=0; i<main_h; i++ )); do OUT+=("${main_frame[i]}"); done
    OUT+=("")
    for (( i=0; i<info_h; i++ )); do OUT+=("${info_frame[i]}"); done
    foot="Left/Right filter   Tab controls   Up/Down select row   r refresh   Space pause   p privacy   Esc/q back"
    padr "${GRAY}${foot}${RESET}" "$COLS"; foot=$PADDED
    OUT+=("$foot")
    paint
}

traffic_watch_screen() {
    local redraw=1 rc=0 now filter_count=5
    traffic_init
    ACTIVE_SCREEN_ID=traffic_watch
    TW_FILTER=ALL; TW_SELECTED=0; TW_SCROLL=0; TW_PAUSED=0; TW_CONTROL_FOCUS=0
    traffic_launch_ss
    while true; do
        traffic_refresh_complete && redraw=1
        now_ms; now=$NOW_MS
        if (( ! TW_PAUSED && now - TW_LAST_LAUNCH_MS >= 1000 )); then
            TW_LAST_LAUNCH_MS=$now
            traffic_launch_ss
        fi
        if (( redraw )); then
            traffic_draw_screen
            redraw=0
        fi
        read_key 0.25; rc=$?
        if (( rc == 2 )); then break
        elif (( rc == 1 )); then (( RESIZED )) && { RESIZED=0; redraw=1; }; continue
        fi
        case $KEY in
            THEME_CHANGED) redraw=1 ;;
            ESC|q|Q|v|V) break ;;
            UP|k) (( TW_SELECTED > 0 )) && TW_SELECTED=$((TW_SELECTED - 1)); (( TW_SELECTED < TW_SCROLL )) && TW_SCROLL=$TW_SELECTED; redraw=1 ;;
            DOWN|j) (( TW_SELECTED + 1 < ${#TW_VIEW_REF[@]} )) && TW_SELECTED=$((TW_SELECTED + 1)); (( TW_SELECTED >= TW_SCROLL + TW_VISIBLE_ROWS )) && TW_SCROLL=$((TW_SELECTED - TW_VISIBLE_ROWS + 1)); redraw=1 ;;
            PGUP) TW_SELECTED=$(( TW_SELECTED - TW_VISIBLE_ROWS )); (( TW_SELECTED < 0 )) && TW_SELECTED=0; TW_SCROLL=$(( TW_SELECTED - TW_VISIBLE_ROWS + 1 )); (( TW_SCROLL < 0 )) && TW_SCROLL=0; redraw=1 ;;
            PGDN) TW_SELECTED=$(( TW_SELECTED + TW_VISIBLE_ROWS )); (( TW_SELECTED >= ${#TW_VIEW_REF[@]} )) && TW_SELECTED=$(( ${#TW_VIEW_REF[@]} - 1 )); (( TW_SELECTED < 0 )) && TW_SELECTED=0; TW_SCROLL=$(( TW_SELECTED - TW_VISIBLE_ROWS + 1 )); (( TW_SCROLL < 0 )) && TW_SCROLL=0; redraw=1 ;;
            HOME) TW_SELECTED=0; TW_SCROLL=0; redraw=1 ;;
            END) TW_SELECTED=$(( ${#TW_VIEW_REF[@]} - 1 )); (( TW_SELECTED < 0 )) && TW_SELECTED=0; TW_SCROLL=$(( TW_SELECTED - TW_VISIBLE_ROWS + 1 )); (( TW_SCROLL < 0 )) && TW_SCROLL=0; redraw=1 ;;
            TAB)
                TW_CONTROL_FOCUS=$(( (TW_CONTROL_FOCUS + 1) % filter_count ))
                TW_FILTER=${TW_FILTERS[TW_CONTROL_FOCUS]}; TW_SELECTED=0; TW_SCROLL=0
                redraw=1 ;;
            RIGHT|LEFT)
                if [[ $KEY == RIGHT ]]; then TW_CONTROL_FOCUS=$(( (TW_CONTROL_FOCUS + 1) % filter_count ))
                else TW_CONTROL_FOCUS=$(( (TW_CONTROL_FOCUS - 1 + filter_count) % filter_count )); fi
                TW_FILTER=${TW_FILTERS[TW_CONTROL_FOCUS]}; TW_SELECTED=0; TW_SCROLL=0
                redraw=1 ;;
            r|R) TW_LAST_LAUNCH_MS=0; traffic_launch_ss; redraw=1 ;;
            SPACE) TW_PAUSED=$((1-TW_PAUSED)); (( ! TW_PAUSED )) && TW_LAST_LAUNCH_MS=0; redraw=1 ;;
            p|P) privacy_toggle; redraw=1 ;;
        esac
    done
    traffic_watch_stop
    ACTIVE_SCREEN_ID=dashboard
}
# ── Settings screen ──────────────────────────────────────────────────────────
edit_text() { # prompt current -> EDITED (rc 1 = cancelled)
    local v
    get_size
    printf '\e[%d;1H%s%s\e[K\e[?25h%s' "$ROWS" "$RESET" "$BG_INPUT" "$1 "
    IFS= read -re -i "$2" v || { printf '\e[?25l%s' "$RESET"; return 1; }
    printf '\e[?25l%s' "$RESET"
    EDITED="$(trim "$v")"
}

scan_settings_changed() {
    # Stop obsolete work immediately; otherwise leaving Settings could wait for probes
    # belonging to a section that has just been disabled.
    if (( CYCLE_RUNNING )); then
        kill_children
        CYCLE_RUNNING=0; CYCLE_TIMED_OUT=0
    fi
    REFRESH_REQ=1
    NEXT_AT=0
}

settings_screen() {
    local si=0 redraw=1 dir top=0 visible=10
    local -a names=("Theme" "Appearance" "ASCII mode" "Refresh interval" "History window" "Probe timeout" "Degraded RTT" "Proxy hostname" "Proxy port" "Proxy type" "Use proxy for monitor probes" "For the speed test use NetScope proxy" "Update IP checks every" "IP address family" "DNS test host" "GLOBAL providers scan" "GLOBAL sites scan" "INSIDE providers scan" "INSIDE sites scan" "GLOBAL mirrors scan" "INSIDE mirrors scan" "Encrypted SSH key backups" "Glossary" "Uninstall")
    while true; do
        if (( redraw )); then
            local i val shown chips vcolor total=${#names[@]}
            get_size
            visible=$(( ROWS - 11 )); (( visible < 3 )) && visible=3
            (( visible > total )) && visible=$total
            (( si < top )) && top=$si
            (( si >= top + visible )) && top=$((si - visible + 1))
            SCREEN=()
            for (( i = top; i < top + visible && i < ${#names[@]}; i++ )); do
                case $i in
                    0) SCREEN+=("${GRAY}$(printf '%*s' 4 '' | tr ' ' '-') APPEARANCE $(printf '%*s' 35 '' | tr ' ' '-')${RESET}") ;;
                    3) SCREEN+=("${GRAY}$(printf '%*s' 4 '' | tr ' ' '-') MONITORING $(printf '%*s' 34 '' | tr ' ' '-')${RESET}") ;;
                    7) SCREEN+=("${GRAY}$(printf '%*s' 4 '' | tr ' ' '-') ROUTING & DNS $(printf '%*s' 30 '' | tr ' ' '-')${RESET}") ;;
                    11) SCREEN+=("${GRAY}$(printf '%*s' 4 '' | tr ' ' '-') SPEED TEST ROUTING $(printf '%*s' 26 '' | tr ' ' '-')${RESET}") ;;
                    15) SCREEN+=("${GRAY}$(printf '%*s' 4 '' | tr ' ' '-') SCANNING $(printf '%*s' 36 '' | tr ' ' '-')${RESET}") ;;
                    21) SCREEN+=("${GRAY}$(printf '%*s' 4 '' | tr ' ' '-') SECURITY & SSH $(printf '%*s' 29 '' | tr ' ' '-')${RESET}") ;;
                    22) SCREEN+=("${GRAY}$(printf '%*s' 4 '' | tr ' ' '-') HELP $(printf '%*s' 38 '' | tr ' ' '-')${RESET}") ;;
                    23) SCREEN+=("${GRAY}$(printf '%*s' 4 '' | tr ' ' '-') APPLICATION $(printf '%*s' 32 '' | tr ' ' '-')${RESET}") ;;
                esac
                vcolor=$GREEN
                case $i in
                    0) chips="${PINK}${BAR_FULL}${BAR_FULL}${RESET}${ROSE}${BAR_FULL}${BAR_FULL}${RESET}${CYAN}${BAR_FULL}${BAR_FULL}${RESET}${GREEN}${BAR_FULL}${BAR_FULL}${RESET}"; val="< $(theme_name "$THEME") >  ${chips}" ;;
                    1) val="< ${APPEARANCE^^} >" ;;
                    2) (( UI_ASCII )) && val="on" || val="off" ;;
                    3) val="${INTERVAL} s" ;;
                    4) val="${WINDOW} cycles" ;;
                    5) val="${PROBE_TIMEOUT} s" ;;
                    6) val="${DEGRADED_RTT} ms" ;;
                    7) [[ -n $PROXY_HOST ]] && val=$PROXY_HOST || val="not set" ;;
                    8) [[ -n $PROXY_PORT ]] && val=$PROXY_PORT || val="not set" ;;
                    9) val="<${PROXY_TYPE}>"; [[ $PROXY_TYPE == none ]] && vcolor=$GRAY ;;
                    10) (( NETSCOPE_USE_PROXY )) && val="ON" || val="OFF" ;;
                    11)
                        case $SPEEDTEST_PROXY_MODE in
                            everything) val="< EVERYTHING >" ;;
                            failed) val="< ONLY NOT WORKING >" ;;
                            *) val="< OFF >"; vcolor=$GRAY ;;
                        esac ;;
                    12) val="<${IP_REFRESH_INTERVAL}s>" ;;
                    13) val="<${IP_FAMILY_MODE}>" ;;
                    14) val="$DNS_TEST_HOST" ;;
                    15) if (( SCAN_GLOBAL_PROVIDERS )); then val="ACTIVE"; vcolor=$GREEN; else val="INACTIVE"; vcolor=$GRAY; fi ;;
                    16) if (( SCAN_GLOBAL_SITES )); then val="ACTIVE"; vcolor=$GREEN; else val="INACTIVE"; vcolor=$GRAY; fi ;;
                    17) if (( SCAN_INSIDE_PROVIDERS )); then val="ACTIVE"; vcolor=$GREEN; else val="INACTIVE"; vcolor=$GRAY; fi ;;
                    18) if (( SCAN_INSIDE_SITES )); then val="ACTIVE"; vcolor=$GREEN; else val="INACTIVE"; vcolor=$GRAY; fi ;;
                    19) if (( SCAN_GLOBAL_MIRRORS )); then val="ACTIVE"; vcolor=$GREEN; else val="INACTIVE"; vcolor=$GRAY; fi ;;
                    20) if (( SCAN_INSIDE_MIRRORS )); then val="ACTIVE"; vcolor=$GREEN; else val="INACTIVE"; vcolor=$GRAY; fi ;;
                    21) if (( SSH_KEY_BACKUP )); then val="ON · GPG AES-256"; else val="OFF (default)"; vcolor=$GRAY; fi ;;
                    22) val="[ Open glossary ]" ;;
                    23) val="[ Uninstall Sakura NetScope ]" ;;
                esac
                if (( i == si )); then shown="${ROSE}${G_MARK}${RESET} ${BOLD}$(printf '%-32s' "${names[i]}")${RESET} ${vcolor}${val}${RESET}"
                else shown="  $(printf '%-32s' "${names[i]}") ${vcolor}${val}${RESET}"; fi
                SCREEN+=("$shown")
            done
            SCREEN+=("")
            draw_screen "Settings" "Up/Down select   Left/Right change   Enter edit/toggle   Esc back"
            redraw=0
        fi
        if ! read_key 0.4; then
            (( RESIZED )) && { RESIZED=0; redraw=1; }
            continue
        fi
        case $KEY in
            THEME_CHANGED) redraw=1 ;;
            ESC|q|Q)
                save_settings
                request_refresh
                return 0
                ;;
            UP|k) (( si > 0 )) && si=$((si - 1)); redraw=1 ;;
            DOWN|j) (( si < ${#names[@]} - 1 )) && si=$((si + 1)); redraw=1 ;;
            LEFT|RIGHT|ENTER|'+'|'-'|h|l)
                dir=1; [[ $KEY == LEFT || $KEY == '-' || $KEY == h ]] && dir=-1
                case $si in
                    0) theme_step "$dir"; init_colors; FOREST_W=-1; FOREST_CACHE_KEY=""; save_settings ;;
                    1) if [[ $APPEARANCE == dark ]]; then APPEARANCE=light; else APPEARANCE=dark; fi
                       init_colors; FOREST_W=-1; FOREST_CACHE_KEY=""; FOREST_CACHE_DATA=(); FOREST_CACHE_KEYS=(); save_settings ;;
                    2) UI_ASCII=$(( 1 - UI_ASCII )); init_glyphs; FOREST_W=-1; FOREST_CACHE_KEY="" ;;
                    3) set_num INTERVAL $(( INTERVAL + dir )) 2 60 ;;
                    4) set_num WINDOW $(( WINDOW + 5 * dir )) 5 100; (( MIN_SAMPLES > WINDOW )) && MIN_SAMPLES=$WINDOW ;;
                    5) set_num PROBE_TIMEOUT $(( PROBE_TIMEOUT + dir )) 1 10 ;;
                    6) set_num DEGRADED_RTT $(( DEGRADED_RTT + 25 * dir )) 25 1000 ;;
                    7)
                        if [[ $KEY == ENTER ]] && edit_text "Proxy hostname (empty = none):" "$PROXY_HOST"; then
                            if [[ -z $EDITED || $EDITED =~ ^[A-Za-z0-9._:-]+$ || $EDITED =~ ^\[[A-Fa-f0-9:.]+\]$ ]]; then PROXY_HOST=$EDITED; PROXY_HOST=${PROXY_HOST#[}; PROXY_HOST=${PROXY_HOST%]}
                            else STATUS_MSG="${RED}Invalid proxy hostname${RESET}"; MSG_UNTIL=$((SECONDS + 4)); fi
                            IP_PROXY_IP=""; IP_PROXY_LOC=""; IP_NEXT_AT=0; IP_INFO_LOADED=0
                        fi ;;
                    8)
                        if [[ $KEY == ENTER ]] && edit_text "Proxy port (1-65535):" "$PROXY_PORT"; then
                            if [[ -z $EDITED ]]; then PROXY_PORT=""
                            elif [[ $EDITED =~ ^[0-9]+$ ]] && (( 10#$EDITED >= 1 && 10#$EDITED <= 65535 )); then PROXY_PORT=$EDITED
                            else STATUS_MSG="${RED}Invalid proxy port${RESET}"; MSG_UNTIL=$((SECONDS + 4)); fi
                            IP_PROXY_IP=""; IP_PROXY_LOC=""; IP_NEXT_AT=0; IP_INFO_LOADED=0
                        fi ;;
                    9)
                        local -a proxy_types=(none http https socks)
                        local ti=0
                        for (( ti=0; ti<${#proxy_types[@]}; ti++ )); do [[ ${proxy_types[ti]} == "$PROXY_TYPE" ]] && break; done
                        ti=$(( (ti + dir + ${#proxy_types[@]}) % ${#proxy_types[@]} ))
                        PROXY_TYPE=${proxy_types[ti]}
                        if [[ $PROXY_TYPE == none ]]; then NETSCOPE_USE_PROXY=0; fi
                        IP_PROXY_IP=""; IP_PROXY_LOC=""; IP_NEXT_AT=0; IP_INFO_LOADED=0 ;;
                    10)
                        if (( NETSCOPE_USE_PROXY )); then NETSCOPE_USE_PROXY=0
                        elif [[ -z $PROXY_URL || $PROXY_EP == invalid ]]; then STATUS_MSG="${YELLOW}Set a valid proxy host, port and type first.${RESET}"; MSG_UNTIL=$((SECONDS + 4))
                        elif [[ -z $CURL_BIN ]]; then STATUS_MSG="${YELLOW}curl is required for proxy testing.${RESET}"; MSG_UNTIL=$((SECONDS + 4))
                        else NETSCOPE_USE_PROXY=1; fi ;;
                    11)
                        local -a speedtest_proxy_modes=(everything failed off)
                        local spi=0
                        for (( spi=0; spi<${#speedtest_proxy_modes[@]}; spi++ )); do [[ ${speedtest_proxy_modes[spi]} == "$SPEEDTEST_PROXY_MODE" ]] && break; done
                        spi=$(( (spi + dir + ${#speedtest_proxy_modes[@]}) % ${#speedtest_proxy_modes[@]} ))
                        SPEEDTEST_PROXY_MODE=${speedtest_proxy_modes[spi]} ;;
                    12) set_num IP_REFRESH_INTERVAL $(( IP_REFRESH_INTERVAL + 5 * dir )) 10 600; IP_NEXT_AT=0 ;;
                    13)
                        local -a ip_families=(auto ipv4 ipv6)
                        local fi=0
                        for (( fi=0; fi<${#ip_families[@]}; fi++ )); do [[ ${ip_families[fi]} == "$IP_FAMILY_MODE" ]] && break; done
                        fi=$(( (fi + dir + ${#ip_families[@]}) % ${#ip_families[@]} ))
                        IP_FAMILY_MODE=${ip_families[fi]}
                        IP_SYSTEM_IP=""; IP_SYSTEM_LOC=""; IP_REAL_IP=""; IP_REAL_LOC=""; IP_PROXY_IP=""; IP_PROXY_LOC=""
                        IP_NEXT_AT=0; IP_INFO_LOADED=0 ;;
                    14)
                        if [[ $KEY == ENTER ]] && edit_text "DNS test host:" "$DNS_TEST_HOST"; then
                            [[ $EDITED =~ ^[A-Za-z0-9][A-Za-z0-9.-]*$ ]] && DNS_TEST_HOST=$EDITED
                        fi ;;
                    15) SCAN_GLOBAL_PROVIDERS=$((1-SCAN_GLOBAL_PROVIDERS)); scan_settings_changed ;;
                    16) SCAN_GLOBAL_SITES=$((1-SCAN_GLOBAL_SITES)); scan_settings_changed ;;
                    17) SCAN_INSIDE_PROVIDERS=$((1-SCAN_INSIDE_PROVIDERS)); scan_settings_changed ;;
                    18) SCAN_INSIDE_SITES=$((1-SCAN_INSIDE_SITES)); scan_settings_changed ;;
                    19) SCAN_GLOBAL_MIRRORS=$((1-SCAN_GLOBAL_MIRRORS)); scan_settings_changed ;;
                    20) SCAN_INSIDE_MIRRORS=$((1-SCAN_INSIDE_MIRRORS)); scan_settings_changed ;;
                    21)
                        if (( SSH_KEY_BACKUP )); then SSH_KEY_BACKUP=0
                        elif command -v gpg >/dev/null 2>&1; then SSH_KEY_BACKUP=1
                        else STATUS_MSG="${YELLOW}GPG is required for encrypted SSH key backups${RESET}"; MSG_UNTIL=$((SECONDS + 6)); fi ;;
                    22) if [[ $KEY == ENTER ]]; then glossary_screen; redraw=1; fi ;;
                    23)
                        if [[ $KEY == ENTER ]]; then
                            tty_leave
                            if do_uninstall; then QUIT=1; return 0; fi
                            tty_enter
                            redraw=1
                        fi ;;
                esac
                resolve_proxy; save_settings; redraw=1 ;;
        esac
    done
}

# ── Install / uninstall (independent of any package manager) ─────────────────
INSTALL_STATE="unknown"; INSTALL_NOTE=""

write_desktop_entry() {
    local content tmp
    content="[Desktop Entry]
Type=Application
Name=Sakura NetScope
Comment=Network monitor with live application route monitoring
Exec=\"$INSTALL_PATH\"
Icon=preferences-system-network
Terminal=true
Categories=Network;Monitor;
"
    if [[ ! -f $DESKTOP_FILE || "$(<"$DESKTOP_FILE")" != "${content%$'\n'}" ]]; then
        if [[ $INSTALL_MODE == system ]]; then
            command -v sudo >/dev/null 2>&1 || { INSTALL_NOTE="sudo is required for system-wide installation"; return 1; }
            tmp="${DESKTOP_FILE}.new.$$"
            printf '%s' "$content" | sudo tee "$tmp" >/dev/null || { INSTALL_NOTE="could not write system desktop entry"; return 1; }
            sudo chmod 644 "$tmp" && sudo mv -f -- "$tmp" "$DESKTOP_FILE" || { sudo rm -f -- "$tmp" 2>/dev/null || true; INSTALL_NOTE="could not install system desktop entry"; return 1; }
        else
            mkdir -p -- "$DESKTOP_DIR" 2>/dev/null || return 1
            tmp="${DESKTOP_FILE}.new.$$"
            printf '%s' "$content" > "$tmp" || return 1
            chmod 644 "$tmp" 2>/dev/null || true
            mv -f -- "$tmp" "$DESKTOP_FILE" || return 1
        fi
    fi
    have update-desktop-database && { if [[ $INSTALL_MODE == system ]]; then sudo update-desktop-database "$DESKTOP_DIR" >/dev/null 2>&1 || true; else update-desktop-database "$DESKTOP_DIR" >/dev/null 2>&1 || true; fi; }
    return 0
}

version_of_file() { sed -n 's/^VERSION="\([0-9][0-9.]*\)"$/\1/p' "$1" 2>/dev/null | head -n1; }
version_is_newer() { [[ -n $1 && -n $2 && $(printf '%s\n%s\n' "$2" "$1" | sort -V | tail -n1) == "$1" && $1 != "$2" ]]; }

ensure_installed() {
    INSTALL_STATE="ok"; INSTALL_NOTE=""
    [[ $INSTALL_MODE == demo ]] && { INSTALL_STATE=demo; return 0; }
    if [[ $SELF != "$INSTALL_PATH" ]]; then
        local should_copy=0 was_missing=0 installed_version="" tmp
        if [[ ! -e $INSTALL_PATH ]]; then should_copy=1; was_missing=1; fi
        if [[ -e $INSTALL_PATH ]]; then
            installed_version="$(version_of_file "$INSTALL_PATH")"
            # Development builds used a 1.9.x sequence. The semver 1.1.0
            # family release must replace those snapshots rather than being
            # rejected as older by the normal version comparison.
            if [[ $VERSION == 1.1.0 && $installed_version == 1.9.* ]]; then should_copy=1
            elif version_is_newer "$VERSION" "$installed_version"; then should_copy=1
            elif version_is_newer "$installed_version" "$VERSION"; then INSTALL_STATE=older; INSTALL_NOTE="installed version $installed_version is newer than this file"; return 0
            fi
            cmp -s -- "$SELF" "$INSTALL_PATH" || [[ $should_copy == 1 ]] || should_copy=0
        fi
        if (( should_copy )); then
            if [[ $INSTALL_MODE == system ]]; then
                command -v sudo >/dev/null 2>&1 || { INSTALL_STATE=failed; INSTALL_NOTE="sudo is required to update $INSTALL_PATH"; return 1; }
                tmp="${INSTALL_PATH}.new.$$"
                sudo install -D -m 755 -- "$SELF" "$tmp" && [[ "$(version_of_file "$tmp")" == "$VERSION" ]] && sudo mv -f -- "$tmp" "$INSTALL_PATH" || { sudo rm -f -- "$tmp" 2>/dev/null || true; INSTALL_STATE=failed; INSTALL_NOTE="atomic update failed; old installation was kept"; return 1; }
            else
                mkdir -p -- "$INSTALL_DIR" 2>/dev/null || { INSTALL_STATE=failed; INSTALL_NOTE="could not create $INSTALL_DIR"; return 1; }
                tmp="${INSTALL_PATH}.new.$$"
                if ! cp -f -- "$SELF" "$tmp" || ! chmod +x "$tmp" || [[ "$(version_of_file "$tmp")" != "$VERSION" ]] || ! mv -f -- "$tmp" "$INSTALL_PATH"; then rm -f -- "$tmp"; INSTALL_STATE=failed; INSTALL_NOTE="atomic update failed; old installation was kept"; return 1; fi
            fi
            if (( was_missing )); then INSTALL_STATE=new; else INSTALL_STATE=updated; fi
        fi
    fi
    # Keep the command available through the existing ~/.local/bin PATH entry,
    # while the real application file lives inside the SakuraSuit directory.
    if [[ $INSTALL_MODE == local && -x $INSTALL_PATH ]]; then
        mkdir -p -- "$HOME/.local/bin" 2>/dev/null || true
        if [[ -d "$HOME/.local/bin/$APP" && ! -L "$HOME/.local/bin/$APP" ]]; then
            INSTALL_NOTE="legacy command path is a directory; could not create launcher link"
        else
            ln -sfn -- "$INSTALL_PATH" "$HOME/.local/bin/$APP" 2>/dev/null || true
        fi
    fi
    write_desktop_entry || { [[ -n $INSTALL_NOTE ]] || INSTALL_NOTE="menu entry could not be written"; }
    return 0
}

ask_yes_no() { # prompt default -> REPLY y|n
    local prompt=$1 default=${2:-n} a
    if [[ $default == y ]]; then printf '%s [Y/n]: ' "$prompt"; else printf '%s [y/N]: ' "$prompt"; fi
    read -r a || a=""
    a="${a,,}"
    if [[ -z $a ]]; then REPLY=$default; elif [[ $a == y || $a == yes ]]; then REPLY=y; else REPLY=n; fi
}

# Terminal-only flow:  sakura-netscope --uninstall   rc 0 = removed.
do_uninstall() {
    local f found=0 src bk stamp rmconf
    local -a targets=("$INSTALL_PATH" "$DESKTOP_FILE")
    [[ $INSTALL_MODE != system && -e $LEGACY_LOCAL_PATH ]] && targets+=("$LEGACY_LOCAL_PATH")
    print_tree
    printf '%sSakura NetScope uninstall%s\n' "$PINK" "$RESET"
    for f in "${targets[@]}"; do
        if [[ -e $f || -L $f ]]; then printf '  %s•%s %s\n' "$CYAN" "$RESET" "$f"; found=1; fi
    done
    [[ -d $CONF_DIR ]] && { printf '  %s•%s %s (optional user settings/data)\n' "$CYAN" "$RESET" "$CONF_DIR"; found=1; }
    if (( ! found )); then printf '%sNothing to remove — not installed.%s\n' "$YELLOW" "$RESET"; return 1; fi
    printf '\n'
    ask_yes_no "Do you want to uninstall Sakura NetScope?" n
    [[ $REPLY == y ]] || { printf '%sCancelled. Nothing was removed.%s\n' "$YELLOW" "$RESET"; return 1; }
    if [[ -e $INSTALL_PATH ]]; then
        ask_yes_no "Do you want to keep a copy of the script?" y
        if [[ $REPLY == y ]]; then
            src=$INSTALL_PATH
            printf -v stamp '%(%Y%m%d-%H%M%S)T' -1
            bk="$BACKUP_DIR/$APP-backup-$stamp.sh"
            if ! mkdir -p -- "$BACKUP_DIR" 2>/dev/null || ! cp -- "$src" "$bk" 2>/dev/null || ! chmod +x "$bk" 2>/dev/null; then
                printf '%sCould not save a copy to %s — nothing was removed.%s\n' "$YELLOW" "$BACKUP_DIR" "$RESET"
                return 1
            fi
            printf '%s%s Script copy saved:%s %s\n' "$GREEN" "$G_OK" "$RESET" "$bk"
        fi
    fi
    ask_yes_no "Also remove settings and providers (${CONF_DIR})?" n
    rmconf=$REPLY
    if [[ $INSTALL_MODE == system ]]; then
        if ! command -v sudo >/dev/null 2>&1; then printf '%sCannot remove system files: sudo is unavailable.%s\n' "$RED" "$RESET"; return 1; fi
        sudo rm -f -- "${targets[@]}" || { printf '%sCould not remove all system files.%s\n' "$RED" "$RESET"; return 1; }
        sudo update-desktop-database "$DESKTOP_DIR" >/dev/null 2>&1 || true
    else
        rm -f -- "${targets[@]}" || { printf '%sCould not remove all local files.%s\n' "$RED" "$RESET"; return 1; }
        have update-desktop-database && update-desktop-database "$DESKTOP_DIR" >/dev/null 2>&1 || true
    fi
    if [[ $rmconf == y ]]; then rm -rf -- "$CONF_DIR"; else rm -f -- "$INSTALL_CONF"; fi
    printf '%s%s Sakura NetScope was uninstalled (command and menu entry removed).%s\n' "$GREEN" "$G_BLOSSOM" "$RESET"
    return 0
}

# ── Main loop ────────────────────────────────────────────────────────────────
QUIT=0

adjust_interval() { # delta
    local n=$(( INTERVAL + $1 ))
    if set_num INTERVAL "$n" 2 60; then
        save_settings
        STATUS_MSG="${CYAN}Refresh interval: ${INTERVAL}s${RESET}"; MSG_UNTIL=$((SECONDS + 3))
    fi
}

move_sel() { # delta; one selector traverses GLOBAL then INSIDE
    local n list s
    [[ $FOCUS == 0 ]] && list=$LIST0 || list=$LIST1
    n=$(wc -w <<< "$list")
    s=$(( SEL[FOCUS] + $1 ))
    if (( s < 0 )); then
        if (( FOCUS == 1 )); then FOCUS=0; n=$(wc -w <<< "$LIST0"); s=$(( n - 1 )); else s=0; fi
    elif (( s >= n )); then
        if (( FOCUS == 0 )); then FOCUS=1; s=0; else s=$(( n - 1 )); fi
    fi
    SEL[FOCUS]=$s
}

# ── Speed test ───────────────────────────────────────────────────────────────
# Runs twice: once against the Iranian national network (INSIDE), once against
# the international internet (GLOBAL). Each run = latency, download, upload.
# The final numbers come from curl's own counters; the live number and the
# sparkline come from the interface byte counters in /proc/net/dev.
SPEED_SECONDS=${NETSCOPE_SPEED_SECONDS:-8}   # length of one download / upload phase
SPEED_UP_BYTES=16000000    # keep public LibreSpeed POST payload below common 20 MB limits
SPEED_CONF="$CONF_DIR/speedtest.conf"
ST_HEALTH_FILE="$CONF_DIR/speedtest-health.conf"
ST_ATTEMPT_LOG="$CONF_DIR/speedtest-attempts.log"
ST_FAILURE_COOLDOWN=600  # temporary transfer failures retry after ten minutes; direction-specific
# everything = proxy every GLOBAL transfer; failed = normal route first, NetScope proxy retry on failure;
# off = never use the NetScope proxy in Speed Test. INSIDE tests use the normal system route.
SPEEDTEST_PROXY_MODE="off"
ST_PROXY_ROUTE="direct"

ST_DEF_IN_DOWN=(
    # Public LibreSpeed test nodes in Tehran (official public server list), then mirrors.
    "https://speedme.ir/backend/garbage.php"
    "https://st.bardia.tech/backend/garbage.php"
    "https://mirror.arvancloud.ir/ubuntu/ls-lR.gz"
    "https://mirrors.pardisco.co/ubuntu/ls-lR.gz"
    "https://mirror.iranserver.com/ubuntu/ls-lR.gz"
    "https://mirror.aminidc.com/ubuntu/ls-lR.gz"
    "https://repo.iut.ac.ir/"
    "https://mirror.shatel.ir/"
)
ST_DEF_IN_UP=(
    # Public Iranian LibreSpeed nodes with matching POST upload endpoints.
    "https://speedme.ir/backend/empty.php"
    "https://st.bardia.tech/backend/empty.php"
    "https://fastme.ir/backend/empty.php"
)
ST_DEF_GL_DOWN=(
    # Cloudflare, regional OVHcloud and Hetzner test files, plus established fallbacks.
    "https://speed.cloudflare.com/__down?bytes=200000000"
    "https://st-be-rm2.infra.garr.it/garbage.php"
    "https://lil2-gra.speedtest.network.ovh.net/files/100Mb.dat"
    "https://fsn1-speed.hetzner.com/100MB.bin"
    "https://proof.ovh.net/files/100Mb.dat"
    "https://speedtest.tele2.net/100MB.zip"
    "https://download.thinkbroadband.com/100MB.zip"
    "https://speedtest.ftp.otenet.gr/files/test100Mb.db"
    "https://speedtest2.sox.rs/libre/backend/garbage.php"
    "https://lt1.backend.librespeed.org/garbage.php"
    "https://ams.speedtest.clouvider.net/backend/garbage.php"
    "https://fra.speedtest.clouvider.net/backend/garbage.php"
    "https://chispeed.sharktech.net/backend/garbage.php"
    "https://denspeed.sharktech.net/backend/garbage.php"
    "https://lasspeed.sharktech.net/backend/garbage.php"
    "https://laxspeed.sharktech.net/backend/garbage.php"
    "https://lon.speedtest.clouvider.net/backend/garbage.php"
    "https://la.speedtest.clouvider.net/backend/garbage.php"
    "https://nyc.speedtest.clouvider.net/backend/garbage.php"
    "https://uk1.backend.librespeed.org/garbage.php"
    "https://de1.backend.librespeed.org/garbage.php"
    "https://de4.backend.librespeed.org/garbage.php"
    "https://de3.backend.librespeed.org/garbage.php"
    "https://de5.backend.librespeed.org/garbage.php"
    "https://speedtest.kamilszczepanski.com/garbage.php"
    "https://speedtest.cesnet.cz/backend/garbage.php"
    "https://librespeed.turris.cz/backend/garbage.php"
    "https://speedtest.dsgroupmedia.com/backend/garbage.php"
    "https://librespeed.a573.net/backend/garbage.php"
    "https://za1.backend.librespeed.org/garbage.php"
)
ST_DEF_GL_UP=(
    "https://speed.cloudflare.com/__up"
    "https://st-be-rm2.infra.garr.it/empty.php"
    "https://speedtest.tele2.net/upload.php"
    "https://speedtest.ftp.otenet.gr/upload.php"
    "https://speedtest2.sox.rs/libre/backend/empty.php"
    "https://lt1.backend.librespeed.org/empty.php"
    "https://ams.speedtest.clouvider.net/backend/empty.php"
    "https://fra.speedtest.clouvider.net/backend/empty.php"
    "https://chispeed.sharktech.net/backend/empty.php"
    "https://denspeed.sharktech.net/backend/empty.php"
    "https://lasspeed.sharktech.net/backend/empty.php"
    "https://laxspeed.sharktech.net/backend/empty.php"
    "https://lon.speedtest.clouvider.net/backend/empty.php"
    "https://la.speedtest.clouvider.net/backend/empty.php"
    "https://nyc.speedtest.clouvider.net/backend/empty.php"
    "https://uk1.backend.librespeed.org/empty.php"
    "https://de1.backend.librespeed.org/empty.php"
    "https://de4.backend.librespeed.org/empty.php"
    "https://de3.backend.librespeed.org/empty.php"
    "https://de5.backend.librespeed.org/empty.php"
    "https://speedtest.kamilszczepanski.com/empty.php"
    "https://speedtest.cesnet.cz/backend/empty.php"
    "https://librespeed.turris.cz/backend/empty.php"
    "https://speedtest.dsgroupmedia.com/backend/empty.php"
    "https://librespeed.a573.net/backend/empty.php"
    "https://za1.backend.librespeed.org/empty.php"
)
ST_C0=(); ST_C1=(); ST_C2=(); ST_C3=(); ST_L=()
ST_UI=1; ST_ABORT=0; ST_FRAME=0; ST_CUR=-1
ST_PH=(wait wait wait wait)          # per row: wait | run | done | fail | skip
ST_VAL=("-" "-" "-" "-")              # per row: result text
ST_MBPS=(0 0 0 0)                     # per row: Mbps x100 (0 = none)
ST_APPROX=(0 0 0 0)
ST_SRV=("" "" "" "")                  # per row: server host
ST_LATTXT=("-" "-"); ST_LATMS=(0 0)
ST_PROG=0; ST_LIVEK=0; ST_LIVE_LAST=(0 0); ST_SPARK=(); ST_WHY=""; ST_LIVE_OK=0
# Transfer telemetry is row-scoped (Inside DL/UL, Global DL/UL). A single
# shared progress/rate value made one row inherit the next transfer's state.
ST_ROW_PROG=(0 0 0 0); ST_ROW_LIVEK=(0 0 0 0); ST_ROW_LIVE_OK=(0 0 0 0)
ST_PROXY_USED=(0 0); ST_PROXY_LABEL=""; ST_LATLABEL=("Latency" "Latency")
ST_ROW_ROUTE=("Normal route" "Normal route" "Normal route" "Normal route")
ST_ROW_PROXY_TRIED=(0 0 0 0); ST_LAT_PROXY=(0 0)
ST_ATTEMPT_SEQ=0; ST_TESTING_PHASE=""; ST_TESTING_TEXT=""
ST_RUNNING=0; ST_HAS_RESULT=0; ST_TESTED_LIST=("" "" "" ""); ST_TESTED_COUNT=(0 0 0 0); ST_OK_COUNT=(0 0 0 0); ST_ACTIVE_HOST=""
ST_HOSTS_IN=(); ST_HOSTS_GL=(); ST_SERVER_MODE="working"; ST_SERVER_SCROLL=0; ST_SERVER_MAX=0; ST_LIST_FILTERED=0
declare -A ST_SITE_DOWN=() ST_SITE_UP=() ST_SITE_PROXY=()
declare -A ST_HEALTH_DOWN=() ST_HEALTH_UP=()
declare -A ST_HEALTH_DOWN_UNTIL=() ST_HEALTH_UP_UNTIL=()
declare -A ST_HEALTH_DOWN_HTTP=() ST_HEALTH_UP_HTTP=()
declare -A ST_HEALTH_DOWN_CURL=() ST_HEALTH_UP_CURL=()
declare -A ST_HEALTH_DOWN_BYTES=() ST_HEALTH_UP_BYTES=()
declare -A ST_HEALTH_DOWN_REASON=() ST_HEALTH_UP_REASON=()
ST_FAIL_CLASS=temp; ST_FAIL_HTTP=000; ST_FAIL_CURL=0; ST_FAIL_BYTES=0; ST_FAIL_REASON=""
ST_RATING="N/A"
ST_LIST_PRIMARY_COUNT=0
ST_TITLE=("INSIDE" "GLOBAL")
ST_SUB=("national internet (Iranian servers)" "international internet")

st_load_conf() {
    ST_C0=("${ST_DEF_IN_DOWN[@]}"); ST_C1=("${ST_DEF_IN_UP[@]}")
    ST_C2=("${ST_DEF_GL_DOWN[@]}"); ST_C3=("${ST_DEF_GL_UP[@]}")
    [[ -f $SPEED_CONF ]] || return 0
    local line k v
    local -a n0=() n1=() n2=() n3=()
    while IFS= read -r line || [[ -n $line ]]; do
        line="$(trim "${line%$'\r'}")"
        [[ -z $line || $line == \#* || $line != *=* ]] && continue
        k="$(trim "${line%%=*}")"; v="$(trim "${line#*=}")"
        [[ $v =~ ^https?://[^[:space:]]+$ ]] || continue
        case $k in
            inside-down) n0+=("$v") ;;
            inside-up)   n1+=("$v") ;;
            global-down) n2+=("$v") ;;
            global-up)   n3+=("$v") ;;
        esac
    done < "$SPEED_CONF"
    (( ${#n0[@]} )) && ST_C0=("${n0[@]}")
    (( ${#n1[@]} )) && ST_C1=("${n1[@]}")
    (( ${#n2[@]} )) && ST_C2=("${n2[@]}")
    (( ${#n3[@]} )) && ST_C3=("${n3[@]}")
    return 0
}

write_speedtest_template() {
    if [[ -f $SPEED_CONF ]]; then printf 'Already exists: %s\n' "$SPEED_CONF"; return 0; fi
    mkdir -p -- "$CONF_DIR" || return 1
    {
        printf '# Sakura NetScope speed-test servers (tried in order, first one that works is used)\n'
        printf '# keys: inside-down  inside-up  global-down  global-up\n'
        printf '# Built-in lists now include multiple fallback endpoints per test type.\n'
        printf '# A key that appears here replaces the built-in list for that key.\n'
        printf '# download URLs must be big static files (or a size-on-demand endpoint);\n'
        printf '# upload URLs must accept the method documented for that endpoint (POST or PUT).\n\n'
        local u
        for u in "${ST_DEF_IN_DOWN[@]}"; do printf 'inside-down=%s\n' "$u"; done
        for u in "${ST_DEF_IN_UP[@]}";   do printf 'inside-up=%s\n' "$u"; done
        for u in "${ST_DEF_GL_DOWN[@]}"; do printf 'global-down=%s\n' "$u"; done
        for u in "${ST_DEF_GL_UP[@]}";   do printf 'global-up=%s\n' "$u"; done
    } > "$SPEED_CONF"
    printf 'Wrote %s\n' "$SPEED_CONF"
}

st_health_load() {
    ST_HEALTH_DOWN=(); ST_HEALTH_UP=()
    ST_HEALTH_DOWN_UNTIL=(); ST_HEALTH_UP_UNTIL=()
    ST_HEALTH_DOWN_HTTP=(); ST_HEALTH_UP_HTTP=()
    ST_HEALTH_DOWN_CURL=(); ST_HEALTH_UP_CURL=()
    ST_HEALTH_DOWN_BYTES=(); ST_HEALTH_UP_BYTES=()
    ST_HEALTH_DOWN_REASON=(); ST_HEALTH_UP_REASON=()
    [[ -r $ST_HEALTH_FILE ]] || return 0
    local scope host down up down_until up_until down_http down_curl down_bytes down_reason up_http up_curl up_bytes up_reason now
    now=$(date +%s 2>/dev/null || printf 0)
    while IFS='|' read -r scope host down up down_until up_until down_http down_curl down_bytes down_reason up_http up_curl up_bytes up_reason || [[ -n ${scope:-} ]]; do
        [[ $scope == 0 || $scope == 1 ]] || continue
        [[ ${host:-} =~ ^[A-Za-z0-9._:-]+$ ]] || continue
        # Legacy bad entries become a short temporary cooldown, not a permanent ban.
        [[ $down == bad ]] && { down=temp; down_until=$((now + 300)); down_reason="legacy failure; retry after cooldown"; }
        [[ $up == bad ]] && { up=temp; up_until=$((now + 300)); up_reason="legacy failure; retry after cooldown"; }
        case $down in ok|temp|unsupported) ST_HEALTH_DOWN["$scope|$host"]=$down ;; esac
        case $up in ok|temp|unsupported) ST_HEALTH_UP["$scope|$host"]=$up ;; esac
        [[ ${down_until:-} =~ ^[0-9]+$ ]] && ST_HEALTH_DOWN_UNTIL["$scope|$host"]=$down_until
        [[ ${up_until:-} =~ ^[0-9]+$ ]] && ST_HEALTH_UP_UNTIL["$scope|$host"]=$up_until
        ST_HEALTH_DOWN_HTTP["$scope|$host"]=${down_http:-000}; ST_HEALTH_DOWN_CURL["$scope|$host"]=${down_curl:-0}
        ST_HEALTH_DOWN_BYTES["$scope|$host"]=${down_bytes:-0}; ST_HEALTH_DOWN_REASON["$scope|$host"]=${down_reason:-}
        ST_HEALTH_UP_HTTP["$scope|$host"]=${up_http:-000}; ST_HEALTH_UP_CURL["$scope|$host"]=${up_curl:-0}
        ST_HEALTH_UP_BYTES["$scope|$host"]=${up_bytes:-0}; ST_HEALTH_UP_REASON["$scope|$host"]=${up_reason:-}
    done < "$ST_HEALTH_FILE"
}

st_health_mark() { # scope host kind status http curl bytes reason
    local scope=$1 host=$2 kind=$3 status=$4 http=${5:-000} curl_rc=${6:-0} bytes=${7:-0} reason=${8:-} key="$1|$2" now=0 until=0
    now=$(date +%s 2>/dev/null || printf 0)
    reason=${reason//|//}; reason=${reason//$'\n'/ }
    [[ $bytes =~ ^[0-9]+$ ]] || bytes=0
    case $status in
        temp) until=$((now + ST_FAILURE_COOLDOWN)) ;;
        unsupported) until=0 ;;
        ok) until=0; http=2xx; curl_rc=0; bytes=0; reason="" ;;
        *) status=temp; until=$((now + ST_FAILURE_COOLDOWN)) ;;
    esac
    if [[ $kind == down ]]; then
        ST_HEALTH_DOWN[$key]=$status; ST_HEALTH_DOWN_UNTIL[$key]=$until
        ST_HEALTH_DOWN_HTTP[$key]=$http; ST_HEALTH_DOWN_CURL[$key]=$curl_rc
        ST_HEALTH_DOWN_BYTES[$key]=$bytes; ST_HEALTH_DOWN_REASON[$key]=$reason
    else
        ST_HEALTH_UP[$key]=$status; ST_HEALTH_UP_UNTIL[$key]=$until
        ST_HEALTH_UP_HTTP[$key]=$http; ST_HEALTH_UP_CURL[$key]=$curl_rc
        ST_HEALTH_UP_BYTES[$key]=$bytes; ST_HEALTH_UP_REASON[$key]=$reason
    fi
}

st_health_save() {
    mkdir -p -- "$CONF_DIR" 2>/dev/null || return 1
    local tmp="$ST_HEALTH_FILE.tmp.$$" key host scope down up
    local -A health_keys=()
    for key in "${!ST_HEALTH_DOWN[@]}" "${!ST_HEALTH_UP[@]}"; do [[ -n $key ]] && health_keys[$key]=1; done
    (
        umask 077
        : > "$tmp" || exit 1
        for key in "${!health_keys[@]}"; do
            scope=${key%%|*}; host=${key#*|}
            [[ $host =~ ^[A-Za-z0-9._:-]+$ ]] || continue
            down=${ST_HEALTH_DOWN[$key]:--}; up=${ST_HEALTH_UP[$key]:--}
            printf '%s|%s|%s|%s|%s|%s|%s|%s|%s|%s|%s|%s|%s|%s\n' \
                "$scope" "$host" "$down" "$up" \
                "${ST_HEALTH_DOWN_UNTIL[$key]:-0}" "${ST_HEALTH_UP_UNTIL[$key]:-0}" \
                "${ST_HEALTH_DOWN_HTTP[$key]:-000}" "${ST_HEALTH_DOWN_CURL[$key]:-0}" "${ST_HEALTH_DOWN_BYTES[$key]:-0}" "${ST_HEALTH_DOWN_REASON[$key]:-}" \
                "${ST_HEALTH_UP_HTTP[$key]:-000}" "${ST_HEALTH_UP_CURL[$key]:-0}" "${ST_HEALTH_UP_BYTES[$key]:-0}" "${ST_HEALTH_UP_REASON[$key]:-}" >> "$tmp"
        done
    ) || { rm -f -- "$tmp"; return 1; }
    chmod 600 "$tmp" 2>/dev/null || true
    mv -f -- "$tmp" "$ST_HEALTH_FILE"
}

st_list() { # scope kind -> candidates; WORKING skips unsupported and cooling-down endpoints
    local scope=$1 kind=$2 url host status until now
    local -a candidates=() unknown=()
    ST_LIST_FILTERED=0
    case $(( scope * 2 + kind )) in
        0) ST_L=("${ST_C0[@]}") ;; 1) ST_L=("${ST_C1[@]}") ;;
        2) ST_L=("${ST_C2[@]}") ;; *) ST_L=("${ST_C3[@]}") ;;
    esac
    ST_LIST_PRIMARY_COUNT=0
    [[ $ST_SERVER_MODE == working ]] || return 0
    now=$(date +%s 2>/dev/null || printf 0)
    for url in "${ST_L[@]}"; do
        host=$(st_host "$url")
        if (( kind == 0 )); then
            status=${ST_HEALTH_DOWN["$scope|$host"]:-}; until=${ST_HEALTH_DOWN_UNTIL["$scope|$host"]:-0}
        else
            status=${ST_HEALTH_UP["$scope|$host"]:-}; until=${ST_HEALTH_UP_UNTIL["$scope|$host"]:-0}
        fi
        case $status in
            ok) candidates+=("$url") ;;
            unsupported) : ;; # wrong endpoint/method: recheck only in ALL
            temp) if [[ $until =~ ^[0-9]+$ ]] && (( until > now )); then :; else unknown+=("$url"); fi ;;
            bad) unknown+=("$url") ;; # legacy bad entries are treated as unknown
            *) unknown+=("$url") ;;
        esac
    done
    ST_LIST_PRIMARY_COUNT=${#candidates[@]}
    ST_L=("${candidates[@]}" "${unknown[@]}")
    ST_LIST_FILTERED=1
}

st_host() { local h=${1#*://}; h=${h%%/*}; h=${h##*@}; printf '%s' "$h"; }

st_server_capability() { # scope-index host -> BOTH | DOWNLOAD ONLY | UPLOAD ONLY
    local scope=$1 host=$2 u down=0 up=0; local -a dl=() ul=()
    if (( scope == 0 )); then dl=("${ST_C0[@]}"); ul=("${ST_C1[@]}"); else dl=("${ST_C2[@]}"); ul=("${ST_C3[@]}"); fi
    for u in "${dl[@]}"; do [[ $(st_host "$u") == "$host" ]] && down=1; done
    for u in "${ul[@]}"; do [[ $(st_host "$u") == "$host" ]] && up=1; done
    if (( down && up )); then printf 'BOTH'
    elif (( down )); then printf 'DOWNLOAD ONLY'
    elif (( up )); then printf 'UPLOAD ONLY'
    else printf 'UNKNOWN'; fi
}

st_attempt_log() { # scope kind host route outcome http curl bytes class reason
    local scope=$1 kind=$2 host=$3 route=$4 outcome=$5 http=$6 curl_rc=$7 bytes=$8 class=$9 reason=${10:-}
    local stamp tmp lines capability
    mkdir -p -- "$CONF_DIR" 2>/dev/null || return 0
    stamp=$(date '+%Y-%m-%dT%H:%M:%S%z' 2>/dev/null || printf 'time-unknown')
    # Keep endpoint capability next to every attempt so a missing upload URL
    # cannot be mistaken for an upload failure, and a DL failure cannot imply
    # that the same host is broken in both directions.
    capability=$(st_server_capability "$scope" "$host" 2>/dev/null || printf 'UNKNOWN')
    reason="capability=${capability}; ${reason}"
    reason=${reason//|//}; reason=${reason//$'\n'/ }
    [[ $class == temp ]] && reason+="; retry after ${ST_FAILURE_COOLDOWN}s cooldown"
    [[ $class == unsupported ]] && reason+="; retry only with ALL mode"
    ( umask 077
      if [[ ! -s $ST_ATTEMPT_LOG ]]; then
          printf '# timestamp|scope|transfer|host|route|result|http|curl_exit|bytes|classification: reason\n' >> "$ST_ATTEMPT_LOG"
      fi
      printf '%s|%s|%s|%s|%s|%s|%s|%s|%s|%s\n' \
        "$stamp" "$([[ $scope == 0 ]] && echo INSIDE || echo GLOBAL)" "$kind" "$host" "$route" "$outcome" "$http" "$curl_rc" "$bytes" "$class: $reason" >> "$ST_ATTEMPT_LOG"
    ) 2>/dev/null
    chmod 600 "$ST_ATTEMPT_LOG" 2>/dev/null || true
    if [[ -f $ST_ATTEMPT_LOG ]]; then
        lines=$(wc -l < "$ST_ATTEMPT_LOG" 2>/dev/null || echo 0)
        if (( lines > 301 )); then
            tmp="$ST_ATTEMPT_LOG.tmp.$$"
            { head -n 1 "$ST_ATTEMPT_LOG"; tail -n 300 "$ST_ATTEMPT_LOG"; } > "$tmp" 2>/dev/null && mv -f -- "$tmp" "$ST_ATTEMPT_LOG"
            chmod 600 "$ST_ATTEMPT_LOG" 2>/dev/null || true
        fi
    fi
}

# Speed-test route is explicitly selected per stage/attempt. It deliberately
# does not inherit NETSCOPE_USE_PROXY: that switch controls the monitor probes,
# while SPEEDTEST_PROXY_MODE controls only the GLOBAL speed-test servers.
st_curl_args() { # stage (0 INSIDE, 1 GLOBAL) -> ST_ARGS
    ST_ARGS=(-q -sS -L --connect-timeout 5 -o /dev/null)
    if [[ ${ST_PROXY_ROUTE:-direct} == netscope ]]; then
        [[ -n $EFF_PROXY && $PROXY_EP != invalid && $PROXY_TYPE != none ]] || return 1
        normalize_curl_proxy "$EFF_PROXY"
        ST_ARGS+=(--proxy "$CURL_PROXY_URL" --noproxy "")
    elif [[ ${SYS_PROXY_STATE:-} == active && ( ${SYS_PROXY_SOURCE:-} == *manual* || ${SYS_PROXY_SOURCE:-} == environment* ) && ${SYS_PROXY_URL:-} == *://* ]]; then
        normalize_curl_proxy "$SYS_PROXY_URL"
        ST_ARGS+=(--proxy "$CURL_PROXY_URL" --noproxy "")
    fi
    return 0
}

# bytes received / sent by the physical network interfaces (result ST_NB, -1 = unknown).
# Loopback and virtual devices (tun, wg, docker, veth, bridges) are skipped so that
# traffic is not counted twice when a tunnel is active.
NET_DEV=/proc/net/dev
st_net_bytes() { # rx|tx
    local dir=$1 line name sum=0 found=0
    local -a f
    [[ -r $NET_DEV ]] || { ST_NB=-1; return; }
    while IFS= read -r line; do
        [[ $line == *:* ]] || continue
        name=${line%%:*}; name=${name//[[:space:]]/}
        case $name in lo|tun*|tap*|wg*|docker*|veth*|br-*|virbr*|sing*|utun*|vmnet*|vboxnet*) continue ;; esac
        read -ra f <<< "${line#*:}"
        found=1
        if [[ $dir == rx ]]; then sum=$(( sum + ${f[0]:-0} )); else sum=$(( sum + ${f[8]:-0} )); fi
    done < "$NET_DEV"
    (( found )) && ST_NB=$sum || ST_NB=-1
}

st_ms() { # "1.234567" -> ST_MSV (integer milliseconds)
    local t=$1 int frac
    if [[ $t =~ ^([0-9]+)\.([0-9]+)$ ]]; then
        int=${BASH_REMATCH[1]}; frac="${BASH_REMATCH[2]}000"
        ST_MSV=$(( 10#$int * 1000 + 10#${frac:0:3} ))
    elif [[ $t =~ ^[0-9]+$ ]]; then ST_MSV=$(( 10#$t * 1000 ))
    else ST_MSV=0; fi
}

st_fmt() { # Mbps x100 -> ST_TXT  e.g. "87.40 Mbps (10.9 MB/s)"
    local n=$1 mb=$(( $1 / 8 ))
    printf -v ST_TXT '%d.%02d Mbps (%d.%d MB/s)' $(( n / 100 )) $(( n % 100 )) $(( mb / 100 )) $(( (mb % 100) / 10 ))
}

# Record each host's successful transfer once per row. The row counters avoid
# deriving UL OK from a mixed host union that also contains download-only URLs.
st_record_success() { # scope row kind host
    local scope=$1 row=$2 kind=$3 host=$4 key="$1|$4" previous=""
    if [[ $kind == down ]]; then
        previous=${ST_SITE_DOWN[$key]:-}
        st_fmt "$ST_RES"; ST_SITE_DOWN[$key]=$ST_TXT
        st_health_mark "$scope" "$host" down ok
    else
        previous=${ST_SITE_UP[$key]:-}
        st_fmt "$ST_RES"; ST_SITE_UP[$key]=$ST_TXT
        st_health_mark "$scope" "$host" up ok
    fi
    if [[ ! $previous =~ ^[0-9]+\.[0-9]+ ]]; then
        ST_OK_COUNT[row]=$(( ${ST_OK_COUNT[row]:-0} + 1 ))
    fi
}

# latency = TCP connect time, 4 tries; sets ST_LAT_MS ST_JIT_MS (rc 1 = unreachable)
st_latency() { # stage url
    local i out ms prev=-1 sum=0 n=0 jit=0 jn=0 metric='%{time_connect}'
    st_curl_args "$1" || return 1
    if [[ ${ST_PROXY_ROUTE:-direct} == netscope ]] || [[ $SYS_PROXY_STATE == active && ( $SYS_PROXY_SOURCE == *manual* || $SYS_PROXY_SOURCE == environment* ) ]]; then
        metric='%{time_total}'
    fi
    for i in 1 2 3; do
        out="$(LC_ALL=C "$CURL_BIN" "${ST_ARGS[@]}" -I --max-time 2 -w "$metric" "$2" 2>/dev/null)" || continue
        out=${out##*$'\n'}
        st_ms "$out"; ms=$ST_MSV
        (( ms < 1 )) && ms=1
        sum=$(( sum + ms )); n=$(( n + 1 ))
        if (( prev >= 0 )); then jit=$(( jit + (ms > prev ? ms - prev : prev - ms) )); jn=$(( jn + 1 )); fi
        prev=$ms
    done
    (( n > 0 )) || return 1
    ST_LAT_MS=$(( sum / n )); ST_JIT_MS=0
    (( jn > 0 )) && ST_JIT_MS=$(( jit / jn ))
    return 0
}

# Accumulate the transfer payload reported by curl. This is an estimate of
# test data usage (not wire overhead such as TLS/TCP headers or latency probes).
ST_TOTAL_BYTES=0
st_record_bytes() { # curl -w output file -> add size_download / size_upload
    local wf=$1 code nbytes total start
    [[ -f $wf ]] || return 0
    IFS=' ' read -r code nbytes total start _content_type < "$wf" || true
    [[ ${nbytes:-} =~ ^[0-9]+$ ]] || return 0
    ST_TOTAL_BYTES=$(( ${ST_TOTAL_BYTES:-0} + 10#$nbytes ))
}

st_classify_failure() { # kind, HTTP code, curl exit, bytes, content-type -> ST_FAIL_CLASS (unsupported vs temporary)
    local kind=$1 code=$2 curl_rc=$3 bytes=$4 ctype=${5:-unknown} ctype_lc minimum
    minimum=65536; [[ $kind == up ]] && minimum=262144
    ST_FAIL_CLASS=temp
    ctype_lc=${ctype,,}
    case $code in 404|405|410|501) ST_FAIL_CLASS=unsupported; return ;; esac
    if [[ $code == 2* && $kind == down && ( $ctype_lc == text/html* || $ctype_lc == application/json* ) ]]; then
        ST_FAIL_CLASS=unsupported; return
    fi
    if [[ $code == 2* ]] && (( curl_rc == 0 && bytes < minimum )); then ST_FAIL_CLASS=unsupported; return; fi
    ST_FAIL_CLASS=temp
}

# one transfer. rc 0 ok (ST_RES = Mbps x100), 1 failed (ST_WHY), 2 aborted by the user
st_phase() { # down|up stage url row
    ST_ATTEMPT_SEQ=$((ST_ATTEMPT_SEQ + 1))
    local kind=$1 stage=$2 url=$3 row=$4
    # Each curl attempt owns its own output/error files. Never reuse a shared
    # write-out file across scopes, phases, retries or fallback hosts.
    local wf="$TMPD/st_w_${ST_ATTEMPT_SEQ}" errf="$TMPD/st_err_${ST_ATTEMPT_SEQ}" cpid dir=rx
    local t0 last_t last_b b dt inst el crc line code bytes total start xfer ctype curl_err
    # Never allow a previous attempt's transfer result to survive into this one.
    ST_RES=0; ST_WHY=""; ST_TESTING_TEXT=""
    ST_FAIL_CLASS=temp; ST_FAIL_HTTP=000; ST_FAIL_CURL=0; ST_FAIL_BYTES=0; ST_FAIL_REASON=""
    ST_PROG=0; ST_LIVEK=0; ST_SPARK=(); ST_LIVE_OK=0
    ST_ROW_PROG[row]=0; ST_ROW_LIVEK[row]=0; ST_ROW_LIVE_OK[row]=0
    rm -f "$wf" "$errf"
    st_curl_args "$stage" || { ST_WHY="NetScope proxy is enabled but its host, port or type is invalid"; ST_FAIL_REASON=$ST_WHY; ST_FAIL_CLASS=temp; rm -f "$wf" "$errf"; return 1; }
    if [[ $kind == down ]]; then
        "$CURL_BIN" "${ST_ARGS[@]}" --max-time "$SPEED_SECONDS" \
            -w '%{http_code} %{size_download} %{time_total} %{time_starttransfer} %{content_type}' "$url" > "$wf" 2> "$errf" &
    else
        dir=tx
        if [[ $url == *://speedtest.tele2.net/upload.php ]]; then
            # Tele2 documents upload.php as an HTTP PUT endpoint (curl -T).
            "$CURL_BIN" "${ST_ARGS[@]}" --max-time "$SPEED_SECONDS" -T "$TMPD/st_up.bin" \
                -H 'Content-Type: application/octet-stream' \
                -w '%{http_code} %{size_upload} %{time_total} %{time_pretransfer} %{content_type}' "$url" > "$wf" 2> "$errf" &
        else
            "$CURL_BIN" "${ST_ARGS[@]}" --max-time "$SPEED_SECONDS" -X POST --data-binary "@$TMPD/st_up.bin" \
                -H 'Content-Type: application/octet-stream' \
                -w '%{http_code} %{size_upload} %{time_total} %{time_pretransfer} %{content_type}' "$url" > "$wf" 2> "$errf" &
        fi
    fi
    cpid=$!
    ACTIVE_IO_PID=$cpid
    now_ms; t0=$NOW_MS; last_t=$t0
    st_net_bytes "$dir"; last_b=$ST_NB
    ST_SPARK=(); ST_LIVEK=0; ST_PROG=0; ST_LIVE_OK=$(( last_b >= 0 ))
    ST_ROW_PROG[row]=0; ST_ROW_LIVEK[row]=0; ST_ROW_LIVE_OK[row]=$(( last_b >= 0 ))
    while kill -0 "$cpid" 2>/dev/null; do
        (( SHUTTING_DOWN )) && { terminate_process_tree "$cpid"; break; }
        if (( ST_UI )); then
            if read_key 0.1; then
                case $KEY in
                    SPACE|q|Q|ESC)
                        terminate_process_tree "$cpid"
                        wait "$cpid" 2>/dev/null || :
                        st_record_bytes "$wf"
                        [[ ${ACTIVE_IO_PID:-} == "$cpid" ]] && ACTIVE_IO_PID=""
                        rm -f "$wf" "$errf"
                        return 2 ;;
                    f|F) [[ $ST_SERVER_MODE == working ]] && ST_SERVER_MODE=all || ST_SERVER_MODE=working; (( ST_UI )) && st_draw ;;
                esac
            fi
        else
            read -rt 0.1 _ <> <(:) || :
        fi
        now_ms; el=$(( NOW_MS - t0 ))
        ST_PROG=$(( el * 100 / (SPEED_SECONDS * 1000) )); (( ST_PROG > 99 )) && ST_PROG=99
        ST_ROW_PROG[row]=$ST_PROG
        st_net_bytes "$dir"; b=$ST_NB; dt=$(( NOW_MS - last_t ))
        if (( dt >= 150 )); then
            if (( last_b >= 0 && b >= last_b )); then
                inst=$(( (b - last_b) * 8 / dt ))          # kbit/s
                if (( ST_LIVEK == 0 )); then ST_LIVEK=$inst; else ST_LIVEK=$(( (ST_LIVEK * 6 + inst * 4) / 10 )); fi
                ST_ROW_LIVEK[row]=$ST_LIVEK
                ST_SPARK+=("$ST_LIVEK")
                (( ${#ST_SPARK[@]} > 120 )) && ST_SPARK=("${ST_SPARK[@]: -120}")
            fi
            last_t=$NOW_MS; last_b=$b
        fi
        (( ST_UI )) && st_draw
    done
    wait "$cpid"; crc=$?
    curl_err="$(tail -n 1 "$errf" 2>/dev/null || true)"
    curl_err=${curl_err//|//}; curl_err=${curl_err//$'\n'/ }; curl_err=${curl_err:0:180}
    ST_LIVE_LAST[$stage]=$ST_LIVEK
    st_record_bytes "$wf"
    [[ ${ACTIVE_IO_PID:-} == "$cpid" ]] && ACTIVE_IO_PID=""
    line=""; [[ -f $wf ]] && read -r line < "$wf"
    read -r code bytes total start ctype <<< "$line"
    code=${code:-000}; bytes=${bytes:-0}; ctype=${ctype:-unknown}
    if ! [[ $bytes =~ ^[0-9]+$ ]]; then bytes=0; fi
    ST_FAIL_HTTP=$code; ST_FAIL_CURL=$crc; ST_FAIL_BYTES=$bytes
    if [[ $kind == down ]]; then
        local ctype_lc=${ctype,,}
        if [[ $code == 2* && ( $ctype_lc == text/html* || $ctype_lc == application/json* ) ]]; then
            ST_WHY="unexpected download content type ${ctype} (expected a file payload)"; [[ -n $curl_err ]] && ST_WHY+="; curl: $curl_err"
            st_classify_failure "$kind" "$code" "$crc" "$bytes" "$ctype"; ST_FAIL_REASON=$ST_WHY
            ST_ROW_PROG[row]=0; ST_ROW_LIVEK[row]=0; ST_ROW_LIVE_OK[row]=0
            ST_PROG=0; ST_LIVEK=0; ST_SPARK=(); ST_LIVE_OK=0
            rm -f "$wf" "$errf"; return 1
        fi
        if [[ $code != 2* ]]; then
            ST_WHY="HTTP $code (curl exit $crc, ${bytes} bytes received, ${ctype})"; [[ -n $curl_err ]] && ST_WHY+="; curl: $curl_err"
            st_classify_failure "$kind" "$code" "$crc" "$bytes" "$ctype"; ST_FAIL_REASON=$ST_WHY
            ST_ROW_PROG[row]=0; ST_ROW_LIVEK[row]=0; ST_ROW_LIVE_OK[row]=0
            ST_PROG=0; ST_LIVEK=0; ST_SPARK=(); ST_LIVE_OK=0
            rm -f "$wf" "$errf"; return 1
        fi
        if (( bytes < 65536 )); then
            ST_WHY="insufficient download data (${bytes} bytes; minimum 65536; curl exit $crc; ${ctype})"; [[ -n $curl_err ]] && ST_WHY+="; curl: $curl_err"
            st_classify_failure "$kind" "$code" "$crc" "$bytes" "$ctype"; ST_FAIL_REASON=$ST_WHY
            ST_ROW_PROG[row]=0; ST_ROW_LIVEK[row]=0; ST_ROW_LIVE_OK[row]=0
            ST_PROG=0; ST_LIVEK=0; ST_SPARK=(); ST_LIVE_OK=0
            rm -f "$wf" "$errf"; return 1
        fi
        # curl 28 is an expected time-limit completion for a sufficiently large
        # download; other curl errors invalidate the sample.
        if (( crc != 0 && crc != 28 )); then
            ST_WHY="curl error $crc after ${bytes} bytes received (${ctype})"; [[ -n $curl_err ]] && ST_WHY+="; curl: $curl_err"
            st_classify_failure "$kind" "$code" "$crc" "$bytes" "$ctype"; ST_FAIL_REASON=$ST_WHY
            ST_ROW_PROG[row]=0; ST_ROW_LIVEK[row]=0; ST_ROW_LIVE_OK[row]=0
            ST_PROG=0; ST_LIVEK=0; ST_SPARK=(); ST_LIVE_OK=0
            rm -f "$wf" "$errf"; return 1
        fi
    else
        if [[ $code != 2* ]]; then
            ST_WHY="upload rejected (HTTP $code; curl exit $crc; ${bytes} bytes sent)"; [[ -n $curl_err ]] && ST_WHY+="; curl: $curl_err"
            st_classify_failure "$kind" "$code" "$crc" "$bytes" "$ctype"; ST_FAIL_REASON=$ST_WHY
            ST_ROW_PROG[row]=0; ST_ROW_LIVEK[row]=0; ST_ROW_LIVE_OK[row]=0
            ST_PROG=0; ST_LIVEK=0; ST_SPARK=(); ST_LIVE_OK=0
            rm -f "$wf" "$errf"; return 1
        fi
        if (( crc != 0 )); then
            ST_WHY="upload not acknowledged (curl exit $crc; HTTP $code; ${bytes} bytes sent)"; [[ -n $curl_err ]] && ST_WHY+="; curl: $curl_err"
            st_classify_failure "$kind" "$code" "$crc" "$bytes" "$ctype"; ST_FAIL_REASON=$ST_WHY
            ST_ROW_PROG[row]=0; ST_ROW_LIVEK[row]=0; ST_ROW_LIVE_OK[row]=0
            ST_PROG=0; ST_LIVEK=0; ST_SPARK=(); ST_LIVE_OK=0
            rm -f "$wf" "$errf"; return 1
        fi
        if (( bytes < 262144 )); then
            ST_WHY="upload too small (${bytes} bytes; minimum 262144)"; [[ -n $curl_err ]] && ST_WHY+="; curl: $curl_err"
            st_classify_failure "$kind" "$code" "$crc" "$bytes" "$ctype"; ST_FAIL_REASON=$ST_WHY
            ST_ROW_PROG[row]=0; ST_ROW_LIVEK[row]=0; ST_ROW_LIVE_OK[row]=0
            ST_PROG=0; ST_LIVEK=0; ST_SPARK=(); ST_LIVE_OK=0
            rm -f "$wf" "$errf"; return 1
        fi
        ST_APPROX[row]=0
    fi
    st_ms "$total"; total=$ST_MSV; st_ms "$start"; start=$ST_MSV
    xfer=$(( total - start )); (( xfer < 300 )) && xfer=$total
    if (( xfer <= 0 )); then
        ST_WHY="no valid transfer timing (HTTP $code; curl exit $crc; ${bytes} bytes)"; [[ -n $curl_err ]] && ST_WHY+="; curl: $curl_err"
        st_classify_failure "$kind" "$code" "$crc" "$bytes" "$ctype"; ST_FAIL_REASON=$ST_WHY
        rm -f "$wf" "$errf"; return 1
    fi
    ST_RES=$(( bytes * 8 / (xfer * 10) ))                 # Mbps x 100
    ST_FAIL_CLASS=ok; ST_FAIL_REASON="validated HTTP $code, curl exit $crc, ${bytes} bytes, ${ctype}"
    # Only validated HTTP/data results may complete a row. Failed attempts
    # leave the row empty while the next endpoint is tried.
    ST_ROW_PROG[row]=100
    ST_PROG=100
    rm -f "$wf" "$errf"
    return 0
}


# Keep a completed endpoint visible for one second after its measurements have
# already been committed to ST_SITE_* / health maps, then clear every live
# transfer cache before the next endpoint starts.
st_site_gap() { # row outcome(recorded|failed) -> 0 continue, 2 user cancelled
    local row=$1 outcome=${2:-recorded} until_ms
    ST_TESTING_TEXT="${ST_ACTIVE_HOST:-unknown} · ${ST_TESTING_PHASE^^} ${outcome}"
    (( ST_UI )) && st_draw
    if (( ST_UI )); then
        now_ms; until_ms=$((NOW_MS + 1000))
        while (( NOW_MS < until_ms )); do
            if read_key 0.1; then
                case $KEY in
                    SPACE|q|Q|ESC) ST_ABORT=1; return 2 ;;
                    f|F) [[ $ST_SERVER_MODE == working ]] && ST_SERVER_MODE=all || ST_SERVER_MODE=working ;;
                    THEME_CHANGED) : ;;
                esac
            fi
            st_draw
            now_ms
        done
    else
        sleep 1
    fi
    ST_PROG=0; ST_LIVEK=0; ST_LIVE_OK=0; ST_SPARK=()
    ST_ROW_PROG[row]=0; ST_ROW_LIVEK[row]=0; ST_ROW_LIVE_OK[row]=0
    ST_ACTIVE_HOST=""; ST_TESTING_PHASE=""; ST_TESTING_TEXT=""
    (( ST_UI )) && st_draw
    return 0
}

# ── Speed test screen ─────────────────────────────────────────────────────────
st_petals() { # inner width -> ST_PET (a row of drifting petals)
    local pw=$1 i x s=""
    local -a cells=()
    for (( i = 0; i < pw; i++ )); do cells[i]=' '; done
    for (( i = 0; i <= pw / 7; i++ )); do
        x=$(( (i * 7 + ST_FRAME) % pw ))
        if (( i % 3 == 0 )); then cells[x]="${PINK}${G_BLOSSOM}${RESET}"
        elif (( i % 3 == 1 )); then cells[x]="${ROSE}${G_DOT}${RESET}"
        else cells[x]="${PINK}.${RESET}"; fi
    done
    for (( i = 0; i < pw; i++ )); do s+=${cells[i]}; done
    ST_PET=$s
}

st_spark() { # width -> ST_SP  (sparkline of the live speed of the running phase)
    local w=$1 i v max=1 lv n=${#ST_SPARK[@]} s="" start
    local -a lev
    if (( UI_ASCII )); then lev=('.' '_' '-' '=' '+' '*' '#' '@'); else lev=('▁' '▂' '▃' '▄' '▅' '▆' '▇' '█'); fi
    start=$(( n > w ? n - w : 0 ))
    for (( i = start; i < n; i++ )); do (( ST_SPARK[i] > max )) && max=${ST_SPARK[i]}; done
    for (( i = start; i < n; i++ )); do
        lv=$(( ST_SPARK[i] * 7 / max )); s+=${lev[lv]}
    done
    ST_SP="${ROSE}${s}${RESET}"
}

st_bar_row() { # action scope row bar-width action-width scope-width value-width
    local label=$1 scope=$2 row=$3 bw=$4 labelw=${5:-10} scopew=${6:-8} valuew=${7:-16} contentw=${8:-0}
    local st=${ST_PH[$3]} f i bar="" val val_num padded_label padded_scope proxy_mark="↗" lead="" row_cells centerpad
    (( UI_ASCII )) && proxy_mark="P"
    label=${label:0:labelw}; scope=${scope:0:scopew}
    printf -v padded_label '%-*s' "$labelw" "$label"
    printf -v padded_scope '%-*s' "$scopew" "$scope"
    case $st in
        run)
            f=$(( ${ST_ROW_PROG[row]:-0} * bw / 100 )); (( f < 1 )) && f=1; (( f > bw )) && f=$bw
            for (( i = 0; i < bw; i++ )); do
                if (( i < f - 1 )); then bar+="${PINK}${BAR_FULL}"
                elif (( i == f - 1 )); then bar+="${ROSE}${G_BLOSSOM}"
                else bar+="${GRAY}${BAR_EMPTY}"; fi
            done
            if (( ${ST_ROW_LIVE_OK[row]:-0} )); then
                printf -v val_num '%d.%02d MB/s' $(( ${ST_ROW_LIVEK[row]:-0} / 8000 )) $(( (${ST_ROW_LIVEK[row]:-0} % 8000) / 80 ))
                val="${ROSE}${val_num}${RESET}"
            else val="${GRAY}measuring${RESET}"; fi
            [[ ${ST_ROW_ROUTE[$row]:-Direct} == "NetScope proxy" ]] && val+=" ${YELLOW}${proxy_mark}${RESET}" ;;
        done)
            for (( i = 0; i < bw; i++ )); do bar+="${GREEN}${BAR_FULL}"; done
            local mb100=$(( ST_MBPS[row] / 8 ))
            printf -v val_num '%d.%02d MB/s' $((mb100 / 100)) $((mb100 % 100))
            val="${GREEN}${val_num}${RESET}"
            (( ST_APPROX[row] )) && val+=" ${GRAY}~${RESET}"
            [[ ${ST_ROW_ROUTE[$row]:-Direct} == "NetScope proxy" ]] && val+=" ${YELLOW}${proxy_mark}${RESET}"
            [[ ${ST_ROW_PROXY_TRIED[$row]:-0} == 1 && ${ST_ROW_ROUTE[$row]:-Direct} != "NetScope proxy" ]] && val+=" ${YELLOW}${proxy_mark}${RESET}" ;;
        fail)
            for (( i = 0; i < bw; i++ )); do bar+="${RED}${BAR_EMPTY}"; done
            val="${RED}failed${RESET}" ;;
        skip)
            for (( i = 0; i < bw; i++ )); do bar+="${GRAY}${BAR_EMPTY}"; done
            val="${GRAY}skipped${RESET}" ;;
        *)
            for (( i = 0; i < bw; i++ )); do bar+="${GRAY}${BAR_EMPTY}"; done
            val="${GRAY}-- MB/s${RESET}" ;;
    esac
    # Fixed label/scope/value cells make both progress bars exactly the same width.
    padr "$val" "$valuew"; val=$PADDED
    row_cells=$((labelw + scopew + bw + valuew + 5))
    centerpad=$(( (contentw - row_cells) / 2 )); (( centerpad < 0 )) && centerpad=0
    printf -v lead '%*s' "$centerpad" ''
    ST_ROW="${lead}${CYAN}${padded_label}${RESET} ${CYAN}${padded_scope}${RESET} ${bar}${RESET} ${GRAY}|${RESET} ${val}"
}

st_average() { # row indexes -> average successful transfer measurements
    local idx sum=0 n=0 host value num
    for idx in "$@"; do
        case $idx in
            0) for host in "${ST_HOSTS_IN[@]}"; do value=${ST_SITE_DOWN["0|$host"]:-}; if [[ $value =~ ^[0-9]+\.[0-9]+ ]]; then num=${value%% *}; num=${num//./}; sum=$((sum + 10#$num)); n=$((n+1)); fi; done ;;
            1) for host in "${ST_HOSTS_IN[@]}"; do value=${ST_SITE_UP["0|$host"]:-}; if [[ $value =~ ^[0-9]+\.[0-9]+ ]]; then num=${value%% *}; num=${num//./}; sum=$((sum + 10#$num)); n=$((n+1)); fi; done ;;
            2) for host in "${ST_HOSTS_GL[@]}"; do value=${ST_SITE_DOWN["1|$host"]:-}; if [[ $value =~ ^[0-9]+\.[0-9]+ ]]; then num=${value%% *}; num=${num//./}; sum=$((sum + 10#$num)); n=$((n+1)); fi; done ;;
            3) for host in "${ST_HOSTS_GL[@]}"; do value=${ST_SITE_UP["1|$host"]:-}; if [[ $value =~ ^[0-9]+\.[0-9]+ ]]; then num=${value%% *}; num=${num//./}; sum=$((sum + 10#$num)); n=$((n+1)); fi; done ;;
        esac
    done
    if (( n )); then
        local avg=$((sum / n)) mb=$((sum / n / 8))
        printf -v ST_AVG_TEXT '%d.%02d' $((mb / 100)) $((mb % 100))
    else ST_AVG_TEXT="--"; fi
}

st_host_failed() { # scope-index host -> 0 usable/unknown, 1 failed or cooling down
    local scope=$1 host=$2 key="$1|$2" now down up du uu
    now=$(date +%s 2>/dev/null || printf 0)
    down=${ST_HEALTH_DOWN[$key]:-}; up=${ST_HEALTH_UP[$key]:-}
    du=${ST_HEALTH_DOWN_UNTIL[$key]:-0}; uu=${ST_HEALTH_UP_UNTIL[$key]:-0}
    [[ ${ST_SITE_DOWN[$key]:-} == failed || ${ST_SITE_UP[$key]:-} == failed || \
       $down == unsupported || $up == unsupported || \
       ( $down == temp && $du =~ ^[0-9]+$ && $du -gt $now ) || \
       ( $up == temp && $uu =~ ^[0-9]+$ && $uu -gt $now ) ]]
}

st_best_worst() {
    local scope host key value whole frac num avg mb100
    local best=-1 worst=-1 best_host="--" worst_host="--"
    local -A totals=() counts=()
    for scope in 0 1; do
        if (( scope == 0 )); then local -a hosts=("${ST_HOSTS_IN[@]}"); else local -a hosts=("${ST_HOSTS_GL[@]}"); fi
        for host in "${hosts[@]}"; do
            key="$scope|$host"
            for value in "${ST_SITE_DOWN[$key]:-}" "${ST_SITE_UP[$key]:-}"; do
                if [[ $value =~ ^([0-9]+)\.([0-9]{1,2}) ]]; then
                    whole=${BASH_REMATCH[1]}; frac=${BASH_REMATCH[2]}00; frac=${frac:0:2}
                    num=$(( 10#$whole * 100 + 10#$frac ))
                    totals[$key]=$(( ${totals[$key]:-0} + num ))
                    counts[$key]=$(( ${counts[$key]:-0} + 1 ))
                fi
            done
        done
    done
    for key in "${!totals[@]}"; do
        (( ${counts[$key]:-0} > 0 )) || continue
        avg=$(( totals[$key] / counts[$key] ))
        if (( best < 0 || avg > best )); then best=$avg; best_host=${key#*|}; fi
        if (( worst < 0 || avg < worst )); then worst=$avg; worst_host=${key#*|}; fi
    done
    if (( best >= 0 )); then mb100=$((best / 8)); printf -v ST_BEST_SPEED '%d.%02d' $((mb100 / 100)) $((mb100 % 100)); ST_BEST_TEXT="$best_host (${ST_BEST_SPEED} MB/s)"; else ST_BEST_TEXT="--"; fi
    if (( worst >= 0 )); then mb100=$((worst / 8)); printf -v ST_WORST_SPEED '%d.%02d' $((mb100 / 100)) $((mb100 % 100)); ST_WORST_TEXT="$worst_host (${ST_WORST_SPEED} MB/s)"; else ST_WORST_TEXT="--"; fi
}

st_draw() {
    local w main_w side_w total_h main_h result_h i s r bw pw state scope_label scope_idx
    local proxy_title label labelw scopew valuew available scope_short live_line live_pad data_mb data_frac blank_left
    local -a main_body=() result_body=() site_body=() main_frame=() result_frame=() site_frame=()
    local -a hosts_in=() hosts_gl=() server_lines=()
    local host j cell1 marker isbad active_index=-1 server_visible proxy_mark="↗"
    (( UI_ASCII )) && proxy_mark="P"
    get_size
    (( COLS < 64 )) && { OUT=("Terminal too small: need 64 columns, have ${COLS}"); paint; return; }
    (( ROWS < 22 )) && { OUT=("Terminal too small: need 64x22, have ${COLS}x${ROWS}"); paint; return; }
    w=$((COLS - 2)); total_h=$((ROWS - 3))
    side_w=$((w * 34 / 100)); (( side_w < 28 )) && side_w=28
    main_w=$((w - side_w - 1)); (( main_w < 32 )) && { side_w=27; main_w=$((w-side_w-1)); }
    main_h=$((total_h * 43 / 100)); (( main_h < 8 )) && main_h=8
    (( main_h > total_h - 10 )) && main_h=$((total_h - 10))
    result_h=$((total_h - main_h - 1)); (( result_h < 9 )) && result_h=9
    # Invisible table columns: action, scope, fixed-width bar, and result.
    available=$((main_w - 4))
    if (( available < 40 )); then labelw=8; scopew=6; valuew=9; else labelw=10; scopew=8; valuew=16; fi
    bw=$((available - labelw - scopew - valuew - 5)); (( bw > 52 )) && bw=52; (( bw < 1 )) && bw=1
    pw=$((main_w - 4)); (( ST_RUNNING )) && ST_FRAME=$((ST_FRAME + 1)); st_petals "$pw"
    state=paused; (( ST_RUNNING )) && state=testing
    scope_label=${ST_ACTIVE_SCOPE:-inside}; [[ $scope_label == global ]] && scope_idx=1 || scope_idx=0
    case $SPEEDTEST_PROXY_MODE in
        everything) proxy_title="PROXY: EVERYTHING" ;;
        failed) proxy_title="PROXY: ONLY FAILED" ;;
        *) proxy_title="PROXY: OFF" ;;
    esac

    # Current endpoint sits above Download/Upload. Its configured capability
    # is explicit and direction-aware: this describes which URL lists contain
    # this host, while health is recorded independently for each direction.
    local current_server=${ST_ACTIVE_HOST:---} current_server_line current_server_pad current_cap="UNKNOWN" current_cap_short
    if [[ -n ${ST_ACTIVE_HOST:-} && $ST_ACTIVE_HOST != -- && $ST_ACTIVE_HOST != "no cached working endpoint" ]]; then
        current_cap=$(st_server_capability "$scope_idx" "$ST_ACTIVE_HOST")
    fi
    case $current_cap in
        "DOWNLOAD ONLY") current_cap_short="DL ONLY" ;;
        "UPLOAD ONLY") current_cap_short="UL ONLY" ;;
        BOTH) current_cap_short="BOTH" ;;
        *) current_cap_short="UNKNOWN" ;;
    esac
    if (( available < 43 )) && (( ${#current_server} > available - 12 )); then
        local host_room=$((available - 12))
        (( host_room < 4 )) && host_room=4
        current_server="${current_server:0:$((host_room - 1))}…"
    fi
    if (( available < 43 )); then
        current_server_line="${CYAN}CURRENT SERVER${RESET}"
        vlen "$current_server_line"; current_server_pad=$(( (available - VL) / 2 )); (( current_server_pad < 0 )) && current_server_pad=0
        printf -v current_server_line '%*s%s' "$current_server_pad" '' "$current_server_line"
        main_body+=("$current_server_line")
        current_server_line="${PINK}${current_server}${RESET}  ${YELLOW}${current_cap_short}${RESET}"
    else
        current_server_line="${CYAN}CURRENT SERVER${RESET}  ${PINK}${current_server}${RESET}  ${CYAN}TYPE:${RESET} ${YELLOW}${current_cap}${RESET}"
    fi
    vlen "$current_server_line"
    current_server_pad=$(( (available - VL) / 2 )); (( current_server_pad < 0 )) && current_server_pad=0
    printf -v current_server_line '%*s%s' "$current_server_pad" '' "$current_server_line"
    main_body+=("$current_server_line")
    # Two permanent aligned rows. Scope is its own fixed column, so DOWNLOAD/UPLOAD
    # never shift one another and the progress bars never resize with the labels.
    for s in 0 1; do
        r=$((scope_idx * 2 + s))
        [[ $s == 0 ]] && label="Download" || label="Upload"
        st_bar_row "$label" "${scope_label^^}" "$r" "$bw" "$labelw" "$scopew" "$valuew" "$available"
        main_body+=("$ST_ROW")
    done
    # Live cava-like throughput strip directly under Upload. ST_SPARK is
    # sampled from the active physical RX/TX counter and kept independent of
    # the fixed-width download/upload table columns.
    st_spark "$((available - 2))"
    local spark_row="" spark_pad=0
    # Keep the live CAVA-like graph, but drop the redundant LIVE caption.
    if (( ST_RUNNING )); then spark_row="${ST_SP}"; else spark_row="${GRAY}${ST_SP}${RESET}"; fi
    vlen "$spark_row"; spark_pad=$(( (available - VL) / 2 )); (( spark_pad < 0 )) && spark_pad=0
    printf -v spark_row '%*s%s' "$spark_pad" '' "$spark_row"
    local content_slots=$((main_h - 3)) top_slots=0 bottom_slots=0 core_rows=$(( ${#main_body[@]} + 1 ))
    (( content_slots < core_rows )) && content_slots=$core_rows
    top_slots=$(( (content_slots - core_rows) / 2 )); bottom_slots=$(( content_slots - core_rows - top_slots ))
    local -a centered_main=()
    for ((i=0; i<top_slots; i++)); do centered_main+=(""); done
    centered_main+=("${main_body[@]}" "$spark_row")
    for ((i=0; i<bottom_slots; i++)); do centered_main+=(""); done
    main_body=("${centered_main[@]}")
    # Keep the blossom row at the bottom; pause freezes the frame but does not
    # remove the petals.
    main_body+=("$ST_PET")

    local main_title server_title
    if (( main_w < 62 )); then
        case $SPEEDTEST_PROXY_MODE in everything) proxy_title="P:ALL" ;; failed) proxy_title="P:FAIL" ;; *) proxy_title="P:OFF" ;; esac
        scope_short=${scope_label^^}; scope_short=${scope_short:0:2}
        main_title="Speed · ${state^^} · ${proxy_title}"
        server_title="Servers · ${ST_SERVER_MODE^^}"
    else
        main_title="Speed Test · ${state} · ${proxy_title}"
        server_title="Test servers · ${ST_SERVER_MODE^^}"
    fi
    island_frame_build "$main_w" "$main_h" "$main_title" "$PINK" "${main_body[@]}"; main_frame=("${ISLAND_FRAME[@]}")

    local host down up
    st_average 0; local in_down=$ST_AVG_TEXT
    st_average 1; local in_up=$ST_AVG_TEXT
    st_average 2; local gl_down=$ST_AVG_TEXT
    st_average 3; local gl_up=$ST_AVG_TEXT
    # Per-row counters match the actual tested URL list; download-only hosts
    # must never inflate or suppress upload success counts.
    local in_dok=${ST_OK_COUNT[0]:-0} in_uok=${ST_OK_COUNT[1]:-0}
    local gl_dok=${ST_OK_COUNT[2]:-0} gl_uok=${ST_OK_COUNT[3]:-0}
    local in_dtot=${ST_TESTED_COUNT[0]:-0} in_utot=${ST_TESTED_COUNT[1]:-0} gl_dtot=${ST_TESTED_COUNT[2]:-0} gl_utot=${ST_TESTED_COUNT[3]:-0}
    st_average 0 2; local all_down=$ST_AVG_TEXT
    st_average 1 3; local all_up=$ST_AVG_TEXT

    # Derive a simple throughput grade from the mean of successful download
    # and upload results. This is a speed-test rating, not a general ISP verdict.
    ST_RATING="N/A"
    if (( ST_HAS_RESULT )); then
        local total_centi=0 total_n=0 valpart wholepart fracpart speed_mbps
        for valpart in "$all_down" "$all_up"; do
            if [[ $valpart =~ ^([0-9]+)\.([0-9]{1,2})$ ]]; then
                wholepart=${BASH_REMATCH[1]}; fracpart=${BASH_REMATCH[2]}00; fracpart=${fracpart:0:2}
                speed_mbps=$(( (10#$wholepart * 100 + 10#$fracpart) * 8 ))
                total_centi=$((total_centi + speed_mbps)); total_n=$((total_n + 1))
            fi
        done
        if (( total_n > 0 )); then
            speed_mbps=$((total_centi / total_n))
            if (( speed_mbps >= 10000 )); then ST_RATING=EXCELLENT
            elif (( speed_mbps >= 5000 )); then ST_RATING=GOOD
            elif (( speed_mbps >= 1000 )); then ST_RATING=DECENT
            elif (( speed_mbps >= 200 )); then ST_RATING=USABLE
            elif (( speed_mbps >= 50 )); then ST_RATING=POOR
            else ST_RATING=AWFUL; fi
        fi
    fi
    st_best_worst
    data_mb=$(( ${ST_TOTAL_BYTES:-0} / 1000000 )); data_frac=$(( (${ST_TOTAL_BYTES:-0} % 1000000) * 100 / 1000000 ))
    printf -v ST_DATA_USED '%d.%02d MB' "$data_mb" "$data_frac"

    local live_inside="--" live_global="--" rating_color="$CYAN" rating_label=$ST_RATING live_value
    if (( ST_RUNNING )); then
        printf -v live_value '%d.%02d MB/s' $((ST_LIVEK / 8000)) $(((ST_LIVEK % 8000) / 80))
        [[ $ST_ACTIVE_SCOPE == inside ]] && live_inside=$live_value || live_global=$live_value
    fi
    if (( ST_LIVE_LAST[0] > 0 )); then printf -v live_inside '%d.%02d MB/s' $((ST_LIVE_LAST[0] / 8000)) $(((ST_LIVE_LAST[0] % 8000) / 80)); fi
    if (( ST_LIVE_LAST[1] > 0 )); then printf -v live_global '%d.%02d MB/s' $((ST_LIVE_LAST[1] / 8000)) $(((ST_LIVE_LAST[1] % 8000) / 80)); fi
    if (( ST_RUNNING && ST_LIVEK > 0 )); then
        printf -v live_value '%d.%02d MB/s' $((ST_LIVEK / 8000)) $(((ST_LIVEK % 8000) / 80))
        [[ $ST_ACTIVE_SCOPE == inside ]] && live_inside=$live_value || live_global=$live_value
    fi
    clr_for "$ST_RATING"; rating_color=$CLR
    # Keep the Results table on fixed column stops.  The previous per-row
    # centring made each value row drift horizontally as its numbers changed.
    local result_header_line result_inside_line result_global_line result_metric_line
    printf -v result_header_line '%-12s%-15s%-15s%-12s%-10s' "SCOPE" "DOWNLOAD" "UPLOAD" "DL OK" "UL OK"
    printf -v result_inside_line '%-12s%-15s%-15s%-12s%-10s' "INSIDE" "${in_down} MB/s" "${in_up} MB/s" "${in_dok}/${in_dtot}" "${in_uok}/${in_utot}"
    printf -v result_global_line '%-12s%-15s%-15s%-12s%-10s' "GLOBAL" "${gl_down} MB/s" "${gl_up} MB/s" "${gl_dok}/${gl_dtot}" "${gl_uok}/${gl_utot}"
    printf -v result_metric_line '%-25s%-9s' "DATA USED   ~ ${ST_DATA_USED}" "RATING"
    result_metric_line+="${rating_color}${rating_label}${RESET}"
    if (( result_h < 15 || main_w < 70 )); then
        # Compact result table for short terminals: preserve every key metric
        # without allowing the lower rows to be clipped by the Island frame.
        result_body+=("IN  D:${in_down} U:${in_up}")
        result_body+=("GL  D:${gl_down} U:${gl_up}")
        result_body+=("${BOLD}${PINK}ALL D:${all_down} U:${all_up}${RESET}")
        result_body+=("LIVE  I:${live_inside} G:${live_global}")
        local lat_i="--" lat_g="--"
        (( ST_LATMS[0] > 0 )) && lat_i="${ST_LATMS[0]}ms"
        (( ST_LATMS[1] > 0 )) && lat_g="${ST_LATMS[1]}ms"
        result_body+=("LAT   I:${lat_i} G:${lat_g}")
        result_body+=("DATA ${ST_DATA_USED}  ${rating_color}${rating_label}${RESET}")
        result_body+=("BEST  ${ST_BEST_TEXT}")
        result_body+=("WORST ${ST_WORST_TEXT}")
    else
        result_body+=("${BOLD}${result_header_line}${RESET}")
        result_body+=("${result_inside_line}")
        result_body+=("")
        result_body+=("${result_global_line}")
        result_body+=("")
        result_body+=("${BOLD}${PINK}COMBINED    ${all_down} MB/s      ${all_up} MB/s${RESET}")
        result_body+=("")
        result_body+=("${result_metric_line}")
        result_body+=("")
        result_body+=("LIVE        INSIDE ${live_inside}     GLOBAL ${live_global}")
        local lat_i="--" lat_g="--"
        (( ST_LATMS[0] > 0 )) && lat_i="${ST_LATMS[0]}ms"
        (( ST_LATMS[1] > 0 )) && lat_g="${ST_LATMS[1]}ms"
        result_body+=("LATENCY     INSIDE ${lat_i}     GLOBAL ${lat_g}")
        result_body+=("")
        result_body+=("BEST        ${ST_BEST_TEXT}")
        result_body+=("WORST       ${ST_WORST_TEXT}")
    fi
    if (( ! ST_HAS_RESULT && ! ST_RUNNING )); then
        if (( result_h < 15 || main_w < 70 )); then
            result_body=("IN  D:-- U:--" "GL  D:-- U:--" "${BOLD}${PINK}ALL D:-- U:--${RESET}" "LIVE  I:-- G:--" "LAT   I:-- G:--" "DATA 0.00 MB  RATING --" "BEST  --" "WORST --")
        else
            local empty_inside_line empty_global_line empty_metric_line
            printf -v empty_inside_line '%-12s%-15s%-15s%-12s%-10s' "INSIDE" "--" "--" "0/0" "0/0"
            printf -v empty_global_line '%-12s%-15s%-15s%-12s%-10s' "GLOBAL" "--" "--" "0/0" "0/0"
            printf -v empty_metric_line '%-25s%-9s' "DATA USED   ~ 0.00 MB" "RATING"
            result_body=("${BOLD}${result_header_line}${RESET}" "$empty_inside_line" "" "$empty_global_line" "" "${BOLD}${PINK}COMBINED    --             --${RESET}" "${empty_metric_line}--" "" "LIVE        INSIDE --     GLOBAL --" "LATENCY     INSIDE --     GLOBAL --" "" "BEST        --" "WORST       --")
        fi
    fi

    # Centre each result row as a group, retaining the table's fixed spacing.
    for i in "${!result_body[@]}"; do
        vlen "${result_body[i]}"
        live_pad=$(( (main_w - VL - 4) / 2 )); (( live_pad < 0 )) && live_pad=0
        printf -v live_line '%*s%s' "$live_pad" '' "${result_body[i]}"
        result_body[i]=$live_line
    done
    # Vertically centre the compact results block as well as each line's
    # horizontal centring. The number of rows is capped to the island body.
    local result_slots=$((result_h - 2)) result_top=0 result_bottom=0
    local -a centered_result=()
    (( result_slots < ${#result_body[@]} )) && result_slots=${#result_body[@]}
    result_top=$(( (result_slots - ${#result_body[@]}) / 2 )); result_bottom=$((result_slots - ${#result_body[@]} - result_top))
    for ((i=0; i<result_top; i++)); do centered_result+=(""); done
    centered_result+=("${result_body[@]}")
    for ((i=0; i<result_bottom; i++)); do centered_result+=(""); done
    result_body=("${centered_result[@]}")
    island_frame_build "$main_w" "$result_h" "Results" "$PINK" "${result_body[@]}"; result_frame=("${ISLAND_FRAME[@]}")

    # One-column server list. The middle row stays aligned at the right panel's x position.
    st_load_conf
    for s in "${ST_C0[@]}" "${ST_C1[@]}"; do
        host=$(st_host "$s"); [[ " ${hosts_in[*]} " == *" $host "* ]] || hosts_in+=("$host")
    done
    for s in "${ST_C2[@]}" "${ST_C3[@]}"; do
        host=$(st_host "$s"); [[ " ${hosts_gl[*]} " == *" $host "* ]] || hosts_gl+=("$host")
    done
    server_lines+=("${BOLD}${PINK}INSIDE${RESET}")
    for host in "${hosts_in[@]}"; do
        isbad=0; st_host_failed 0 "$host" && isbad=1
        (( isbad )) && [[ $ST_SERVER_MODE == working && $ST_ACTIVE_HOST != "$host" ]] && continue
        marker="${GRAY}·${RESET}"; (( ST_RUNNING )) && [[ $ST_ACTIVE_SCOPE == inside && $ST_ACTIVE_HOST == "$host" ]] && marker="${PINK}${G_BLOSSOM}${RESET}"
        cell1="$marker "
        if (( isbad )); then cell1+="${RED}${host}${RESET}"; else cell1+="${CYAN}${host}${RESET}"; fi
        [[ ${ST_SITE_PROXY["0|$host"]:-0} == 1 ]] && cell1+=" ${YELLOW}${proxy_mark}${RESET}"
        [[ $ST_ACTIVE_SCOPE == inside && $ST_ACTIVE_HOST == "$host" && ST_RUNNING == 1 ]] && active_index=${#server_lines[@]}
        server_lines+=("$cell1")
    done
    server_lines+=("")
    server_lines+=("${BOLD}${PINK}GLOBAL${RESET}")
    for host in "${hosts_gl[@]}"; do
        isbad=0; st_host_failed 1 "$host" && isbad=1
        (( isbad )) && [[ $ST_SERVER_MODE == working && $ST_ACTIVE_HOST != "$host" ]] && continue
        marker="${GRAY}·${RESET}"; (( ST_RUNNING )) && [[ $ST_ACTIVE_SCOPE == global && $ST_ACTIVE_HOST == "$host" ]] && marker="${PINK}${G_BLOSSOM}${RESET}"
        cell1="$marker "
        if (( isbad )); then cell1+="${RED}${host}${RESET}"; else cell1+="${CYAN}${host}${RESET}"; fi
        [[ ${ST_SITE_PROXY["1|$host"]:-0} == 1 ]] && cell1+=" ${YELLOW}${proxy_mark}${RESET}"
        [[ $ST_ACTIVE_SCOPE == global && $ST_ACTIVE_HOST == "$host" && ST_RUNNING == 1 ]] && active_index=${#server_lines[@]}
        server_lines+=("$cell1")
    done
    server_visible=$((total_h - 2)); (( server_visible < 1 )) && server_visible=1
    ST_SERVER_MAX=$(( ${#server_lines[@]} - server_visible )); (( ST_SERVER_MAX < 0 )) && ST_SERVER_MAX=0
    if (( active_index >= 0 )); then ST_SERVER_SCROLL=$((active_index - server_visible / 2)); else ST_SERVER_SCROLL=0; fi
    (( ST_SERVER_SCROLL < 0 )) && ST_SERVER_SCROLL=0
    (( ST_SERVER_SCROLL > ST_SERVER_MAX )) && ST_SERVER_SCROLL=$ST_SERVER_MAX
    for ((j=ST_SERVER_SCROLL; j<${#server_lines[@]} && ${#site_body[@]}<server_visible; j++)); do site_body+=("${server_lines[j]}"); done
    island_frame_build "$side_w" "$total_h" "$server_title" "$PINK" "${site_body[@]}"; site_frame=("${ISLAND_FRAME[@]}")

    OUT=()
    for ((i=0; i<main_h; i++)); do OUT+=("${main_frame[i]}  ${site_frame[i]}"); done
    # The speed/result panes leave one vertical gap on the left. Pad that gap to
    # main_w + separator before continuing the right-hand island frame.
    printf -v blank_left '%*s' "$((main_w + 2))" ''
    OUT+=("${blank_left}${site_frame[main_h]}")
    for ((i=0; i<result_h; i++)); do OUT+=("${result_frame[i]}  ${site_frame[main_h+1+i]}"); done
    OUT+=("${GRAY}Space start/stop   q/Esc back   f Working/All${RESET}")
    paint
}

st_run_all() {
    local s k row url rc ok initial_route direct_why proxy_retry latency_done row_sum row_count url_index transfer_kind
    ST_PH=(wait wait wait wait); ST_VAL=("-" "-" "-" "-"); ST_APPROX=(0 0 0 0)
    ST_SRV=("" "" "" ""); ST_LATTXT=("-" "-"); ST_LATMS=(0 0); ST_ABORT=0; ST_WHY=""; ST_CUR=-1
    ST_PROXY_USED=(0 0); ST_PROXY_ROUTE=direct; ST_LIVE_LAST=(0 0)
    ST_ROW_ROUTE=("Normal route" "Normal route" "Normal route" "Normal route"); ST_ROW_PROXY_TRIED=(0 0 0 0); ST_LAT_PROXY=(0 0)
    ST_RUNNING=1; ST_ACTIVE_SCOPE=inside; ST_HAS_RESULT=0; ST_TOTAL_BYTES=0; ST_ATTEMPT_SEQ=0; ST_TESTING_PHASE=""; ST_TESTING_TEXT=""; ST_TESTED_LIST=("" "" "" ""); ST_TESTED_COUNT=(0 0 0 0); ST_OK_COUNT=(0 0 0 0); ST_ACTIVE_HOST=""
    ST_HOSTS_IN=(); ST_HOSTS_GL=(); ST_SITE_DOWN=(); ST_SITE_UP=(); ST_SITE_PROXY=()
    st_health_load
    resolve_proxy || true
    if [[ -n $PROXY_EP && $PROXY_EP != invalid && $PROXY_TYPE != none ]]; then
        ST_PROXY_LABEL="${PROXY_TYPE^^} ${PROXY_EP}"
    else
        ST_PROXY_LABEL="not configured"
    fi
    st_load_conf
    head -c "$SPEED_UP_BYTES" /dev/zero > "$TMPD/st_up.bin" 2>/dev/null
    for s in 0 1; do
        ST_ACTIVE_SCOPE=$([[ $s == 0 ]] && echo inside || echo global)
        latency_done=0
        # INSIDE always uses the normal system route. The new NetScope proxy
        # policy only applies to foreign/GLOBAL targets.
        initial_route=direct
        if (( s == 1 )) && [[ $SPEEDTEST_PROXY_MODE == everything ]]; then
            initial_route=netscope
            [[ -n $EFF_PROXY && $PROXY_EP != invalid && $PROXY_TYPE != none ]] && ST_PROXY_USED[s]=1
        fi
        for k in 0 1; do
            row=$(( s * 2 + k )); ST_CUR=$row
            # A new row starts clean. The latency probe runs before curl and may
            # redraw the screen, so never inherit the prior row's 100%/rate.
            ST_PH[row]=run; ST_PROG=0; ST_LIVEK=0; ST_SPARK=(); ST_LIVE_OK=0; ST_WHY=""
            ST_ROW_PROG[row]=0; ST_ROW_LIVEK[row]=0; ST_ROW_LIVE_OK[row]=0
            ST_MBPS[row]=0; ST_VAL[row]="-"
            st_list "$s" "$k"; ok=0; row_sum=0; row_count=0; url_index=0
            transfer_kind=$([[ $k == 0 ]] && echo down || echo up)
            if (( ${#ST_L[@]} == 0 )); then
                ST_PH[row]=skip
                ST_VAL[row]="no working server cached"
                ST_WHY="No unfailed or known-working endpoint is cached for ${ST_TITLE[s]} ${transfer_kind}; switch Test Servers to ALL to retry failed endpoints."
                ST_ACTIVE_HOST="no cached working endpoint"
                ST_TESTING_PHASE=$transfer_kind
                ST_TESTING_TEXT=""
                # Make the skipped phase visible before the next row starts;
                # otherwise the screen appears to jump straight to UP.
                st_site_gap "$row" skipped; rc=$?
                if (( rc == 2 )); then ST_ABORT=1; break 3; fi
                continue
            fi
            for url in "${ST_L[@]}"; do
                # If cached-good hosts produced a result, do not broaden the
                # WORKING run. Only fall back when all cached-good hosts failed.
                if [[ $ST_SERVER_MODE == working ]] && (( ST_LIST_FILTERED && url_index >= ST_LIST_PRIMARY_COUNT && row_count > 0 )); then break; fi
                ST_SRV[row]="$(st_host "$url")"
                ST_ACTIVE_HOST=${ST_SRV[row]}
                ST_TESTING_PHASE=$transfer_kind
                ST_TESTING_TEXT=""
                ST_RES=0; ST_WHY=""; ST_PROXY_ROUTE=$initial_route
                ST_PROG=0; ST_LIVEK=0; ST_LIVE_OK=0; ST_SPARK=()
                ST_ROW_PROG[row]=0; ST_ROW_LIVEK[row]=0; ST_ROW_LIVE_OK[row]=0
                ST_MBPS[row]=0; ST_VAL[row]="-"
                (( ST_UI )) && st_draw
                if (( s == 0 )); then [[ " ${ST_HOSTS_IN[*]} " == *" ${ST_SRV[row]} "* ]] || ST_HOSTS_IN+=("${ST_SRV[row]}")
                else [[ " ${ST_HOSTS_GL[*]} " == *" ${ST_SRV[row]} "* ]] || ST_HOSTS_GL+=("${ST_SRV[row]}"); fi
                case "|${ST_TESTED_LIST[row]}|" in
                    *"|${ST_SRV[row]}|"*) ;;
                    *) ST_TESTED_LIST[row]+="${ST_TESTED_LIST[row]:+|}${ST_SRV[row]}"; ST_TESTED_COUNT[row]=$((ST_TESTED_COUNT[row] + 1)) ;;
                esac
                ST_PROXY_ROUTE=$initial_route
                if [[ $initial_route == netscope ]]; then
                    ST_ROW_ROUTE[row]="NetScope proxy"
                    [[ -n $EFF_PROXY && $PROXY_EP != invalid && $PROXY_TYPE != none ]] && ST_SITE_PROXY["$s|${ST_SRV[row]}"]=1
                else ST_ROW_ROUTE[row]="Normal route"; fi
                if [[ $k == 0 ]] && (( ! latency_done )); then
                    latency_done=1
                    if [[ $ST_PROXY_ROUTE == netscope ]] || [[ $SYS_PROXY_STATE == active && ( $SYS_PROXY_SOURCE == *manual* || $SYS_PROXY_SOURCE == environment* ) ]]; then ST_LAT_PROXY[s]=1; else ST_LAT_PROXY[s]=0; fi
                    ST_LATTXT[s]="measuring..."; ST_SPARK=(); ST_PROG=0; (( ST_UI )) && st_draw
                    if st_latency "$s" "$url"; then
                        ST_LATMS[s]=$ST_LAT_MS
                        if [[ $ST_PROXY_ROUTE == netscope ]] || [[ $SYS_PROXY_STATE == active && ( $SYS_PROXY_SOURCE == *manual* || $SYS_PROXY_SOURCE == environment* ) ]]; then
                            ST_LAT_PROXY[s]=1
                            ST_LATTXT[s]="${ST_LAT_MS} ms (proxy round-trip, jitter ${ST_JIT_MS} ms)"
                        else
                            ST_LAT_PROXY[s]=0
                            ST_LATTXT[s]="${ST_LAT_MS} ms (TCP connect, jitter ${ST_JIT_MS} ms)"
                        fi
                    else
                        ST_LATMS[s]=0
                        if [[ $ST_PROXY_ROUTE == netscope ]]; then
                            ST_LAT_PROXY[s]=1
                            ST_LATTXT[s]="unavailable (proxy RTT request failed)"
                        else
                            ST_LAT_PROXY[s]=0
                            ST_LATTXT[s]="unavailable (latency request failed)"
                        fi
                    fi
                    # Latency is informational. A failed HEAD request must not skip a working transfer endpoint.
                fi
                st_phase "$([[ $k == 0 ]] && echo down || echo up)" "$s" "$url" "$row"; rc=$?
                if (( rc == 2 )); then ST_ABORT=1; break 3; fi
                if (( rc == 0 )); then
                    st_attempt_log "$s" "$transfer_kind" "${ST_SRV[row]}" "${ST_ROW_ROUTE[row]}" success "$ST_FAIL_HTTP" "$ST_FAIL_CURL" "$ST_FAIL_BYTES" ok "$ST_FAIL_REASON"
                    st_record_success "$s" "$row" "$transfer_kind" "${ST_SRV[row]}"
                    ok=1; row_sum=$((row_sum + ST_RES)); row_count=$((row_count + 1))
                    st_site_gap "$row" recorded; rc=$?
                    if (( rc == 2 )); then ST_ABORT=1; break 3; fi
                    if [[ $ST_SERVER_MODE == all ]]; then url_index=$((url_index + 1)); continue; fi
                    if (( ST_LIST_FILTERED && url_index < ST_LIST_PRIMARY_COUNT )); then url_index=$((url_index + 1)); continue; fi
                    break
                fi
                direct_why=$ST_WHY
                # A failed endpoint must never leave a full/green-looking
                # progress bar while the next endpoint is selected.
                ST_ROW_PROG[row]=0; ST_ROW_LIVEK[row]=0; ST_ROW_LIVE_OK[row]=0
                ST_PROG=0; ST_LIVEK=0; ST_LIVE_OK=0; ST_SPARK=()

                # In ONLY NOT WORKING mode, retry the very same failed GLOBAL
                # transfer through the configured NetScope proxy before moving
                # on to another server. Never proxy INSIDE traffic.
                proxy_retry=0
                if (( s == 1 )) && [[ $SPEEDTEST_PROXY_MODE == failed ]] && [[ -n $EFF_PROXY && $PROXY_EP != invalid && $PROXY_TYPE != none ]]; then
                    proxy_retry=1
                fi
                if (( proxy_retry )); then
                    # Keep both outcomes: a successful proxy retry must not erase
                    # the evidence that the direct route failed for this attempt.
                    st_attempt_log "$s" "$transfer_kind" "${ST_SRV[row]}" "Normal route" failed "$ST_FAIL_HTTP" "$ST_FAIL_CURL" "$ST_FAIL_BYTES" "$ST_FAIL_CLASS" "$ST_FAIL_REASON"
                    ST_ROW_PROXY_TRIED[row]=1
                    ST_PROXY_USED[s]=1; ST_PROXY_ROUTE=netscope; ST_ROW_ROUTE[row]="NetScope proxy"
                    ST_SITE_PROXY["$s|${ST_SRV[row]}"]=1
                    ST_WHY="${ST_SRV[row]}: normal-route transfer failed; retrying this transfer through NetScope proxy"
                    # only_not_working proxies the failed transfer itself, not latency.
                    (( ST_UI )) && st_draw
                    st_phase "$([[ $k == 0 ]] && echo down || echo up)" "$s" "$url" "$row"; rc=$?
                    if (( rc == 2 )); then ST_ABORT=1; break 3; fi
                    if (( rc == 0 )); then
                        st_attempt_log "$s" "$transfer_kind" "${ST_SRV[row]}" "NetScope proxy" success "$ST_FAIL_HTTP" "$ST_FAIL_CURL" "$ST_FAIL_BYTES" ok "$ST_FAIL_REASON"
                        st_record_success "$s" "$row" "$transfer_kind" "${ST_SRV[row]}"
                        ok=1; row_sum=$((row_sum + ST_RES)); row_count=$((row_count + 1))
                        st_site_gap "$row" recorded; rc=$?
                        if (( rc == 2 )); then ST_ABORT=1; break 3; fi
                        if [[ $ST_SERVER_MODE == all ]]; then url_index=$((url_index + 1)); continue; fi
                        if (( ST_LIST_FILTERED && url_index < ST_LIST_PRIMARY_COUNT )); then url_index=$((url_index + 1)); continue; fi
                        break
                    fi
                    st_attempt_log "$s" "$transfer_kind" "${ST_SRV[row]}" "NetScope proxy" failed "$ST_FAIL_HTTP" "$ST_FAIL_CURL" "$ST_FAIL_BYTES" "$ST_FAIL_CLASS" "$ST_FAIL_REASON"
                    ST_WHY="${ST_SRV[row]}: direct failed (${direct_why}); proxy retry failed (${ST_WHY})"
                else
                    ST_WHY="${ST_SRV[row]}: ${direct_why}; trying the next server"
                fi
                if [[ $k == 0 ]]; then
                    ST_SITE_DOWN["$s|${ST_SRV[row]}"]="failed"
                    st_health_mark "$s" "${ST_SRV[row]}" down "$ST_FAIL_CLASS" "$ST_FAIL_HTTP" "$ST_FAIL_CURL" "$ST_FAIL_BYTES" "$ST_FAIL_REASON"
                else
                    ST_SITE_UP["$s|${ST_SRV[row]}"]="failed"
                    st_health_mark "$s" "${ST_SRV[row]}" up "$ST_FAIL_CLASS" "$ST_FAIL_HTTP" "$ST_FAIL_CURL" "$ST_FAIL_BYTES" "$ST_FAIL_REASON"
                fi
                st_attempt_log "$s" "$transfer_kind" "${ST_SRV[row]}" "${ST_ROW_ROUTE[row]}" failed "$ST_FAIL_HTTP" "$ST_FAIL_CURL" "$ST_FAIL_BYTES" "$ST_FAIL_CLASS" "$ST_FAIL_REASON"
                st_site_gap "$row" failed; rc=$?
                if (( rc == 2 )); then ST_ABORT=1; break 3; fi
                url_index=$((url_index + 1))
            done
            if (( row_count > 0 )); then
                ST_PH[row]=done; ST_MBPS[row]=$((row_sum / row_count)); st_fmt "${ST_MBPS[row]}"; ST_VAL[row]=$ST_TXT; ST_WHY=""
            else ST_PH[row]=fail; ST_VAL[row]="failed"; ST_SRV[row]="${ST_SRV[row]:-none}"; fi
            ST_SPARK=(); ST_ROW_LIVEK[row]=0; ST_ROW_LIVE_OK[row]=0
            ST_ACTIVE_HOST=""; ST_TESTING_PHASE=""; ST_TESTING_TEXT=""
        done
    done
    ST_PROXY_ROUTE=direct
    for row in 0 1 2 3; do [[ ${ST_PH[row]} == wait || ${ST_PH[row]} == run ]] && ST_PH[row]=skip; done
    ST_CUR=done
    ST_RUNNING=0; ST_HAS_RESULT=1; ST_ACTIVE_HOST=""
    st_health_save || true
    rm -f "$TMPD/st_up.bin" "$TMPD"/st_w_* "$TMPD"/st_err_*
}

speedtest_screen() {
    local rc
    if [[ -z $CURL_BIN ]]; then
        STATUS_MSG="${YELLOW}speed test needs curl (see d: diagnostics)${RESET}"; MSG_UNTIL=$((SECONDS + 5)); return 0
    fi
    kill_children; CYCLE_RUNNING=0
    ST_UI=1; ST_RUNNING=0; ST_ACTIVE_SCOPE=inside; ST_SERVER_SCROLL=0; ST_SERVER_MAX=0; ST_SERVER_MODE=working; ST_HAS_RESULT=0; ST_CUR=-1
    st_load_conf; st_health_load
    ST_PH=(wait wait wait wait); ST_VAL=("-" "-" "-" "-")
    ST_SRV=("" "" "" ""); ST_LATTXT=("-" "-"); ST_PROXY_USED=(0 0)
    while true; do
        st_draw
        read_key 0.35; rc=$?
        (( rc == 2 )) && break
        if (( rc == 0 )); then
            case $KEY in
                f|F) [[ $ST_SERVER_MODE == working ]] && ST_SERVER_MODE=all || ST_SERVER_MODE=working ;;
                SPACE)
                    if (( ST_RUNNING )); then
                        ST_ABORT=1
                        [[ -n ${ACTIVE_IO_PID:-} ]] && terminate_process_tree "$ACTIVE_IO_PID"
                    else
                        st_run_all
                    fi
                    ;;
                q|Q|ESC) break ;;
                r|R) (( ST_HAS_RESULT )) && { ST_HAS_RESULT=0; ST_CUR=-1; ST_PH=(wait wait wait wait); ST_VAL=("-" "-" "-" "-"); } ;;
                THEME_CHANGED) : ;;
            esac
        fi
        (( RESIZED )) && RESIZED=0
    done
    ST_UI=0; ST_RUNNING=0
    NEXT_AT=0; NEED=1
}

run_speedtest_cli() { # --speedtest (no animation)
    local s k row
    if [[ -z $CURL_BIN ]]; then echo "speed test needs curl" >&2; return 1; fi
    ST_UI=0
    st_run_all
    for s in 0 1; do
        for k in 0 1; do
            row=$(( s * 2 + k ))
            printf '%-7s %-9s %-32s %s%s [route: %s]\n' "${ST_TITLE[s]}" "$([[ $k == 0 ]] && echo Download || echo Upload)" \
                "${ST_SRV[row]:--}" "${ST_VAL[row]}" "$( (( ST_APPROX[row] )) && echo ' (approx.)')" "${ST_ROW_ROUTE[row]}"
        done
        ST_LATLABEL[s]="Latency"
        if (( ST_LAT_PROXY[s] )) || [[ $SYS_PROXY_STATE == active && ( $SYS_PROXY_SOURCE == *manual* || $SYS_PROXY_SOURCE == environment* ) ]]; then ST_LATLABEL[s]="Proxy RTT"; fi
        printf '%-7s %-9s %s\n' "${ST_TITLE[s]}" "${ST_LATLABEL[s]}" "${ST_LATTXT[s]}"
    done
    if (( ST_PROXY_USED[1] )); then
        printf 'GLOBAL route: NetScope proxy (%s)\n' "$ST_PROXY_LABEL"
        printf 'Warning: proxy-based measurements may not represent direct ISP line speed.\n'
    elif [[ $SPEEDTEST_PROXY_MODE == everything ]]; then
        printf 'GLOBAL route: NetScope proxy requested, but no valid proxy route was available (%s).\n' "$ST_PROXY_LABEL"
    fi
}

## ── Glossary (Settings > Glossary) ─────────────────────────────────────────
# "#Heading" or "Term|Explanation". Keep '|' out of the explanations.
GLOSS=(
"#READING THE SCREEN"
"Internet|Overall connection state. CONNECTED: a GLOBAL target answers. LOCAL ONLY: only INSIDE targets answer. DISCONNECTED: nothing answers or there is no default route. UNKNOWN: not enough results yet."
"Network|How this computer is connected: Wi-Fi, Ethernet, mobile modem and so on."
"SSID|The name of the Wi-Fi network you are on."
"Interface|The name Linux gives to the network card, for example wlan0, wlp3s0 or enp2s0."
"Local IP|The address of this computer inside your home or office network, usually 192.168.x.x or 10.x.x.x. It is private and is NOT the address websites see."
"Public IP|The public address seen through the kernel system/default route, including a default-route VPN/TUN. Process-level proxy environment variables do not silently override this route; an explicitly detected desktop-wide manual proxy is respected."
"Direct IP|The public address queried through the physical network interface and its assigned source address, independently of the system default route and NetScope proxy. It can be unavailable when the VPN kill switch, firewall or routing policy blocks physical-interface traffic."
"Proxy IP|The public address seen through the proxy configured in NetScope. It is checked independently even when NetScope use this proxy for test is OFF. The three IP checks repeat at the configured interval."
"Gateway|Usually your router. A reply time shows how long it took to answer ping. No ICMP reply can simply mean ping is blocked."
"Proxy|A middle server your traffic can go through. reachable means NetScope could open a connection to it. UNREACHABLE means it could not."
"Endpoint|The address of the proxy as host:port, for example 127.0.0.1:2080. A port on 127.0.0.1 means the proxy runs on this same computer."
"Tunnel|A virtual network card (a VPN or TUN device) that can carry your traffic. ACTIVE (default route): most traffic goes through it. UP (not default route): it exists but is not the main path. NONE: no tunnel found."
"Tunnel IF|The name of that virtual card, for example tun0, wg0 or sing-tun."
"DNS|Turns a name like google.com into an IP address. If it fails, websites may not open even when the connection works."
"Refresh|How often a new measurement round starts. The dashboard title shows the interval and the last completed update."
"Monitor|ACTIVE: measurements are running. PAUSED: stopped by Space. NOT UPDATED YET means no measurement round has completed yet."
"Refresh (r)|Starts a fresh measurement round."
"Pause/resume (Space)|Temporarily stops or restarts automatic measurements."
"Settings (s)|Change appearance, monitoring, proxy, IP check interval, DNS and scan options."
"Diagnostics (d)|Shows system and network details that help troubleshoot problems."
"Test mirrors (t)|Checks whether Linux package mirrors respond."
"Speed test (w)|Measures download and upload speed against test servers."
"Traffic Watch|A live view of applications, their socket destinations, and whether the kernel routes each connection through the configured proxy, a TUN device, or a direct route."
"Flow|One network conversation identified by local and remote addresses and ports."
"SNI|The hostname sent in a TLS ClientHello when visible; Encrypted Client Hello can hide it."
"#THEME & APPEARANCE"
"Appearance (/)|Switches globally between Dark and Light without changing the selected colour palette. Works on non-text-input screens; the setting is saved automatically."
"Keyboard layout independence|On terminals supporting the Kitty Keyboard Protocol, shortcuts use the matching base-layout key position, so English shortcuts work with non-English layouts. Older terminals fall back to the characters sent by the active layout."
"Theme (, / .)|Comma selects the previous palette and period selects the next palette. The selected palette stays the same when Appearance changes."
"#THE PANELS (GLOBAL / INSIDE)"
"GLOBAL|Targets on the international internet."
"INSIDE|Targets on Iran's national (domestic) network. If INSIDE works and GLOBAL does not, you have national internet only."
"PROVIDERS|Companies that carry or host traffic: mobile operators, backbones, clouds, DNS services. Listed from most important and largest to smaller ones."
"SITES|Well-known websites. They tell you whether real services open, not only whether a network is alive."
"Status|CONNECTED: at least 60% of targets answer. DEGRADED: fewer answer. DISCONNECTED: none answer. UNKNOWN: still collecting results."
"Quality|A grade from EXCELLENT to AWFUL based on how many targets answer and their average ping."
"Reachable|X/Y: X targets answered in the latest round, out of Y targets that have finished warming up."
"Reachability|The percentage of recent checks that succeeded."
"Mean ping|The average ping time. A few slow replies can raise it."
"Median|The middle ping value; less affected by unusually high or low results."
"Loss|The percentage of ICMP checks that got no reply. When NetScope uses its proxy, this is the loss of HTTP round-trip checks instead."
"UP|A target that answered at least 80 percent of recent rounds and is not too slow."
"DEGRADED|A target that fails sometimes or answers slower than the slow-ping limit (setting degraded_rtt)."
"DOWN|A target that is not answering."
"WARMING UP|Fewer than min_samples rounds have run so far, so no verdict yet."
"PENDING|No result at all yet for this target."
"RTT|Round-trip time in milliseconds. With NetScope proxy testing ON, this is an HTTP round-trip through the proxy, not an ICMP ping."
"Bar and percent|The bar fills with the reachability percentage. The bar colour follows the state."
"#TECHNICAL TERMS"
"Ping|Sending a tiny message to a server and timing how long the answer takes. Shown in milliseconds (ms). Lower is better: under 40 ms feels instant, over 300 ms feels slow."
"Latency|The delay of the connection, usually measured as ping. It matters for calls, games and loading pages. It is a different thing from speed."
"Jitter|How much latency changes from one measurement to the next. High jitter makes calls and games stutter even when the average ping looks fine."
"Packet loss|The share of sent messages that get no reply. Even a small amount can affect calls and downloads."
"Reachable / reachability|Reachable means a target answers at all. It says nothing about how fast it is."
"ICMP|The protocol behind ping. Some servers and firewalls ignore it, which is why NetScope also uses HTTPS and DNS checks."
"HTTPS check|Tries to open a site securely. Any HTTP response, even 403 or 404, proves the server replied."
"DNS check|Asks that server to resolve a name. Used for DNS servers such as 8.8.8.8 or 1.1.1.1."
"via (i h d)|Which checks worked on the last round: i = ICMP (or proxy HTTP round-trip when NetScope proxy testing is ON), h = HTTPS, d = DNS/DoH."
"Host|The address a target is reached at: a domain name or an IP."
"Probe|One check of one target. A cycle checks every target once."
"Window|How many recent cycles are used for results."
"Provider / ISP / operator|A company that sells you internet or carries traffic, for example Irancell, Hamrah Aval (MCI), Rightel, Asiatech, Shatel or the Telecommunication Company of Iran (TCI, Mokhaberat)."
"Backbone / transit / tier-1|The big long-distance networks that connect countries and ISPs to each other, such as Lumen (Level3), NTT and Cogent. Reaching them shows your path out of the country is alive."
"Cloud provider|Companies that rent servers, for example AWS, Azure, Alibaba Cloud, DigitalOcean or ArvanCloud. Many websites live there."
"CDN|A content delivery network keeps copies of sites close to users to make them fast. Cloudflare, Akamai and ArvanCloud are CDNs."
"DNS resolver|A server that turns names into IP addresses, such as 8.8.8.8 (Google) or 1.1.1.1 (Cloudflare)."
"Anycast|One address served from many places at once, so you reach the nearest copy. Public DNS servers use it."
"National internet|Iran's domestic network of Iranian sites and services. It can keep working when international links are cut or filtered."
"Proxy (HTTP, HTTPS or SOCKS)|A relay for traffic. Set its hostname, port and type in Settings. Its public IP is checked independently, even when NetScope is not using it for tests."
"System proxy vs TUN|A system proxy is configured for applications that respect desktop/environment proxy settings. TUN mode creates a virtual network card that can carry the system's default route."
"Use proxy for monitor probes|When on, dashboard provider/site probes use the configured proxy. Speed Test has a separate proxy policy."
"Speed Test proxy policy|EVERYTHING sends all GLOBAL speed-test requests through the NetScope proxy. ONLY NOT WORKING tries the normal system route first and retries a failed download/upload through the NetScope proxy. OFF never uses the NetScope proxy for Speed Test. INSIDE tests stay on the normal system route."
"#LINUX MIRRORS"
"Mirror|A server that holds a copy of a distribution's software packages. apt (Debian, Ubuntu), dnf (Fedora) and pacman (Arch) download from mirrors."
"Flatpak / Flathub|Flathub (dl.flathub.org) is the main store for Flatpak apps. If it is DOWN, flatpak install cannot download."
"Snap Store|The service snap talks to (api.snapcraft.io) to find and download snaps."
"Why test them|A mirror that answers fast means package installs and updates will work. UP only proves it is reachable, so run the speed test for real throughput."
"Iranian mirrors|Mirrors hosted inside Iran. They keep working on the national network and are often the quickest way to install packages."
"#SPEED TEST (key w)"
"Download|How fast data comes to you. Used for browsing, video and file downloads."
"Upload|How fast data leaves you. Used for sending files, video calls and backups."
"Mbps vs MB/s|Mbps is megabits per second, the unit ISPs use. MB/s is megabytes per second, the unit download managers use. 8 Mbps equals 1 MB/s."
"INSIDE test|Runs against Iranian servers, so it shows the speed of the national network."
"GLOBAL test|Runs against international servers, so it shows the speed to the outside world. The separate Speed Test proxy policy controls whether these servers use the NetScope proxy."
"Server|The host that was used. If the first server fails, the next one in the list is tried."
"approx.|The upload server was not built for speed tests. The number is a fair estimate, not exact."
"Accuracy|Results change with time of day, Wi-Fi quality, other devices and the server. Repeat the test before trusting one number. The test uses real data, up to about 8 seconds of full speed per phase."
"Proxy warning|When a GLOBAL test uses the NetScope proxy, the result measures the proxy route and may not represent your direct ISP line speed."
"Custom servers|Run sakura-netscope --write-config to create speedtest.conf and put your own download and upload URLs there."
"#PRIVACY MODE (key p)"
"Privacy mode|Hides network details and shows sakura artwork so screenshots reveal less. Press p again to show details."
)

gloss_wrap() { # width text indent -> appends to SCREEN
    local width=$1 text=$2 ind=$3 line="" word
    set -f
    for word in $text; do
        if [[ -n $line ]] && (( ${#line} + ${#word} + 1 > width )); then
            SCREEN+=("${ind}${line}"); line=$word
        else line="${line:+$line }$word"; fi
    done
    [[ -n $line ]] && SCREEN+=("${ind}${line}")
    set +f
}

gloss_build() { # inner width
    local width=$1 e t d sep="" j sepw
    SCREEN=()
    sepw=$(( width < 34 ? width : 34 )); (( sepw < 12 )) && sepw=12
    for (( j=0; j<sepw; j++ )); do sep+="$B_H"; done
    for e in "${GLOSS[@]}"; do
        if [[ $e == \#* ]]; then
            if (( ${#SCREEN[@]} )); then SCREEN+=("" ""); fi
            SCREEN+=("${BOLD}${PINK}${e#\#}${RESET}")
            SCREEN+=("${GRAY}${sep}${RESET}" "")
        else
            t=${e%%|*}; d=${e#*|}
            SCREEN+=("${BOLD}${CYAN}${t}${RESET}")
            gloss_wrap $(( width - 2 )) "$d" "  "
            SCREEN+=("" "${GRAY}${sep}${RESET}" "")
        fi
    done
}

glossary_screen() {
    local off=0 vis w total key rc
    local -a ALL
    get_size
    while true; do
        w=$COLS; (( w < 40 )) && w=40
        gloss_build $(( w - 4 ))
        ALL=("${SCREEN[@]}"); total=${#ALL[@]}
        vis=$(( ROWS - 4 )); (( vis < 5 )) && vis=5
        (( off > total - vis )) && off=$(( total - vis )); (( off < 0 )) && off=0
        SCREEN=("${ALL[@]:off:vis}")
        draw_screen "Glossary  ($(( off + 1 ))-$(( off + ${#SCREEN[@]} )) of ${total})" "Up/Down PgUp/PgDn Home/End: scroll   q / Esc: back"
        read_key 0.5; rc=$?
        (( rc == 2 )) && return 0
        (( rc == 1 )) && continue
        case $KEY in
            THEME_CHANGED) : ;; # loop rebuilds every glossary line using the new palette
            q|Q|ESC) return 0 ;;
            UP) off=$(( off - 1 )) ;;
            DOWN) off=$(( off + 1 )) ;;
            PGUP) off=$(( off - vis + 1 )) ;;
            PGDN) off=$(( off + vis - 1 )) ;;
            HOME) off=0 ;;
            END) off=$total ;;
        esac
    done
}

request_refresh() {
    # `r` cancels a slow in-flight round and starts a fresh one without waiting on probes.
    if (( CYCLE_RUNNING )); then
        kill_children
        CYCLE_RUNNING=0; CYCLE_TIMED_OUT=0
    fi
    REFRESH_REQ=1
    FORCE_REDRAW=1
    FOREST_W=-1
    start_system_proxy_detection || true
}

on_key() {
    key_action_for "$KEY" || return 0
    case $KEY_ACTION in
        QUIT) QUIT=1 ;;
        REFRESH) request_refresh ;;
        PAUSE) PAUSED=$(( 1 - PAUSED )); (( ! PAUSED )) && NEXT_AT=0 ;;
        PRIVACY) privacy_toggle ;;
        FOCUS) FOCUS=$(( 1 - FOCUS )) ;;
        SELECT) case $KEY in UP) move_sel -1 ;; DOWN) move_sel 1 ;; esac ;;
        DETAILS) details_screen ;;
        SPEEDTEST) speedtest_screen ;;
        TRAFFIC_WATCH) traffic_watch_screen ;;
        SSH) ssh_screen ;;
        MIRRORS) system_mirrors_screen ;;
        SETTINGS) settings_screen ;;
        DIAGNOSTICS) diag_screen ;;
        INTERVAL)
            case $KEY in '+'|'=' ) adjust_interval 1 ;; '-'|'_' ) adjust_interval -1 ;; esac ;;
    esac
}

interactive() {
    local rc NEED=1
    ACTIVE_SCREEN_ID=dashboard
    tty_enter
    get_size
    NEXT_AT=0
    while (( ! QUIT )); do
        if load_system_proxy_result; then NEED=1; fi
        if load_ip_info_result; then NEED=1; fi
        start_ip_info_refresh
        PARTIAL_CHANGED=0
        ingest_partial_results
        if (( PARTIAL_CHANGED )); then NEED=1; PARTIAL_CHANGED=0; fi
        if cycle_finished; then
            if (( CYCLE_TIMED_OUT )); then kill_children; else reap_children; fi
            ingest_cycle; CYCLE_RUNNING=0; CYCLE_TIMED_OUT=0
            NEXT_AT=$(( SECONDS + INTERVAL )); NEED=1
        fi
        if (( ! CYCLE_RUNNING )) && { (( REFRESH_REQ )) || { (( ! PAUSED )) && (( SECONDS >= NEXT_AT )); }; }; then
            REFRESH_REQ=0; start_cycle; NEED=1
        fi
        if (( RESIZED )); then
            RESIZED=0; get_size
            FOREST_W=-1; FORCE_REDRAW=0
            NEED=1
        elif (( FORCE_REDRAW )); then
            FORCE_REDRAW=0; get_size; FOREST_W=-1
            NEED=1
        fi
        if (( NEED )); then
            NEED=0
            compose_frame; paint
        fi
        read_key 0.25; rc=$?
        if (( rc == 0 )); then
            on_key
            ACTIVE_SCREEN_ID=dashboard
            NEED=1
        elif (( rc == 2 )); then
            QUIT=1
        fi
        [[ -n $STATUS_MSG ]] && (( SECONDS >= MSG_UNTIL )) && { STATUS_MSG=""; NEED=1; }
    done
}

run_once() { # N cycles then print one frame
    local n=$1 k
    for (( k = 0; k < n; k++ )); do
        start_cycle
        while ! cycle_finished; do sleep 0.1; done
        if (( CYCLE_TIMED_OUT )); then kill_children; else reap_children; fi
        ingest_cycle; CYCLE_RUNNING=0; CYCLE_TIMED_OUT=0
    done
    start_ip_info_refresh
    if [[ -n $IP_INFO_PID ]]; then
        wait "$IP_INFO_PID" 2>/dev/null || :
        IP_INFO_PID=""
        load_ip_info_result || :
    fi
    SEL=(0 0); FOCUS=-1; NOSEL=1
    get_size
    compose_frame
    local l
    for l in "${OUT[@]}"; do printf '%s%s%s\n' "$RESET" "$l" "$RESET"; done
    # In one-shot colour output, restore the terminal rendition after any palette appearance.
    (( USE_COLOR )) && printf '\e[0m'
    return 0
}

usage() { awk 'NR > 1 { if (/^# =====/ && ++c == 2) exit; sub(/^# ?/, ""); print }' "$SELF"; }

cleanup() {
    (( CLEANUP_ACTIVE )) && return 0
    CLEANUP_ACTIVE=1
    SHUTTING_DOWN=1
    [[ -n $TMPD && -d $TMPD ]] && : > "$TMPD/.shutdown" 2>/dev/null || true
    if [[ ${ACTIVE_IO_PID:-} =~ ^[0-9]+$ ]]; then
        terminate_process_tree "$ACTIVE_IO_PID"
        wait "$ACTIVE_IO_PID" 2>/dev/null || true
        ACTIVE_IO_PID=""
    fi
    kill_children
    if [[ -n $SYS_PROXY_PID ]] && kill -0 "$SYS_PROXY_PID" 2>/dev/null; then
        terminate_process_tree "$SYS_PROXY_PID"
        wait "$SYS_PROXY_PID" 2>/dev/null || true
    fi
    SYS_PROXY_PID=""
    if [[ -n $IP_INFO_PID ]] && kill -0 "$IP_INFO_PID" 2>/dev/null; then
        terminate_process_tree "$IP_INFO_PID"
        wait "$IP_INFO_PID" 2>/dev/null || true
    fi
    IP_INFO_PID=""
    # Catch a direct background job started at the exact moment shutdown was
    # requested but not yet appended to CPIDS / the dedicated PID variable.
    local pending_job
    local -a pending_jobs=()
    while IFS= read -r pending_job; do [[ $pending_job =~ ^[0-9]+$ ]] && pending_jobs+=("$pending_job"); done < <(jobs -pr)
    for pending_job in "${pending_jobs[@]}"; do
        terminate_process_tree "$pending_job"
        wait "$pending_job" 2>/dev/null || true
    done
    traffic_watch_stop 2>/dev/null || true
    [[ -n $TMPD ]] && rm -rf -- "$TMPD"
    tty_leave
}

main() {
    local mode=interactive cycles="" do_install=1 arg requested_mode="" requested_theme="" env_theme="" requested_appearance="" env_appearance="" force_mode_screen=0
    [[ -n ${NETSCOPE_NO_INSTALL:-} ]] && do_install=0
    while (( $# )); do
        arg=$1
        case $arg in
            --once) mode=once; do_install=0 ;;
            --diag) mode=diag; do_install=0 ;;
            --uninstall|--remove) mode=uninstall ;;
            --install-mode) force_mode_screen=1 ;;
            --demo) requested_mode=demo ;;
            --local) requested_mode=local ;;
            --system) requested_mode=system ;;
            --write-config) mode=writeconf ;;
            --cycles) shift; cycles=${1:-}; [[ $cycles =~ ^[0-9]+$ ]] || { echo "--cycles needs a number" >&2; exit 2; } ;;
            --cols) shift; FORCE_COLS=${1:-}; [[ $FORCE_COLS =~ ^[0-9]+$ ]] || { echo "--cols needs a number" >&2; exit 2; } ;;
            --rows) shift; FORCE_ROWS=${1:-}; [[ $FORCE_ROWS =~ ^[0-9]+$ ]] || { echo "--rows needs a number" >&2; exit 2; } ;;
            --ascii) UI_ASCII=1 ;;
            --color) USE_COLOR=2 ;;
            --no-color) USE_COLOR=0 ;;
            --no-install) do_install=0 ;;
            --theme) shift; requested_theme=${1:-}; theme_index "$requested_theme" >/dev/null || { printf 'Unknown theme: %s\nValid themes: %s\n' "$requested_theme" "${THEME_SLUGS[*]}" >&2; exit 2; } ;;
            --appearance) shift; requested_appearance=${1:-}; [[ $requested_appearance == dark || $requested_appearance == light ]] || { printf 'Invalid appearance: %s (expected dark or light)\n' "$requested_appearance" >&2; exit 2; } ;;
            --list-themes) printf '%s\n' "${THEME_SLUGS[@]}"; exit 0 ;;
            --privacy) PRIVACY=1 ;;
            --speedtest) mode=speedtest; do_install=0 ;;
            --version) printf '%s %s\n' "$APP" "$VERSION"; exit 0 ;;
            -h|--help) usage; exit 0 ;;
            *) printf 'Unknown option: %s (try --help)\n' "$arg" >&2; exit 2 ;;
        esac
        shift
    done

    if (( USE_COLOR == 1 )); then
        { [[ -n ${NO_COLOR:-} ]] || [[ ${TERM:-} == dumb ]] || [[ ! -t 1 ]]; } && USE_COLOR=0
    fi
    migrate_legacy_config
    load_settings
    (( SETTINGS_MIGRATED )) && save_settings || true
    # Legacy slugs are migrated by load_settings. Environment and CLI overrides
    # follow the blueprint precedence without overwriting the saved preference.
    if [[ -n ${NETSCOPE_THEME:-} ]]; then
        env_theme=$NETSCOPE_THEME
        case $env_theme in
            sakura) env_theme=hanakage ;;
            aero-water) env_theme=aqualume ;;
            red-white) env_theme=kohaku ;;
            darkly-rose) env_theme=crystal-rose; [[ -z ${NETSCOPE_APPEARANCE:-} ]] && APPEARANCE=dark ;;
            lightly-rose) env_theme=crystal-rose; [[ -z ${NETSCOPE_APPEARANCE:-} ]] && APPEARANCE=light ;;
        esac
        theme_index "$env_theme" >/dev/null && THEME=$env_theme
    fi
    env_appearance=${NETSCOPE_APPEARANCE:-}
    [[ $env_appearance == dark || $env_appearance == light ]] && APPEARANCE=$env_appearance
    [[ -n $requested_theme ]] && THEME=$requested_theme
    [[ -n $requested_appearance ]] && APPEARANCE=$requested_appearance
    load_install_mode
    if [[ -n $requested_mode ]]; then INSTALL_MODE=$requested_mode; set_install_paths; save_install_mode "$INSTALL_MODE" || { echo "Could not save installation mode" >&2; exit 1; }
    else set_install_paths; fi
    init_colors
    init_glyphs
    detect_tools
    resolve_proxy

    case $mode in
        writeconf) write_config_template; exit $? ;;
        uninstall)
            do_uninstall
            if [[ -t 0 && -t 1 ]]; then printf '\n%sPress Enter to close...%s' "$GRAY" "$RESET"; read -r _ || true; printf '\n'; fi
            exit 0 ;;
        diag)
            get_size; load_providers; build_diag
            local l; for l in "${SCREEN[@]}"; do printf '%s%s%s\n' "$RESET" "$l" "$RESET"; done
            (( USE_COLOR )) && printf '\e[0m'
            exit 0 ;;
    esac

    if [[ $mode == interactive ]] && { [[ ! -t 0 ]] || [[ ! -t 1 ]]; }; then
        printf 'Sakura NetScope needs an interactive terminal. Use --once for a single report.\n' >&2
        exit 1
    fi
    if [[ $mode == interactive && -t 0 && -t 1 ]]; then
        # Ctrl+C in the first-run chooser restores the terminal before exiting.
        trap 'tty_leave; exit 130' INT
        trap tty_leave EXIT
        # Install the resize handler BEFORE the first-run/--install-mode chooser.
        # Previously it was installed only after the installer had returned, so
        # SIGWINCH during Requirements/installation selection was silently lost.
        trap 'RESIZED=1' WINCH
    fi
    if [[ $mode == interactive && -t 0 && -t 1 ]]; then
        if (( force_mode_screen )) || [[ -z $INSTALL_MODE ]]; then
            tty_enter
            choose_install_mode
            choice_rc=$?
            if (( choice_rc == 2 )); then tty_leave; exit 0
            elif (( choice_rc != 0 )); then tty_leave; exit 1
            fi
            init_colors
        else
            set_install_paths
        fi
        if [[ $INSTALL_MODE == demo ]]; then do_install=0; INSTALL_STATE=demo; else do_install=1; fi
    fi
    if ! requirements_probe_ok; then
        printf 'Required dependency missing: install at least one usable probe backend (working ping, curl, wget, dig, host or nslookup).\n' >&2
        printf 'Sakura NetScope was not installed or updated. See --diag for detected tools.\n' >&2
        exit 1
    fi

    load_providers
    TMPD="$(mktemp -d "${TMPDIR:-/tmp}/$APP.XXXXXX")" || { echo "cannot create a temp directory" >&2; exit 1; }
    CDIR="$TMPD/cycle"
    SYS_PROXY_FILE="$TMPD/system-proxy"
    IP_INFO_FILE="$TMPD/ip-info"
    trap - EXIT
    trap cleanup EXIT
    trap 'exit 130' INT
    trap 'exit 143' TERM
    trap 'exit 129' HUP

    if [[ $mode == interactive ]]; then
        start_system_proxy_detection || true
    else
        detect_system_proxy
        SYS_PROXY_READY=1
    fi

    if (( do_install )); then
        ensure_installed || true
        case $INSTALL_STATE in
            new)     STATUS_MSG="${GREEN}${G_OK}${RESET} installed to ${INSTALL_PATH}"; MSG_UNTIL=$((SECONDS + 8)) ;;
            updated) STATUS_MSG="${GREEN}${G_OK}${RESET} installed copy updated to v${VERSION}"; MSG_UNTIL=$((SECONDS + 6)) ;;
            demo)    STATUS_MSG="${CYAN}Demo mode: nothing installed${RESET}"; MSG_UNTIL=$((SECONDS + 8)) ;;
            older)   STATUS_MSG="${YELLOW}${INSTALL_NOTE}${RESET}"; MSG_UNTIL=$((SECONDS + 8)) ;;
            failed)  STATUS_MSG="${YELLOW}self-install failed: ${INSTALL_NOTE}${RESET}"; MSG_UNTIL=$((SECONDS + 10)) ;;
        esac
    fi

    if [[ $mode == speedtest ]]; then
        run_speedtest_cli; exit $?
    fi

    if [[ $mode == once ]]; then
        run_once "${cycles:-$MIN_SAMPLES}"
    else
        interactive
        :
    fi
}

main "$@"
