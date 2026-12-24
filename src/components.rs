//! Leptos 0.8 (SSR / CSR / Hydrate) 共通 M3 Expressive コンポーネント群。

use crate::{
    css::stylesheet,
    theme::{THEME_INIT_SCRIPT, apply_theme_mode, read_theme_mode},
    tokens::DEFAULT_SEED_RGB,
};
use leptos::prelude::*;

/// M3 Expressive スタイルシートを `<style>` 要素として出力する。
#[component]
pub fn ThemeStylesheet(#[prop(default = DEFAULT_SEED_RGB)] seed: u32) -> impl IntoView {
    let css = stylesheet(seed);
    view! { <style id="m3e-stylesheet">{css}</style> }
}

/// テーマ初期化スクリプトを `<script>` 要素として出力する。
#[component]
pub fn ThemeInitScript() -> impl IntoView {
    view! { <script>{THEME_INIT_SCRIPT}</script> }
}

/// OS 設定追従・ライト・ダークを切り替える M3 Expressive トグルボタン。
#[component]
pub fn ThemeToggle(#[prop(optional, into)] class: String) -> impl IntoView {
    let (mode, set_mode) = signal(read_theme_mode());
    Effect::new(move |_| {
        set_mode.set(read_theme_mode());
    });

    let btn_class = if class.is_empty() {
        "m3e-btn m3e-btn--tonal m3e-btn--sm".to_owned()
    } else {
        format!("m3e-btn m3e-btn--tonal m3e-btn--sm {class}")
    };

    view! {
        <button
            type="button"
            class=btn_class
            data-m3e-theme-toggle=""
            onclick="if(!this.dataset.wasmBound && window.__m3eCycleTheme){window.__m3eCycleTheme();}"
            on:click=move |_| {
                let next = mode.get().next();
                apply_theme_mode(next);
                set_mode.set(next);
            }
            data-wasm-bound=move || {
                #[cfg(target_arch = "wasm32")]
                {
                    "1"
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    ""
                }
            }
            aria-label=move || format!("テーマ切替: 現在 {}", mode.get().label())
        >
            <span data-m3e-theme-icon="" aria-hidden="true">
                {move || mode.get().icon()}
            </span>
            <span data-m3e-theme-label="">{move || mode.get().label()}</span>
        </button>
    }
}

/// M3 Expressive Top App Bar。
#[component]
pub fn AppBar(
    #[prop(into)] title: TextProp,
    #[prop(optional, into)] subtitle: Option<TextProp>,
    #[prop(optional, into)] leading: Option<AnyView>,
    #[prop(optional, into)] actions: Option<AnyView>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let cls = if class.is_empty() {
        "m3e-app-bar".to_owned()
    } else {
        format!("m3e-app-bar {class}")
    };
    view! {
        <header class=cls>
            {leading}
            <div class="m3e-app-bar__titles">
                <h1 class="m3e-app-bar__title">{move || title.get()}</h1>
                {subtitle.map(|sub| view! { <p class="m3e-app-bar__subtitle">{move || sub.get()}</p> })}
            </div>
            <div class="m3e-app-bar__actions">
                {actions}
            </div>
        </header>
    }
}

/// Navigation の各項目。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavItem {
    pub key: String,
    pub label: String,
    pub href: Option<String>,
    pub icon: Option<String>,
    pub badge: Option<String>,
}

impl NavItem {
    #[must_use]
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            href: None,
            icon: None,
            badge: None,
        }
    }

    #[must_use]
    pub fn with_href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }

    #[must_use]
    pub fn with_icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    #[must_use]
    pub fn with_badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }
}

