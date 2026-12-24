# m3e-ui

Material 3 Expressive（material-colors 0.5.0 の ColorSpec2025 + SchemeExpressive、シードカラー #2563eb）に基づく CSS カスタムプロパティ・スプリングモーション・形状モーフィングと、Leptos 0.8（SSR / CSR / Hydrate）用の共通 UI コンポーネントを提供するクレート。

## 利用方法

サーバー側（Axum + Leptos SSR）では `ssr` feature を、ブラウザ側（Trunk + Leptos CSR / Hydrate）では `csr` または `hydrate` feature を有効にする。

## 提供コンポーネント

- カラートークン・CSS: `default_stylesheet`、`stylesheet`、`default_theme_tokens_css`、`expressive_scheme`
- SSR ドキュメント補助: `SsrDocument`、`render_ssr_document`、`extract_trunk_head`
- テーマ切替: `ThemeToggle`、`ThemeStylesheet`、`ThemeInitScript`、`ThemeMode`
- UI コンポーネント: `AppBar`、`Navigation`（`NavItem`）、`Button`、`ButtonGroup`、`Card`、`Chip`、`TextField`、`Dialog`、`Toast`
