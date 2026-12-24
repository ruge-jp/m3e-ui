//! Material 3 Expressive ベースの共通トークン・CSS・Leptos コンポーネント。

pub mod css;
pub mod ssr;
pub mod theme;
pub mod tokens;

#[cfg(any(feature = "ssr", feature = "csr", feature = "hydrate"))]
pub mod components;

pub use css::{EXPRESSIVE_COMPONENTS_CSS, default_stylesheet, stylesheet};
pub use ssr::{SsrDocument, extract_trunk_head, render_ssr_document};
pub use theme::{THEME_INIT_SCRIPT, THEME_STORAGE_KEY, ThemeMode};
pub use tokens::{
    DEFAULT_SEED_RGB, default_theme_tokens_css, expressive_scheme, scheme_css_vars,
    theme_tokens_css,
};

#[cfg(any(feature = "ssr", feature = "csr", feature = "hydrate"))]
pub use components::*;
