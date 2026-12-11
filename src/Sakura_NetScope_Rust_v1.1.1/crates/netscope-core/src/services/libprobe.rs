//! v0.9.68: the GUI shared-library PROBE — the runtime half of the
//! library fallback chain (a field report: "برنامه هم فال‌بک میکنه به جفت
//! لایبری های خودش و سیستم میبینه اگه خودش لایبری نداشت از سیستم لایبری
//! میگیره اگه سیستم هم نداشت سویچ میکنه مستقیم روی tui و یدونه صفحه ی
//! جدید باز میکنه به اسم library errors بعد اونجا میگه چه لایبری هایی
//! نداره سیستم" — the program falls back across BOTH its own bundled
//! libraries and the system's: whatever it cannot resolve anywhere names
//! the libraries the system lacks, and the launcher hands that list to
//! the TUI's Library errors screen).
//!
//! The chain, in order:
//!
//! 1. **bundled first** — under the AppImage's bundled runtime loader the
//!    payload resolves `usr/lib/rtld` (glibc) then `usr/lib` (xdo /
//!    ssl / crypto / z) BEFORE any system path, exactly as AppRun starts
//!    it (see `platform::rtld`);
//! 2. **the system second** — everything else resolves through the host's
//!    own library set (webkit2gtk, gtk, pango, X/Wayland …) by design;
//! 3. **missing everywhere** — this probe's output: the NEEDED entries no
//!    resolver on this machine can satisfy.
//!
//! The probe never GUESSES: it asks the very loader that would start the
//! binary, through the loader's own `--list` mode — the same resolution
//! the payload really runs under (`loader --library-path <bundled+usr>
//! --list <binary>` under the AppImage, the binary's own PT_INTERP
//! otherwise), so a miss here IS a miss at launch, and the glibc symbol
//! walls (`version 'GLIBC_x' not found`) surface exactly like the
//! build.sh self-check reads them. Nothing here installs anything,
//! writes anything or spawns the GUI itself: `--list` resolves the
//! dependency graph without running the program's main.

use crate::platform::rtld;
use std::path::{Path, PathBuf};
use std::process::Command;

/// One unresolved dependency, as the loader itself reported it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingLibrary {
    /// The soname the binary (or one of its dependencies) needs.
    pub soname: String,
    /// True when the miss is a symbol-VERSION wall rather than an absent
    /// file (`version 'GLIBC_2.43' not found`) — the library exists but
    /// is older than the binary requires.
    pub symbol_version: Option<String>,
}

impl MissingLibrary {
    /// The one-line label the Library errors screen prints.
    pub fn label(&self) -> String {
        match &self.symbol_version {
            Some(version) => format!("{} (needs {})", self.soname, version),
            None => self.soname.clone(),
        }
    }
}

/// Probe `binary`'s whole shared-library graph through the loader that
/// would really start it. Returns every NEEDED entry that resolves
/// nowhere on this machine (bundled or system). A probe that cannot run
/// at all (no readable ELF, no loader found) returns `None` — the caller
/// treats "cannot probe" as "cannot decide" and keeps the classic launch
/// path, never a false library-error screen.
pub fn missing_libraries(binary: &Path) -> Option<Vec<MissingLibrary>> {
    if !binary.is_file() {
        return None;
    }
    // The loader: the bundled one when the product runs under the
    // AppImage's own rtld (the probe then sees EXACTLY what the payload
    // sees, bundled glibc and leaf libraries first), otherwise the
    // binary's own PT_INTERP — the host loader that a plain launch
    // (a dev tree, a native build) would use.
    let bundled = rtld::bundled_loader()
        .filter(|_context| rtld::is_product_binary(binary));
    let (loader, library_path) = match &bundled {
        Some(context) => (context.loader.clone(), Some(context.library_path.clone())),
        None => (elf_interpreter(binary)?, None),
    };
    if !loader.is_file() {
        return None;
    }

    let mut command = Command::new(&loader);
    if let Some(path) = &library_path {
        command.arg("--library-path").arg(path);
    }
    command.arg("--list").arg(binary);
    let output = command.output().ok()?;
    let text = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let mut missing = Vec::new();
    for line in text.lines().chain(stderr.lines()) {
        // The loader speaks TWO miss dialects: the `--list` table's
        // "=> not found" / "version 'X' not found", and the HARD ERROR it
        // prints when resolution dies outright (exit 127):
        // "<binary>: error while loading shared libraries: <name>:
        //  cannot open shared object file: No such file or directory".
        // The hard error carries no "not found" — but it is exactly what
        // the real launch would die on, so it must name a miss here.
        if !(line.contains("not found") || line.contains("cannot open shared object file")) {
            continue;
        }
        // `--list` prints misses two ways:
        //   libfoo.so.1 => not found
        //   /lib/.../libm.so.6: version `GLIBC_2.43' not found (required by ...)
        if let Some(entry) = parse_version_wall(line) {
            if is_meaningful_soname(&entry.soname) && !missing.contains(&entry) {
                missing.push(entry);
            }
            continue;
        }
        if let Some(soname) = parse_plain_miss(line) {
            if is_meaningful_soname(&soname)
                && !missing.iter().any(|entry| entry.soname == soname)
            {
                missing.push(MissingLibrary {
                    soname,
                    symbol_version: None,
                });
            }
        }
    }
    missing.sort_by(|a, b| a.soname.cmp(&b.soname));
    Some(missing)
}

