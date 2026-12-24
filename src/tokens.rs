//! material-colors 0.5.0 (ColorSpec2025 + SchemeExpressive) によるカラートークン生成。

use core::fmt::Write as _;
use material_colors::{
    color::Rgb,
    dynamic_color::{
        ColorSpec, ColorSpec2025, DynamicScheme, Platform, Role, SchemeResolver, SpecVersion,
        Variant,
    },
    hct::Hct,
    scheme::variant::SchemeExpressive,
};

/// 全サイト共通の既定シードカラー (#2563eb)。
pub const DEFAULT_SEED_RGB: u32 = 0x25_63_eb;

/// ColorSpec2025 と SchemeExpressive に基づく DynamicScheme を構築する。
#[must_use]
pub fn expressive_scheme(seed_rgb: u32, is_dark: bool) -> DynamicScheme {
    let source = Hct::new(Rgb::from_u32(seed_rgb));
    let variant = SchemeExpressive::VARIANT;
    debug_assert_eq!(variant, Variant::Expressive);
    let spec = ColorSpec2025;
    let primary = spec
        .get_primary_palette(variant, source, is_dark, Platform::Phone, 0.0)
        .expect("ColorSpec2025 primary palette");
    let secondary = spec
        .get_secondary_palette(variant, source, is_dark, Platform::Phone, 0.0)
        .expect("ColorSpec2025 secondary palette");
    let tertiary = spec
        .get_tertiary_palette(variant, source, is_dark, Platform::Phone, 0.0)
        .expect("ColorSpec2025 tertiary palette");
    let neutral = spec
        .get_neutral_palette(variant, source, is_dark, Platform::Phone, 0.0)
        .expect("ColorSpec2025 neutral palette");
    let neutral_variant = spec
        .get_neutral_variant_palette(variant, source, is_dark, Platform::Phone, 0.0)
        .expect("ColorSpec2025 neutral_variant palette");
    let error = spec.get_error_palette(variant, source, is_dark, Platform::Phone, 0.0);

    DynamicScheme::new(
        source,
        variant,
        is_dark,
        Some(0.0),
        primary,
        secondary,
        tertiary,
        neutral,
        neutral_variant,
        error,
    )
    .with_spec_version(SpecVersion::Spec2025)
    .with_platform(Platform::Phone)
}

/// 1 つの DynamicScheme から全 Role の `--md-sys-color-*` 宣言列を生成する。
#[must_use]
pub fn scheme_css_vars(scheme: &DynamicScheme) -> String {
    let resolver = SchemeResolver::new(scheme);
    let mut out = String::with_capacity(2800);
    for role in Role::ALL {
        let rgb = resolver.rgb(role);
        let name = role.name().replace('_', "-");
        let _ = writeln!(out, "  --md-sys-color-{name}: #{:06x};", rgb.as_u32());
    }
    out
}

