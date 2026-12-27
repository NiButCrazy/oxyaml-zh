//! Localization (docs/DIFFERENCES.md entry 30): Chinese when the client sends a Chinese `initialize.params.locale`,
//! English otherwise. The locale is process-wide, so only one test in this file changes it.

use oxyaml_ide::code_actions::{CodeActionOptions, CodeActionState, get_code_action};
use oxyaml_ide::diagnostics::{Document, FileSchemas, StyleOptions, diagnostics};
use oxyaml_ide::messages;
use oxyaml_schema::l10n::{force_locale, l10n, set_locale, t};
use oxyaml_settings::FlowStyle;
use oxyaml_syntax::{ColumnUnit, LineIndex, ParseOptions, parse_with};
use serde_json::{Value, json};

fn messages_of(text: &str, style: StyleOptions) -> Vec<String> {
    let index = LineIndex::new(text);
    let file = parse_with(text, &ParseOptions::default(), Some(text));
    diagnostics(
        Document {
            text,
            line_index: &index,
            unit: ColumnUnit::Utf16,
        },
        &ParseOptions::default(),
        &file,
        &FileSchemas::default(),
        style,
    )
    .iter()
    .map(|d| d.message.clone())
    .collect()
}

fn action_titles(text: &str, diagnostics: Value) -> Vec<String> {
    let index = LineIndex::new(text);
    let file = parse_with(text, &ParseOptions::default(), Some(text));
    let empty_range =
        json!({"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 0}});
    let actions = get_code_action(
        Document {
            text,
            line_index: &index,
            unit: ColumnUnit::Utf16,
        },
        &file,
        "file:///t.yaml",
        &empty_range,
        diagnostics,
        CodeActionOptions {
            indentation: Some("  "),
            line_width: 80,
            show_document: true,
        },
        &CodeActionState::default(),
    )
    .expect("actions");
    actions
        .as_array()
        .expect("an array")
        .iter()
        .filter_map(|action| action["title"].as_str().map(str::to_owned))
        .collect()
}

fn placeholders(template: &str) -> Vec<usize> {
    let mut found = Vec::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let tail = &rest[open + 1..];
        let digits = tail.bytes().take_while(u8::is_ascii_digit).count();
        if digits > 0 && tail[digits..].starts_with('}') {
            found.push(tail[..digits].parse().expect("placeholder index"));
        }
        rest = tail;
    }
    found.sort_unstable();
    found
}

#[test]
fn every_translation_keeps_the_placeholders_of_its_template() {
    let table: serde_json::Map<String, Value> =
        serde_json::from_str(include_str!("../../oxyaml_settings/src/l10n/zh-cn.json"))
            .expect("the zh-cn translations are a JSON object");
    assert!(!table.is_empty());
    for (template, translated) in &table {
        let translated = translated.as_str().expect("a translation is a string");
        assert!(!translated.is_empty(), "{template}");
        assert_eq!(
            placeholders(template),
            placeholders(translated),
            "{template}"
        );
    }
}

fn assert_chinese_messages() {
    // Schema keyword messages, through the one l10n() the validator renders with.
    assert_eq!(
        l10n("Property {0} is not allowed.", &["foo"]),
        "不允许使用属性 foo。"
    );
    assert_eq!(
        l10n("Incorrect type. Expected \"{0}\".", &["boolean"]),
        "类型不正确。应为 \"boolean\"。"
    );
    assert_eq!(
        l10n(
            "filePatternAssociation '{0}' does not match with doc uri '{1}'",
            &["*.yaml", "file:///a"]
        ),
        "filePatternAssociation '*.yaml' 与文档 URI 'file:///a' 不匹配"
    );
    assert_eq!(
        l10n(
            "Value is not accepted. Valid values: {0}.",
            &["\"a\" | \"b\""]
        ),
        "值无效。允许的值：\"a\" | \"b\"。"
    );

    // The texts yls adds.
    assert_eq!(messages::unused_anchor("&x"), "未使用的锚点 \"&x\"");
    assert_eq!(messages::unresolved_alias("x"), "未解析的别名 \"*x\"");
    assert_eq!(messages::wrong_key_order("b"), "映射中键 \"b\" 的顺序错误");
    assert_eq!(messages::invalid_anchor_char("["), "锚点名称不能包含 '['");
    assert_eq!(
        messages::result_limit_reached(
            "a.yaml",
            &[messages::DOCUMENT_SYMBOLS, messages::FOLDING_RANGES],
            5000
        ),
        "a.yaml：出于性能原因，文档符号和折叠范围已限制为最多 5000 项。"
    );
}

fn assert_chinese_diagnostics() {
    assert_eq!(
        messages_of("a: &x 1\n", StyleOptions::default()),
        ["未使用的锚点 \"&x\""]
    );
    let style = StyleOptions {
        flow_mapping: FlowStyle::Forbid,
        flow_sequence: FlowStyle::Forbid,
        key_ordering: true,
    };
    assert_eq!(messages_of("{a: 1}\n", style), ["禁止使用流式（flow）映射"]);
    assert_eq!(
        messages_of("b: 1\na: 2\n", style),
        ["映射中键 \"b\" 的顺序错误"]
    );

    // Composer (syntax) errors: constant messages and formatted templates.
    assert_eq!(
        messages_of("a: 1\n- b\n", StyleOptions::default()),
        [
            "隐式键必须位于同一行",
            "键所在行出现意外的 block-seq-ind",
            "隐式映射键后必须跟有映射值",
        ]
    );
    assert_eq!(
        messages_of("- a: b\n  - c\n", StyleOptions::default())[0],
        "块序列不能用作隐式映射键"
    );
    assert_eq!(
        messages_of("a: 1\n\tb: 2\n", StyleOptions::default()),
        ["不允许使用 Tab 作为缩进"]
    );
    assert_eq!(
        messages_of("foo\n: bar\n", StyleOptions::default())[0],
        "YAML stream 中出现意外的 map-value-ind token: \":\""
    );
}

fn assert_chinese_code_actions() {
    let text = "a: &x 1\n";
    let index = LineIndex::new(text);
    let file = parse_with(text, &ParseOptions::default(), Some(text));
    let found = diagnostics(
        Document {
            text,
            line_index: &index,
            unit: ColumnUnit::Utf16,
        },
        &ParseOptions::default(),
        &file,
        &FileSchemas::default(),
        StyleOptions::default(),
    );
    let diagnostic = &found[0];
    let anchor_diagnostic = json!({
        "range": {
            "start": {"line": diagnostic.range.start.line, "character": diagnostic.range.start.col},
            "end": {"line": diagnostic.range.end.line, "character": diagnostic.range.end.col},
        },
        "message": diagnostic.message,
        "source": diagnostic.source,
    });
    let titles = action_titles(text, json!([anchor_diagnostic]));
    assert!(
        titles.iter().any(|title| title == "删除未使用的锚点：&x"),
        "unused anchor quick fix: {titles:?}"
    );

    let boolean_diagnostic = json!({
        "range": {
            "start": {"line": 0, "character": 3},
            "end": {"line": 0, "character": 9},
        },
        "message": l10n("Incorrect type. Expected \"{0}\".", &["boolean"]),
        "source": "yaml-schema: test",
    });
    let titles = action_titles("a: \"true\"\n", json!([boolean_diagnostic]));
    assert!(
        titles.iter().any(|title| title == "转换为布尔值"),
        "boolean quick fix: {titles:?}"
    );

    let tab_text = "a: 1\n\tb: 2\n";
    let tab_index = LineIndex::new(tab_text);
    let tab_file = parse_with(tab_text, &ParseOptions::default(), Some(tab_text));
    let tab_found = diagnostics(
        Document {
            text: tab_text,
            line_index: &tab_index,
            unit: ColumnUnit::Utf16,
        },
        &ParseOptions::default(),
        &tab_file,
        &FileSchemas::default(),
        StyleOptions::default(),
    );
    let tab = &tab_found[0];
    let tab_diagnostic = json!({
        "range": {
            "start": {"line": tab.range.start.line, "character": tab.range.start.col},
            "end": {"line": tab.range.end.line, "character": tab.range.end.col},
        },
        "message": tab.message,
        "source": tab.source,
    });
    let titles = action_titles(tab_text, json!([tab_diagnostic]));
    assert!(
        titles.iter().any(|title| title == "将 Tab 转换为空格"),
        "tab quick fix: {titles:?}"
    );
}

fn assert_forced_locale_wins_over_the_client() {
    // `OXYAML_LOCALE` fixes the language before the client's `initialize.params.locale` arrives.
    force_locale("en");
    set_locale("zh-cn");
    assert_eq!(t("Unused anchor"), "Unused anchor");
    force_locale("zh-CN");
    set_locale("en");
    assert_eq!(t("Unused anchor"), "未使用的锚点");
}

#[test]
fn chinese_locale_translates_messages_and_titles() {
    // English is the default: the parity text.
    assert_eq!(t("Unused anchor"), "Unused anchor");
    assert_eq!(messages::unused_anchor("&x"), "Unused anchor \"&x\"");
    assert_eq!(
        messages_of("a: &x 1\n", StyleOptions::default()),
        ["Unused anchor \"&x\""]
    );
    assert_eq!(
        messages_of("a: 1\n- b\n", StyleOptions::default())[0],
        "Implicit keys need to be on a single line"
    );

    set_locale("zh-cn");
    assert_chinese_messages();
    assert_chinese_diagnostics();
    assert_chinese_code_actions();

    // Other Chinese tags use the same table; any other language is English again.
    for tag in ["zh", "zh-Hans", "zh_TW", "ZH-CN"] {
        set_locale(tag);
        assert_eq!(t("Unused anchor"), "未使用的锚点", "{tag}");
    }
    for tag in ["en", "en-US", "fr", ""] {
        set_locale(tag);
        assert_eq!(t("Unused anchor"), "Unused anchor", "{tag}");
        assert_eq!(
            messages::unused_anchor("&x"),
            "Unused anchor \"&x\"",
            "{tag}"
        );
    }
    assert_forced_locale_wins_over_the_client();
}