/// `libfoo.so.1 => not found` — the plain absent-file miss, in all three
/// shapes the loader prints it:
///   libfoo.so.1 => not found
///   libfoo.so.1: cannot open shared object file: No such file or directory
///   <binary>: error while loading shared libraries: libfoo.so.1: cannot
///    open shared object file: No such file or directory
fn parse_plain_miss(line: &str) -> Option<String> {
    if line.contains("cannot open shared object file") {
        // The hard-error shape names the soname BETWEEN the two markers;
        // the bare colon shape names it before the first colon.
        let after_marker = line
            .split("error while loading shared libraries:")
            .nth(1)
            .map(|rest| rest.to_string())
            .unwrap_or_else(|| line.to_string());
        let head = after_marker.split(':').next()?.trim();
        if !head.is_empty() {
            return Some(head.to_string());
        }
    }
    let arrow = line.find("=>")?;
    let head = line[..arrow].trim();
    let tail = line[arrow + 2..].trim();
    if tail.starts_with("not found") && !head.is_empty() {
        return Some(head.to_string());
    }
    None
}

/// `/lib/.../libm.so.6: version 'GLIBC_2.43' not found` — the library
/// exists but is older than the binary's recorded symbol versions.
fn parse_version_wall(line: &str) -> Option<MissingLibrary> {
    let marker = "version `";
    let start = line.find(marker)? + marker.len();
    let end = line[start..].find('\'')? + start;
    let version = line[start..end].to_string();
    // The library named before the colon.
    let head = line.split(':').next()?.trim();
    let soname = Path::new(head)
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| head.to_string());
    if soname.is_empty() || !version.starts_with("GLIBC") {
        return None;
    }
    Some(MissingLibrary {
        soname,
        symbol_version: Some(version),
    })
}

/// The dynamic loader the ELF itself requests (PT_INTERP) — the host's
/// `ld-linux-*.so`. A non-ELF or unreadable file returns `None` (the
/// caller keeps the classic launch path).
fn elf_interpreter(binary: &Path) -> Option<PathBuf> {
    use std::io::Read;
    let mut file = std::fs::File::open(binary).ok()?;
    let mut header = [0u8; 64];
    file.read_exact(&mut header).ok()?;
    // ELF64 magic + class.
    if &header[0..4] != b"\x7fELF" || header[4] != 2 {
        return None;
    }
    let read_u64 = |offset: usize| -> u64 {
        let mut buffer = [0u8; 8];
        buffer.copy_from_slice(&header[offset..offset + 8]);
        u64::from_le_bytes(buffer)
    };
    let read_u16 = |offset: usize| -> u16 {
        u16::from_le_bytes([header[offset], header[offset + 1]])
    };
    let phoff = read_u64(0x20) as usize;
    let phentsize = read_u16(0x36) as usize;
    let phnum = read_u16(0x38) as usize;
    if phentsize == 0 || phnum == 0 || phoff < 64 {
        return None;
    }
    let mut phdrs = vec![0u8; phentsize * phnum];
    use std::io::Seek;
    file.seek(std::io::SeekFrom::Start(phoff as u64)).ok()?;
    file.read_exact(&mut phdrs).ok()?;
    for index in 0..phnum {
        let entry = &phdrs[index * phentsize..(index + 1) * phentsize];
        let kind = u32::from_le_bytes([entry[0], entry[1], entry[2], entry[3]]);
        const PT_INTERP: u32 = 3;
        if kind != PT_INTERP {
            continue;
        }
        let offset = u64::from_le_bytes(
            entry[8..16].try_into().expect("the offset slice is 8 bytes"),
        );
        let size = u64::from_le_bytes(
            entry[32..40].try_into().expect("the size slice is 8 bytes"),
        );
        file.seek(std::io::SeekFrom::Start(offset)).ok()?;
        let mut raw = vec![0u8; size as usize];
        file.read_exact(&mut raw).ok()?;
        let end = raw.iter().position(|byte| *byte == 0).unwrap_or(raw.len());
        let path = String::from_utf8_lossy(&raw[..end]).to_string();
        if path.starts_with('/') {
            return Some(PathBuf::from(path));
        }
    }
    None
}

