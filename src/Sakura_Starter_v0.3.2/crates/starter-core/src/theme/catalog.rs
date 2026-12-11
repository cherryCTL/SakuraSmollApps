#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ColorValue {
    Xterm(u8),
    Hex(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeRoles {
    pub primary: ColorValue,
    pub secondary: ColorValue,
    pub label: ColorValue,
    pub ok: ColorValue,
    pub warn: ColorValue,
    pub error: ColorValue,
    pub muted: ColorValue,
    pub trunk: ColorValue,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub slug: &'static str,
    pub name: &'static str,
    pub roles: ThemeRoles,
}

const fn x8(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) -> ThemeRoles {
    ThemeRoles {
        primary: ColorValue::Xterm(a),
        secondary: ColorValue::Xterm(b),
        label: ColorValue::Xterm(c),
        ok: ColorValue::Xterm(d),
        warn: ColorValue::Xterm(e),
        error: ColorValue::Xterm(f),
        muted: ColorValue::Xterm(g),
        trunk: ColorValue::Xterm(h),
    }
}
const fn h8(
    a: &'static str,
    b: &'static str,
    c: &'static str,
    d: &'static str,
    e: &'static str,
    f: &'static str,
    g: &'static str,
    h: &'static str,
) -> ThemeRoles {
    ThemeRoles {
        primary: ColorValue::Hex(a),
        secondary: ColorValue::Hex(b),
        label: ColorValue::Hex(c),
        ok: ColorValue::Hex(d),
        warn: ColorValue::Hex(e),
        error: ColorValue::Hex(f),
        muted: ColorValue::Hex(g),
        trunk: ColorValue::Hex(h),
    }
}

// Canonical Sakura family palette retained by GUI blueprint 2.0.0. Keep this table as the only source.
pub static THEMES: [Theme; 24] = [
    Theme {
        slug: "hanakage",
        name: "Hanakage",
        roles: x8(218, 211, 117, 114, 222, 203, 245, 137),
    },
    Theme {
        slug: "joyful-sea",
        name: "Joyful Sea",
        roles: x8(45, 39, 159, 121, 221, 203, 245, 94),
    },
    Theme {
        slug: "emerald-green",
        name: "Emerald Green",
        roles: x8(78, 36, 152, 156, 222, 203, 245, 94),
    },
    Theme {
        slug: "sunset-yellow",
        name: "Sunset Yellow",
        roles: x8(221, 208, 223, 114, 209, 203, 245, 130),
    },
    Theme {
        slug: "clean-white",
        name: "Clean White",
        roles: x8(255, 250, 153, 114, 222, 203, 244, 245),
    },
    Theme {
        slug: "aqualume",
        name: "Aqualume",
        roles: x8(123, 75, 195, 121, 229, 210, 109, 67),
    },
    Theme {
        slug: "violet-purple",
        name: "Violet Purple",
        roles: x8(141, 135, 183, 114, 222, 203, 245, 96),
    },
    Theme {
        slug: "coffee-brown",
        name: "Coffee Brown",
        roles: x8(130, 137, 223, 114, 222, 203, 245, 94),
    },
    Theme {
        slug: "kohaku",
        name: "Kōhaku",
        roles: x8(160, 203, 231, 114, 222, 124, 245, 240),
    },
    Theme {
        slug: "matcha-garden",
        name: "Matcha Garden",
        roles: x8(107, 149, 230, 151, 222, 203, 245, 94),
    },
    Theme {
        slug: "midnight-tide",
        name: "Midnight Tide",
        roles: x8(25, 39, 153, 121, 221, 203, 245, 60),
    },
    Theme {
        slug: "momiji-ember",
        name: "Momiji Ember",
        roles: x8(160, 166, 222, 114, 220, 124, 245, 130),
    },
    Theme {
        slug: "neon-shibuya",
        name: "Neon Shibuya",
        roles: x8(45, 201, 117, 121, 220, 203, 245, 99),
    },
    Theme {
        slug: "wisteria-dream",
        name: "Wisteria Dream",
        roles: x8(183, 141, 189, 151, 222, 203, 245, 97),
    },
    Theme {
        slug: "indigo-washi",
        name: "Indigo Washi",
        roles: x8(25, 61, 189, 114, 222, 203, 245, 137),
    },
    Theme {
        slug: "jade-dynasty",
        name: "Jade Dynasty",
        roles: x8(36, 78, 152, 156, 220, 203, 245, 130),
    },
    Theme {
        slug: "frostbite",
        name: "Frostbite",
        roles: x8(117, 153, 195, 159, 229, 203, 245, 109),
    },
    Theme {
        slug: "cyberneon",
        name: "Cyberneon",
        roles: x8(46, 118, 190, 154, 226, 203, 245, 94),
    },
    Theme {
        // v0.9.44: renamed from "Anta Baka"/"anta-baka" to "Solar Fury"/
        // "solar-fury" (a field report: "rename the anta baka theme to Solar
        // Fury — it's prettier") — the NAME only: every colour role is the
        // exact same palette, byte for byte. Stored "anta-baka" selections
        // migrate onto the new slug (settings schema 7), so nobody's chosen
        // palette changes underneath them.
        slug: "solar-fury",
        name: "Solar Fury",
        roles: h8(
            "#D52B35", "#F07832", "#FFD166", "#87D787", "#FFD166", "#D52B35", "#A69AA1", "#2D2029",
        ),
    },
    Theme {
        slug: "soulless-moon",
        name: "Soulless Moon",
        roles: h8(
            "#607FC4", "#A7C7ED", "#A7C7ED", "#87D787", "#FFD787", "#C74954", "#6D7890", "#242B3B",
        ),
    },
    Theme {
        slug: "calm-whisper",
        name: "Calm Whisper",
        roles: h8(
            "#45BFC1", "#3B78B5", "#D8C66D", "#87D787", "#D8C66D", "#FF5F5F", "#7C8796", "#273A55",
        ),
    },
    Theme {
        slug: "retro-bit",
        name: "Retro Bit",
        roles: h8(
            "#F34AA6", "#27D9E8", "#8C5BFA", "#87D787", "#FFD166", "#FF5F5F", "#8175B8", "#252047",
        ),
    },
    Theme {
        slug: "crystal-rose",
        name: "Wedding Rose",
        roles: h8(
            "#7548A8", "#558FBC", "#43469A", "#2F7D57", "#9A7925", "#B13B50", "#777A86", "#43469A",
        ),
    },
    Theme {
        slug: "galactic-silence",
        name: "Galactic Silence",
        roles: h8(
            "#5999F4", "#984B61", "#9DBAFF", "#87D787", "#FFD787", "#FF5F5F", "#6554B5", "#151A43",
        ),
    },
];

pub fn themes() -> &'static [Theme] {
    &THEMES
}
pub fn by_slug(slug: &str) -> Option<&'static Theme> {
    THEMES.iter().find(|theme| theme.slug == slug)
}
