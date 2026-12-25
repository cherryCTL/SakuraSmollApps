// Sakura NetScope LOCAL PATCH (v0.9.108) — upstream webview2-com-sys
// 0.38.2 links `WebView2Loader.dll` dynamically on every non-MSVC target,
// which forces a WebView2Loader.dll sidecar next to the Windows exe. The
// one-file Windows artifact (a field report: «سعی کن خروجی ویندوز یدونه
// .exe ساده و خالی باشه بدون هیچ پوشه ای دقیقا مثل فایلی که برای لینوکس
// .appimage عه») links the crate's own WebView2LoaderStatic.lib on EVERY
// target, so the loader rides INSIDE the exe. Everything else is the
// published 0.38.2 crate.
#[allow(
    non_snake_case,
    non_upper_case_globals,
    non_camel_case_types,
    dead_code,
    clippy::all
)]
pub mod Microsoft {
    pub mod Web {
        pub mod WebView2 {
            pub mod Win32 {
                mod windows_link {
                    macro_rules! link_webview2 {
                        ($library:literal $abi:literal fn $($function:tt)*) => (
                            // Sakura NetScope LOCAL PATCH (v0.9.108): static
                            // on the gnu target too — no WebView2Loader.dll
                            // sidecar next to the Windows exe.
                            #[link(name = "WebView2LoaderStatic", kind = "static")]
                            extern $abi {
                                pub fn $($function)*;
                            }
                        )
                    }

                    pub(crate) use link_webview2 as link;
                }

                include!("bindings.rs");
            }
        }
    }
}

pub mod declared_interfaces;

#[cfg(test)]
mod test {
    use windows_core::w;

    use crate::Microsoft::Web::WebView2::Win32::*;

    #[test]
    fn compare_eq() {
        let mut result = 1;
        unsafe { CompareBrowserVersions(w!("1.0.0"), w!("1.0.0"), &mut result) }.unwrap();
        assert_eq!(0, result);
    }

    #[test]
    fn compare_lt() {
        let mut result = 0;
        unsafe { CompareBrowserVersions(w!("1.0.0"), w!("1.0.1"), &mut result) }.unwrap();
        assert_eq!(-1, result);
    }

    #[test]
    fn compare_gt() {
        let mut result = 0;
        unsafe { CompareBrowserVersions(w!("2.0.0"), w!("1.0.1"), &mut result) }.unwrap();
        assert_eq!(1, result);
    }
}