/// Filter the noise: the loader prints `linux-vdso.so.1` style kernel
/// interface lines as `not found` on some hosts — they are not files and
/// never block a launch.
fn is_meaningful_soname(soname: &str) -> bool {
    !soname.starts_with("linux-vdso")
        && !soname.is_empty()
        && soname.contains(".so")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_miss_parsers_read_both_loader_dialects() {
        // The plain miss.
        assert_eq!(
            parse_plain_miss("libxdo.so.4 => not found"),
            Some("libxdo.so.4".to_string())
        );
        // The resolved line is not a miss.
        assert_eq!(parse_plain_miss("libm.so.6 => /lib/x86_64-linux-gnu/libm.so.6 (0x7f...)"), None);
        // The colon dialect.
        assert_eq!(
            parse_plain_miss(
                "libwebkit2gtk-4.1.so.0: cannot open shared object file: No such file or directory"
            ),
            Some("libwebkit2gtk-4.1.so.0".to_string())
        );
        // The HARD-ERROR dialect — what the loader prints (exit 127) when
        // resolution dies outright; the soname sits between the markers.
        assert_eq!(
            parse_plain_miss(
                "/tmp/app/usr/bin/sakura-netscope-gui: error while loading shared libraries: libxdo.so.3: cannot open shared object file: No such file or directory"
            ),
            Some("libxdo.so.3".to_string())
        );
        // The version-wall line is not a plain miss (its own parser owns it).
        assert_eq!(
            parse_plain_miss(
                "/lib/x86_64-linux-gnu/libm.so.6: version `GLIBC_2.43' not found (required by ./gui)"
            ),
            None
        );
        // The version wall.
        let wall = parse_version_wall(
            "/lib/x86_64-linux-gnu/libm.so.6: version `GLIBC_2.43' not found (required by ./sakura-netscope-gui)"
        )
        .expect("the wall parses");
        assert_eq!(wall.soname, "libm.so.6");
        assert_eq!(wall.symbol_version.as_deref(), Some("GLIBC_2.43"));
        assert_eq!(wall.label(), "libm.so.6 (needs GLIBC_2.43)");
        // A non-glibc "version" line is not a wall we report.
        assert!(parse_version_wall("version `FOO' not found").is_none());
    }

    #[test]
    fn the_vdso_noise_never_names_a_missing_library() {
        assert!(!is_meaningful_soname("linux-vdso.so.1"));
        assert!(!is_meaningful_soname(""));
        assert!(is_meaningful_soname("libxdo.so.4"));
        assert!(is_meaningful_soname("libwebkit2gtk-4.1.so.0"));
    }

    /// The ELF interpreter reader against a REAL ELF on this machine:
    /// every dynamic host binary names an absolute loader path, and a
    /// non-ELF file (or a static ELF without PT_INTERP) declines.
    #[test]
    fn the_elf_interpreter_reader_names_the_host_loader() {
        let candidates = ["/bin/true", "/bin/cat", "/usr/bin/env", "/bin/ls"];
        let mut found = 0;
        for candidate in candidates {
            let path: &Path = Path::new(candidate);
            if !path.is_file() {
                continue;
            }
            match elf_interpreter(path) {
                Some(loader) => {
                    found += 1;
                    assert!(loader.is_absolute(), "the PT_INTERP is absolute");
                    assert!(
                        loader.file_name().is_some_and(|name| name
                            .to_string_lossy()
                            .starts_with("ld-linux")),
                        "unexpected interpreter {}",
                        loader.display()
                    );
                }
                None => {
                    // A static binary legitimately has no PT_INTERP — but
                    // then it also has no dynamic misses to report, which
                    // the Option propagates as "cannot probe".
                }
            }
        }
        // This test runs on a dynamic Linux host: at least one candidate
        // is a dynamically linked ELF with an interpreter.
        assert!(found >= 1, "no candidate carried a PT_INTERP");
    }
}