/// M3 Expressive Navigation（縦 Rail / 横ピルバー両対応）。
#[component]
pub fn Navigation(
    items: Vec<NavItem>,
    #[prop(into)] active: TextProp,
    #[prop(default = false)] horizontal: bool,
    #[prop(optional)] on_select: Option<Callback<String>>,
    #[prop(optional, into)] aria_label: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let mut cls = String::from("m3e-nav");
    if horizontal {
        cls.push_str(" m3e-nav--horizontal");
    }
    if !class.is_empty() {
        cls.push(' ');
        cls.push_str(&class);
    }
    let nav_label = if aria_label.is_empty() {
        "ナビゲーション".to_owned()
    } else {
        aria_label
    };

    view! {
        <nav class=cls aria-label=nav_label>
            {items
                .into_iter()
                .map(|item| {
                    let key_for_active = item.key.clone();
                    let key_for_aria = item.key.clone();
                    let key_for_click = item.key.clone();
                    let active_prop = active.clone();
                    let active_aria = active.clone();
                    let is_active = move || active_prop.get().as_str() == key_for_active.as_str();
                    let item_cls = move || {
                        if is_active() {
                            "m3e-nav__item m3e-nav__item--active"
                        } else {
                            "m3e-nav__item"
                        }
                    };
                    let aria_current = move || {
                        if active_aria.get().as_str() == key_for_aria.as_str() {
                            Some("page")
                        } else {
                            None
                        }
                    };
                    let icon_view = item
                        .icon
                        .map(|ic| view! { <span class="m3e-nav__icon" aria-hidden="true">{ic}</span> });
                    let badge_view = item
                        .badge
                        .map(|bg| view! { <span class="m3e-nav__badge">{bg}</span> });
                    let label = item.label;

                    if let Some(href) = item.href {
                        view! {
                            <a
                                href=href
                                class=item_cls
                                aria-current=aria_current
                                on:click=move |ev| {
                                    if let Some(cb) = on_select {
                                        ev.prevent_default();
                                        cb.run(key_for_click.clone());
                                    }
                                }
                            >
                                {icon_view}
                                <span>{label}</span>
                                {badge_view}
                            </a>
                        }
                            .into_any()
                    } else {
                        view! {
                            <button
                                type="button"
                                class=item_cls
                                aria-current=aria_current
                                on:click=move |_| {
                                    if let Some(cb) = on_select {
                                        cb.run(key_for_click.clone());
                                    }
                                }
                            >
                                {icon_view}
                                <span>{label}</span>
                                {badge_view}
                            </button>
                        }
                            .into_any()
                    }
                })
                .collect_view()}
        </nav>
    }
}

/// Button の視覚バリアント。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    #[default]
    Filled,
    Tonal,
    Outlined,
    Text,
    Danger,
}

impl ButtonVariant {
    #[must_use]
    pub const fn class_name(self) -> &'static str {
        match self {
            Self::Filled => "m3e-btn--filled",
            Self::Tonal => "m3e-btn--tonal",
            Self::Outlined => "m3e-btn--outlined",
            Self::Text => "m3e-btn--text",
            Self::Danger => "m3e-btn--danger",
        }
    }
}

/// Button のサイズ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ButtonSize {
    #[must_use]
    pub const fn class_name(self) -> &'static str {
        match self {
            Self::Sm => "m3e-btn--sm",
            Self::Md => "",
            Self::Lg => "m3e-btn--lg",
        }
    }
}

/// M3 Expressive Button（押下時の形状モーフィング付き）。
#[component]
pub fn Button(
    #[prop(default = ButtonVariant::Filled)] variant: ButtonVariant,
    #[prop(default = ButtonSize::Md)] size: ButtonSize,
    #[prop(default = "button")] button_type: &'static str,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] aria_label: Option<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] selected: Option<Signal<bool>>,
    #[prop(optional)] on_click: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let base = format!(
        "m3e-btn {} {} {}",
        variant.class_name(),
        size.class_name(),
        class
    );
    let cls = move || {
        if selected.is_some_and(|s| s.get()) {
            format!("{} m3e-btn--selected", base.trim())
        } else {
            base.trim().to_owned()
        }
    };
    let aria_pressed = move || selected.map(|s| if s.get() { "true" } else { "false" });

    view! {
        <button
            type=button_type
            id=id
            class=cls
            aria-label=aria_label
            aria-pressed=aria_pressed
            disabled=move || disabled.get()
            on:click=move |_| {
                if let Some(cb) = on_click {
                    cb.run(());
                }
            }
        >
            {children()}
        </button>
    }
}