/// M3 Expressive の形状・モーション・タイポグラフィ変数定義。
pub const EXPRESSIVE_FOUNDATION_TOKENS_CSS: &str = r#"  --md-sys-shape-corner-none: 0px;
  --md-sys-shape-corner-xs: 4px;
  --md-sys-shape-corner-sm: 8px;
  --md-sys-shape-corner-md: 12px;
  --md-sys-shape-corner-lg: 16px;
  --md-sys-shape-corner-lg-increased: 20px;
  --md-sys-shape-corner-xl: 28px;
  --md-sys-shape-corner-xl-increased: 32px;
  --md-sys-shape-corner-full: 9999px;
  --md-sys-motion-spring-fast-spatial: 350ms linear(0, 0.3667, 0.8271, 1.0779, 1.1152, 1.0573, 1.0049, 0.9859, 0.9901, 0.998, 1.001, 1);
  --md-sys-motion-spring-default-spatial: 500ms linear(0, 0.2458, 0.6521, 0.9468, 1.0631, 1.0592, 1.0218, 0.9977, 0.9937, 0.9975, 1);
  --md-sys-motion-spring-slow-spatial: 650ms linear(0, 0.1932, 0.5583, 0.8732, 1.0365, 1.0578, 1.0258, 0.9997, 0.9942, 0.9981, 1);
  --md-sys-motion-spring-fast-effects: 150ms cubic-bezier(0.31, 0.94, 0.34, 1);
  --md-sys-motion-spring-default-effects: 200ms cubic-bezier(0.34, 0.80, 0.34, 1);
  --md-sys-motion-spring-slow-effects: 300ms cubic-bezier(0.34, 0.88, 0.34, 1);
  --md-sys-typescale-font: "Inter", "Noto Sans JP", system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
  --md-sys-typescale-mono: "JetBrains Mono", ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  --md-sys-elevation-1: 0 1px 3px 1px color-mix(in srgb, var(--md-sys-color-shadow) 14%, transparent), 0 1px 2px 0 color-mix(in srgb, var(--md-sys-color-shadow) 24%, transparent);
  --md-sys-elevation-2: 0 2px 6px 2px color-mix(in srgb, var(--md-sys-color-shadow) 15%, transparent), 0 1px 2px 0 color-mix(in srgb, var(--md-sys-color-shadow) 26%, transparent);
  --md-sys-elevation-3: 0 4px 12px 3px color-mix(in srgb, var(--md-sys-color-shadow) 16%, transparent), 0 1px 3px 0 color-mix(in srgb, var(--md-sys-color-shadow) 28%, transparent);
"#;

/// 指定したシードカラーからライト・ダーク両対応の CSS カスタムプロパティ定義を生成する。
#[must_use]
pub fn theme_tokens_css(seed_rgb: u32) -> String {
    let light = scheme_css_vars(&expressive_scheme(seed_rgb, false));
    let dark = scheme_css_vars(&expressive_scheme(seed_rgb, true));
    format!(
        r#":root, :root[data-theme="light"] {{
  color-scheme: light;
  --md-ref-seed: #{seed_rgb:06x};
{EXPRESSIVE_FOUNDATION_TOKENS_CSS}{light}}}
@media (prefers-color-scheme: dark) {{
  :root:not([data-theme="light"]) {{
    color-scheme: dark;
{dark}  }}
}}
:root[data-theme="dark"] {{
  color-scheme: dark;
{dark}}}
@media (prefers-reduced-motion: reduce) {{
  :root {{
    --md-sys-motion-spring-fast-spatial: 120ms linear;
    --md-sys-motion-spring-default-spatial: 150ms linear;
    --md-sys-motion-spring-slow-spatial: 180ms linear;
    --md-sys-motion-spring-fast-effects: 80ms linear;
    --md-sys-motion-spring-default-effects: 100ms linear;
    --md-sys-motion-spring-slow-effects: 120ms linear;
  }}
}}
"#
    )
}

/// 既定シードカラー (#2563eb) のトークン CSS を返す。
#[must_use]
pub fn default_theme_tokens_css() -> String {
    theme_tokens_css(DEFAULT_SEED_RGB)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_light_and_dark_expressive_2025_tokens() {
        let css = default_theme_tokens_css();
        assert!(css.contains("--md-ref-seed: #2563eb;"));
        assert!(css.contains("--md-sys-color-primary:"));
        assert!(css.contains("--md-sys-color-primary-dim:"));
        assert!(css.contains("--md-sys-color-surface-container-highest:"));
        assert!(css.contains(":root[data-theme=\"dark\"]"));
        assert!(css.contains("prefers-color-scheme: dark"));

        let light = expressive_scheme(DEFAULT_SEED_RGB, false);
        let dark = expressive_scheme(DEFAULT_SEED_RGB, true);
        assert_eq!(light.spec_version, SpecVersion::Spec2025);
        assert_eq!(light.variant, Variant::Expressive);
        assert_ne!(light.surface(), dark.surface());
    }
}
