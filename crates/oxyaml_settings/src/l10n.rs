//! Client-selected language for the texts the server writes itself (docs/DIFFERENCES.md entry 30).
//!
//! A template is its English text with `{0}`, `{1}` placeholders; `l10n/zh-cn.json` maps it to the translation.
//! English is the default and the parity text: nothing changes unless the client sends a Chinese
//! `initialize.params.locale`. One server process serves one session, so the choice is process-wide.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

static CHINESE: AtomicBool = AtomicBool::new(false);
static FORCED: AtomicBool = AtomicBool::new(false);
static ZH_CN: OnceLock<serde_json::Map<String, serde_json::Value>> = OnceLock::new();

const ZH_CN_JSON: &str = include_str!("l10n/zh-cn.json");

fn apply(tag: &str) {
    let language = tag.split(['-', '_']).next().unwrap_or("");
    CHINESE.store(language.eq_ignore_ascii_case("zh"), Ordering::Relaxed);
}

/// Selects the language from a BCP 47 tag: `zh`, `zh-CN`, `zh-Hans` and `zh_TW` use the Simplified Chinese
/// translations; anything else selects English. Ignored once [`force_locale`] has fixed the language.
pub fn set_locale(tag: &str) {
    if !FORCED.load(Ordering::Relaxed) {
        apply(tag);
    }
}

/// Fixes the language before the client's `initialize.params.locale` arrives (`OXYAML_LOCALE`); later
/// [`set_locale`] calls are ignored.
pub fn force_locale(tag: &str) {
    apply(tag);
    FORCED.store(true, Ordering::Relaxed);
}

/// Whether the selected language is Chinese.
#[must_use]
pub fn is_chinese() -> bool {
    CHINESE.load(Ordering::Relaxed)
}

fn translations() -> &'static serde_json::Map<String, serde_json::Value> {
    ZH_CN.get_or_init(|| {
        serde_json::from_str(ZH_CN_JSON).expect("the embedded zh-cn translations are a JSON object")
    })
}

/// The translation of an English `template` for the selected language, or `template` itself when there is none.
#[must_use]
pub fn t(template: &str) -> &str {
    if is_chinese()
        && let Some(text) = translations()
            .get(template)
            .and_then(serde_json::Value::as_str)
    {
        return text;
    }
    template
}

/// Translates an already-built message: when the whole text is a template (a constant message) it is replaced,
/// otherwise it is returned unchanged.
#[must_use]
pub fn translate_owned(message: String) -> String {
    if is_chinese()
        && let Some(text) = translations()
            .get(&message)
            .and_then(serde_json::Value::as_str)
    {
        return text.to_owned();
    }
    message
}

/// `l10n.t(template, ...args)`: translates `template`, then `{N}` becomes argument N, in one pass.
#[must_use]
pub fn l10n(template: &str, args: &[&str]) -> String {
    let template = t(template);
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let tail = &rest[open + 1..];
        let digits = tail.bytes().take_while(u8::is_ascii_digit).count();
        let index = tail[..digits].parse::<usize>().ok();
        match (index, tail[digits..].starts_with('}')) {
            (Some(i), true) if i < args.len() => {
                out.push_str(args[i]);
                rest = &tail[digits + 1..];
            }
            _ => {
                out.push('{');
                rest = tail;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Joins translated names with the language's "and" (`a and b`, `a和b`).
#[must_use]
pub fn join_and(items: &[&str]) -> String {
    let separator = if is_chinese() { "和" } else { " and " };
    items
        .iter()
        .map(|item| t(item))
        .collect::<Vec<_>>()
        .join(separator)
}
