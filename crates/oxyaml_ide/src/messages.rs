//! The texts yls itself adds (the composer's come from `oxyaml_syntax`), the one table of them. English strings of its
//! l10n bundle (`l10n/bundle.l10n.json`) and of its handlers; a client locale does not change them in yls (it loads a
//! bundle only for a `l10nPath` it is given). oxyaml translates them when the client sends a Chinese
//! `initialize.params.locale` (docs/DIFFERENCES.md entry 30).

use oxyaml_schema::l10n::{join_and, l10n, t};

/// Prefix used by yls `services/validation/unused-anchors.ts` and `services/yamlCodeActions.ts`.
pub(crate) const UNUSED_ANCHOR: &str = "Unused anchor";

/// The prefix of an unused-anchor diagnostic in the selected language; code actions match it.
#[must_use]
pub fn unused_anchor_prefix() -> &'static str {
    t(UNUSED_ANCHOR)
}

/// `l10n.t('Unused anchor "{0}"', source)`
#[must_use]
pub fn unused_anchor(source: &str) -> String {
    l10n("Unused anchor \"{0}\"", &[source])
}

/// `l10n.t('Unresolved alias "{0}"', node.toString())`: `alias` is the alias name without its `*`.
#[must_use]
pub fn unresolved_alias(alias: &str) -> String {
    l10n("Unresolved alias \"{0}\"", &[&format!("*{alias}")])
}

/// `l10n.t('Flow style mapping is forbidden')` (`services/validation/yaml-style.js`).
pub const FLOW_MAPPING_FORBIDDEN: &str = "Flow style mapping is forbidden";

/// `l10n.t('Flow style sequence is forbidden')` (`services/validation/yaml-style.js`).
pub const FLOW_SEQUENCE_FORBIDDEN: &str = "Flow style sequence is forbidden";

/// `` `Wrong ordering of key "${node.items[i - 1].key}" in mapping` `` (`services/validation/map-key-order.js`).
#[must_use]
pub fn wrong_key_order(key: &str) -> String {
    l10n("Wrong ordering of key \"{0}\" in mapping", &[key])
}

/// The JS `TypeError` of `createNormalizedFolding(document, undefined)`.
pub const FOLDING_EMPTY_DOCUMENT: &str = "Cannot read properties of undefined (reading 'offset')";

/// vscode-languageserver's answer to a handler that threw.
#[must_use]
pub fn request_failed(method: &str, message: &str) -> String {
    format!("Request {method} failed with message: {message}")
}

/// vscode-jsonrpc's answer to a request without a handler.
#[must_use]
pub fn unhandled_method(method: &str) -> String {
    format!("Unhandled method {method}")
}

/// Feature names of the `yaml/resultLimitReached` text.
pub const DOCUMENT_SYMBOLS: &str = "document symbols";
pub const FOLDING_RANGES: &str = "folding ranges";

/// `yamlRename.js`: ``new ResponseError(ErrorCodes.InvalidParams, `Anchor name cannot contain '${invalidChar}'`)``.
#[must_use]
pub fn invalid_anchor_char(ch: &str) -> String {
    l10n("Anchor name cannot contain '{0}'", &[ch])
}

/// `yaml/resultLimitReached`: `file` is the document's basename, `features` the names that hit `limit`.
#[must_use]
pub fn result_limit_reached(file: &str, features: &[&str], limit: u32) -> String {
    l10n(
        "{0}: For performance reasons, {1} have been limited to {2} items.",
        &[file, &join_and(features), &limit.to_string()],
    )
}