/// M3 Expressive ButtonGroup（標準 / 連結セグメント）。
#[component]
pub fn ButtonGroup(
    #[prop(default = true)] connected: bool,
    #[prop(optional, into)] aria_label: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let mut cls = String::from("m3e-btn-group");
    if connected {
        cls.push_str(" m3e-btn-group--connected");
    }
    if !class.is_empty() {
        cls.push(' ');
        cls.push_str(&class);
    }
    view! {
        <div role="group" aria-label=aria_label class=cls>
            {children()}
        </div>
    }
}

/// Card の視覚バリアント。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CardVariant {
    #[default]
    Elevated,
    Filled,
    Outlined,
}

impl CardVariant {
    #[must_use]
    pub const fn class_name(self) -> &'static str {
        match self {
            Self::Elevated => "m3e-card--elevated",
            Self::Filled => "m3e-card--filled",
            Self::Outlined => "m3e-card--outlined",
        }
    }
}

/// M3 Expressive Card。
#[component]
pub fn Card(
    #[prop(default = CardVariant::Elevated)] variant: CardVariant,
    #[prop(default = false)] interactive: bool,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] on_click: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let mut cls = format!("m3e-card {}", variant.class_name());
    if interactive || on_click.is_some() {
        cls.push_str(" m3e-card--interactive");
    }
    if !class.is_empty() {
        cls.push(' ');
        cls.push_str(&class);
    }
    view! {
        <div
            id=id
            class=cls
            on:click=move |_| {
                if let Some(cb) = on_click {
                    cb.run(());
                }
            }
        >
            {children()}
        </div>
    }
}

/// Chip の視覚バリアント。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChipVariant {
    #[default]
    Filter,
    Assist,
    Suggestion,
    Tonal,
}

/// M3 Expressive Chip。
#[component]
pub fn Chip(
    #[prop(into)] label: TextProp,
    #[prop(default = ChipVariant::Filter)] variant: ChipVariant,
    #[prop(optional, into)] selected: Signal<bool>,
    #[prop(optional)] on_click: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let variant_cls = match variant {
        ChipVariant::Tonal => " m3e-chip--tonal",
        ChipVariant::Filter | ChipVariant::Assist | ChipVariant::Suggestion => "",
    };
    let cls = move || {
        let mut c = format!("m3e-chip{variant_cls}");
        if selected.get() {
            c.push_str(" m3e-chip--selected");
        }
        if !class.is_empty() {
            c.push(' ');
            c.push_str(&class);
        }
        c
    };

    view! {
        <button
            type="button"
            class=cls
            aria-pressed=move || if selected.get() { "true" } else { "false" }
            on:click=move |_| {
                if let Some(cb) = on_click {
                    cb.run(());
                }
            }
        >
            {move || if selected.get() { "✓ " } else { "" }}
            <span>{move || label.get()}</span>
        </button>
    }
}

/// TextField の視覚バリアント。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextFieldVariant {
    #[default]
    Filled,
    Outlined,
}

/// M3 Expressive TextField。
#[component]
pub fn TextField(
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] name: Option<String>,
    #[prop(default = "text")] input_type: &'static str,
    #[prop(default = TextFieldVariant::Filled)] variant: TextFieldVariant,
    #[prop(optional, into)] label: Option<TextProp>,
    #[prop(optional, into)] placeholder: Option<String>,
    #[prop(optional, into)] value: Signal<String>,
    #[prop(default = false)] required: bool,
    #[prop(optional, into)] aria_label: Option<String>,
    #[prop(optional, into)] supporting_text: Option<TextProp>,
    #[prop(optional)] on_input: Option<Callback<String>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let input_cls = match variant {
        TextFieldVariant::Filled => "m3e-input",
        TextFieldVariant::Outlined => "m3e-input m3e-input--outlined",
    };
    let field_cls = if class.is_empty() {
        "m3e-field".to_owned()
    } else {
        format!("m3e-field {class}")
    };
    let id_for_label = id.clone();

    view! {
        <div class=field_cls>
            {label.map(|lb| view! {
                <label class="m3e-field__label" for=id_for_label.clone()>
                    {move || lb.get()}
                </label>
            })}
            <input
                id=id
                name=name
                type=input_type
                class=input_cls
                placeholder=placeholder
                required=required
                aria-label=aria_label
                prop:value=move || value.get()
                value=move || value.get()
                on:input=move |ev| {
                    if let Some(cb) = on_input {
                        cb.run(event_target_value(&ev));
                    }
                }
            />
            {supporting_text.map(|st| view! {
                <span class="m3e-field__supporting">{move || st.get()}</span>
            })}
        </div>
    }
}

