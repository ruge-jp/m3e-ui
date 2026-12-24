//! Axum + Leptos SSR 用の HTML ドキュメント組み立て補助。

use crate::{css::stylesheet, theme::THEME_INIT_SCRIPT, tokens::DEFAULT_SEED_RGB};

/// Trunk が生成した index.html から `<head>...</head>` 内部のアセットローダタグを取り出す。
#[must_use]
pub fn extract_trunk_head(trunk_index_html: &str) -> &str {
    trunk_index_html
        .split_once("<head>")
        .and_then(|(_, rest)| rest.split_once("</head>"))
        .map_or("", |(head_inner, _)| head_inner.trim())
}

/// SSR HTML ドキュメント構成パラメータ。
#[derive(Debug, Clone, Copy)]
pub struct SsrDocument<'a> {
    pub lang: &'a str,
    pub title: &'a str,
    pub seed_rgb: u32,
    pub extra_css: &'a str,
    pub extra_head: &'a str,
    pub trunk_head: &'a str,
    pub body_html: &'a str,
}

impl<'a> SsrDocument<'a> {
    #[must_use]
    pub const fn new(title: &'a str, body_html: &'a str) -> Self {
        Self {
            lang: "ja",
            title,
            seed_rgb: DEFAULT_SEED_RGB,
            extra_css: "",
            extra_head: "",
            trunk_head: "",
            body_html,
        }
    }

    #[must_use]
    pub fn render(&self) -> String {
        let base_css = stylesheet(self.seed_rgb);
        let escaped_title = escape_html(self.title);
        format!(
            r#"<!DOCTYPE html><html lang="{lang}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>{escaped_title}</title><style id="m3e-stylesheet">{base_css}{extra_css}</style><script>{THEME_INIT_SCRIPT}</script>{extra_head}{trunk_head}</head><body>{body}</body></html>"#,
            lang = self.lang,
            extra_css = self.extra_css,
            extra_head = self.extra_head,
            trunk_head = self.trunk_head,
            body = self.body_html,
        )
    }
}

/// 既定シードカラー (#2563eb) で SSR HTML ドキュメント文字列を生成する。
#[must_use]
pub fn render_ssr_document(
    title: &str,
    extra_css: &str,
    trunk_head: &str,
    body_html: &str,
) -> String {
    SsrDocument {
        extra_css,
        trunk_head,
        ..SsrDocument::new(title, body_html)
    }
    .render()
}

fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_trunk_head_and_renders_document() {
        let index = "<!doctype html><html><head><link rel=\"modulepreload\" href=\"/ui.js\"></head><body></body></html>";
        let head = extract_trunk_head(index);
        assert_eq!(head, "<link rel=\"modulepreload\" href=\"/ui.js\">");

        let doc = render_ssr_document(
            "Test <App>",
            ".app{display:block}",
            head,
            "<div id=\"app\">ok</div>",
        );
        assert!(doc.contains("<title>Test &lt;App&gt;</title>"));
        assert!(doc.contains("--md-sys-color-primary:"));
        assert!(doc.contains("__m3eCycleTheme"));
        assert!(doc.contains("<link rel=\"modulepreload\" href=\"/ui.js\">"));
    }
}
