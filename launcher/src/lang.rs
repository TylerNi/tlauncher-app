use std::sync::atomic::{AtomicBool, Ordering};

static FRENCH: AtomicBool = AtomicBool::new(true);

pub fn set(french: bool) {
    FRENCH.store(french, Ordering::Relaxed);
}

pub fn french() -> bool {
    FRENCH.load(Ordering::Relaxed)
}

pub fn t(fr: &'static str, en: &'static str) -> &'static str {
    if french() { fr } else { en }
}

pub fn size(bytes: u64) -> String {
    if bytes >= 1_000_000_000 {
        format!("{:.1} {}", bytes as f64 / 1e9, t("Go", "GB"))
    } else {
        format!("{:.0} {}", bytes as f64 / 1e6, t("Mo", "MB"))
    }
}

#[cfg(windows)]
pub fn system_french() -> bool {
    use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
    let id = unsafe { GetUserDefaultUILanguage() };
    id & 0x3ff == 0x0c
}

#[cfg(not(windows))]
pub fn system_french() -> bool {
    ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))
        .is_some_and(|v| v.starts_with("fr"))
}
