use std::env;

pub fn is_vi() -> bool {
    env::var("AURA_LANG")
        .map(|v| v.trim().eq_ignore_ascii_case("vi"))
        .unwrap_or(false)
}

pub fn pick<'a>(en: &'a str, vi: &'a str) -> &'a str {
    if is_vi() { vi } else { en }
}