/// M3 Expressive Dialog。
#[component]
pub fn Dialog(
    #[prop(into)] open: Signal<bool>,
    #[prop(into)] title: TextProp,
    #[prop(optional)] on_close: Option<Callback<()>>,
    #[prop(optional)] actions: Option<ChildrenFn>,
    children: ChildrenFn,
) -> impl IntoView {
    view! {
        <Show when=move || open.get()>
            <div
                class="m3e-dialog-backdrop"
                role="presentation"
                on:click=move |_| {
                    if let Some(cb) = on_close {
                        cb.run(());
                    }
                }
            >
                <div
                    role="dialog"
                    aria-modal="true"
                    class="m3e-dialog"
                    on:click=move |ev| ev.stop_propagation()
                >
                    <h2 class="m3e-dialog__title">{
                        let title = title.clone();
                        move || title.get()
                    }</h2>
                    <div class="m3e-dialog__content">{children()}</div>
                    {actions.clone().map(|act| view! {
                        <div class="m3e-dialog__actions">{act()}</div>
                    })}
                </div>
            </div>
        </Show>
    }
}

/// Toast の視覚バリアント。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastVariant {
    #[default]
    Info,
    Success,
    Error,
}

impl ToastVariant {
    #[must_use]
    pub const fn class_name(self) -> &'static str {
        match self {
            Self::Info => "m3e-toast",
            Self::Success => "m3e-toast m3e-toast--success",
            Self::Error => "m3e-toast m3e-toast--error",
        }
    }
}

/// M3 Expressive Toast / Snackbar。
#[component]
pub fn Toast(
    #[prop(into)] message: TextProp,
    #[prop(default = ToastVariant::Info)] variant: ToastVariant,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let cls = if class.is_empty() {
        variant.class_name().to_owned()
    } else {
        format!("{} {class}", variant.class_name())
    };
    view! {
        <div id=id role="status" aria-live="polite" class=cls>
            <span>{move || message.get()}</span>
        </div>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;

    #[test]
    fn renders_expressive_components_in_ssr() {
        let items = vec![
            NavItem::new("home", "ホーム").with_href("/").with_icon("⌂"),
            NavItem::new("feeds", "フィード")
                .with_href("/feeds")
                .with_badge("3"),
        ];
        let html = view! {
            <div class="m3e-shell">
                <AppBar
                    title="テストサイト"
                    subtitle="M3 Expressive"
                    actions=view! { <ThemeToggle /> }.into_any()
                />
                <div class="m3e-body">
                    <Navigation items=items active="home" />
                    <main class="m3e-main">
                        <Card variant=CardVariant::Elevated>
                            <TextField id="url-input" label="URL" placeholder="https://example.com" />
                            <ButtonGroup connected=true>
                                <Button variant=ButtonVariant::Filled>"保存"</Button>
                                <Button variant=ButtonVariant::Tonal>"更新"</Button>
                            </ButtonGroup>
                            <Chip label="すべて" selected=true />
                        </Card>
                        <Toast message="完了しました" variant=ToastVariant::Success />
                    </main>
                </div>
            </div>
        }
        .to_html();

        assert!(html.contains("m3e-app-bar"));
        assert!(html.contains("テストサイト"));
        assert!(html.contains("data-m3e-theme-toggle"));
        assert!(html.contains("m3e-btn-group--connected"));
        assert!(html.contains("m3e-chip--selected"));
        assert!(html.contains("m3e-toast--success"));
    }
}
