//! M3 Expressive コンポーネント・レイアウト CSS。

use crate::tokens::{DEFAULT_SEED_RGB, theme_tokens_css};

/// M3 Expressive 共通スタイルシート（コンポーネント・レイアウト・形状モーフィング）。
pub const EXPRESSIVE_COMPONENTS_CSS: &str = r#"
*, *::before, *::after {
  box-sizing: border-box;
}

html, body {
  margin: 0;
  padding: 0;
  min-height: 100%;
  background-color: var(--md-sys-color-surface);
  color: var(--md-sys-color-on-surface);
  font-family: var(--md-sys-typescale-font);
  font-size: 14px;
  line-height: 1.5;
  -webkit-font-smoothing: antialiased;
}

a {
  color: var(--md-sys-color-primary);
  text-decoration: none;
}
a:hover {
  text-decoration: underline;
}

/* --- App Shell & Layout --- */
.m3e-shell {
  min-height: 100dvh;
  display: flex;
  flex-direction: column;
  background-color: var(--md-sys-color-surface-container-lowest);
  color: var(--md-sys-color-on-surface);
}

.m3e-app-bar {
  position: sticky;
  top: 0;
  z-index: 30;
  min-height: 64px;
  padding: 8px 20px;
  display: flex;
  align-items: center;
  gap: 12px;
  background-color: color-mix(in srgb, var(--md-sys-color-surface-container) 88%, transparent);
  backdrop-filter: blur(14px);
  border-bottom: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 60%, transparent);
  transition: background-color var(--md-sys-motion-spring-default-effects);
}

.m3e-app-bar__titles {
  display: flex;
  flex-direction: column;
  min-width: 0;
  flex: 1;
}

.m3e-app-bar__title {
  margin: 0;
  font-size: 1.25rem;
  font-weight: 700;
  letter-spacing: -0.01em;
  color: var(--md-sys-color-on-surface);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.m3e-app-bar__subtitle {
  margin: 0;
  font-size: 0.78rem;
  color: var(--md-sys-color-on-surface-variant);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.m3e-app-bar__actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.m3e-body {
  flex: 1;
  display: flex;
  min-height: 0;
}

.m3e-main {
  flex: 1;
  min-width: 0;
  padding: 20px 24px;
}

.m3e-container {
  max-width: 1280px;
  margin: 0 auto;
  width: 100%;
}

/* --- Navigation (Rail / Drawer / Bar) --- */
.m3e-nav {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 12px;
  width: 240px;
  flex-shrink: 0;
  background-color: var(--md-sys-color-surface-container-low);
  border-right: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 55%, transparent);
}

.m3e-nav--horizontal {
  flex-direction: row;
  width: auto;
  padding: 6px;
  border-right: none;
  background-color: var(--md-sys-color-surface-container);
  border-radius: var(--md-sys-shape-corner-full);
  overflow-x: auto;
  scrollbar-width: thin;
}

.m3e-nav__item {
  display: inline-flex;
  align-items: center;
  gap: 12px;
  min-height: 44px;
  padding: 8px 16px;
  border: none;
  border-radius: var(--md-sys-shape-corner-full);
  background: transparent;
  color: var(--md-sys-color-on-surface-variant);
  font: inherit;
  font-weight: 600;
  text-decoration: none;
  cursor: pointer;
  white-space: nowrap;
  transition:
    border-radius var(--md-sys-motion-spring-fast-spatial),
    transform var(--md-sys-motion-spring-fast-spatial),
    background-color var(--md-sys-motion-spring-fast-effects),
    color var(--md-sys-motion-spring-fast-effects);
}

.m3e-nav__item:hover {
  text-decoration: none;
  background-color: color-mix(in srgb, var(--md-sys-color-on-surface) 8%, transparent);
  color: var(--md-sys-color-on-surface);
}

.m3e-nav__item:active {
  border-radius: var(--md-sys-shape-corner-md);
  transform: scale(0.97);
}

.m3e-nav__item--active,
.m3e-nav__item[aria-current="page"] {
  background-color: var(--md-sys-color-secondary-container);
  color: var(--md-sys-color-on-secondary-container);
}

.m3e-nav__icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 22px;
  font-size: 1.05rem;
}

.m3e-nav__badge {
  margin-left: auto;
  padding: 2px 8px;
  border-radius: var(--md-sys-shape-corner-full);
  background-color: var(--md-sys-color-tertiary-container);
  color: var(--md-sys-color-on-tertiary-container);
  font-size: 0.75rem;
  font-weight: 700;
}

/* --- Expressive Buttons & Shape Morphing --- */
.m3e-btn {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  min-height: 40px;
  padding: 0 20px;
  border: 1px solid transparent;
  border-radius: var(--md-sys-shape-corner-full);
  font: inherit;
  font-size: 0.875rem;
  font-weight: 600;
  letter-spacing: 0.01em;
  cursor: pointer;
  user-select: none;
  white-space: nowrap;
  text-decoration: none;
  transition:
    border-radius var(--md-sys-motion-spring-fast-spatial),
    transform var(--md-sys-motion-spring-fast-spatial),
    background-color var(--md-sys-motion-spring-fast-effects),
    color var(--md-sys-motion-spring-fast-effects),
    box-shadow var(--md-sys-motion-spring-fast-effects),
    border-color var(--md-sys-motion-spring-fast-effects);
}

.m3e-btn--sm {
  min-height: 32px;
  padding: 0 14px;
  font-size: 0.8125rem;
}

.m3e-btn--lg {
  min-height: 52px;
  padding: 0 28px;
  font-size: 1rem;
}

.m3e-btn:active:not(:disabled) {
  border-radius: var(--md-sys-shape-corner-md);
  transform: scale(0.96);
}

.m3e-btn[aria-pressed="true"],
.m3e-btn--selected {
  border-radius: var(--md-sys-shape-corner-lg);
}

.m3e-btn:focus-visible,
.m3e-icon-btn:focus-visible,
.m3e-chip:focus-visible,
.m3e-nav__item:focus-visible {
  outline: 3px solid var(--md-sys-color-primary);
  outline-offset: 2px;
}

.m3e-btn:disabled,
.m3e-icon-btn:disabled {
  opacity: 0.42;
  cursor: not-allowed;
  pointer-events: none;
}

.m3e-btn--filled {
  background-color: var(--md-sys-color-primary);
  color: var(--md-sys-color-on-primary);
}
.m3e-btn--filled:hover:not(:disabled) {
  background-color: color-mix(in srgb, var(--md-sys-color-primary) 90%, var(--md-sys-color-on-primary));
  box-shadow: var(--md-sys-elevation-1);
}

.m3e-btn--tonal {
  background-color: var(--md-sys-color-secondary-container);
  color: var(--md-sys-color-on-secondary-container);
}
.m3e-btn--tonal:hover:not(:disabled) {
  background-color: color-mix(in srgb, var(--md-sys-color-secondary-container) 88%, var(--md-sys-color-on-secondary-container));
}
.m3e-btn--tonal[aria-pressed="true"],
.m3e-btn--tonal.m3e-btn--selected {
  background-color: var(--md-sys-color-primary);
  color: var(--md-sys-color-on-primary);
}

.m3e-btn--outlined {
  background-color: transparent;
  border-color: var(--md-sys-color-outline);
  color: var(--md-sys-color-on-surface);
}
.m3e-btn--outlined:hover:not(:disabled) {
  background-color: color-mix(in srgb, var(--md-sys-color-on-surface) 8%, transparent);
}

.m3e-btn--text {
  background-color: transparent;
  color: var(--md-sys-color-primary);
  padding: 0 14px;
}
.m3e-btn--text:hover:not(:disabled) {
  background-color: color-mix(in srgb, var(--md-sys-color-primary) 10%, transparent);
}

.m3e-btn--danger {
  background-color: var(--md-sys-color-error);
  color: var(--md-sys-color-on-error);
}
.m3e-btn--danger:hover:not(:disabled) {
  background-color: color-mix(in srgb, var(--md-sys-color-error) 88%, var(--md-sys-color-on-error));
  box-shadow: var(--md-sys-elevation-1);
}

.m3e-icon-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  padding: 0;
  border: 1px solid transparent;
  border-radius: var(--md-sys-shape-corner-full);
  background-color: var(--md-sys-color-surface-container-high);
  color: var(--md-sys-color-on-surface-variant);
  font: inherit;
  font-size: 1.05rem;
  cursor: pointer;
  transition:
    border-radius var(--md-sys-motion-spring-fast-spatial),
    transform var(--md-sys-motion-spring-fast-spatial),
    background-color var(--md-sys-motion-spring-fast-effects),
    color var(--md-sys-motion-spring-fast-effects);
}
.m3e-icon-btn:hover:not(:disabled) {
  background-color: var(--md-sys-color-secondary-container);
  color: var(--md-sys-color-on-secondary-container);
}
.m3e-icon-btn:active:not(:disabled) {
  border-radius: var(--md-sys-shape-corner-md);
  transform: scale(0.92);
}

/* --- Expressive Button Group (Standard & Connected) --- */
.m3e-btn-group {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
}

.m3e-btn-group--connected {
  gap: 2px;
}
.m3e-btn-group--connected > .m3e-btn {
  border-radius: var(--md-sys-shape-corner-sm);
}
.m3e-btn-group--connected > .m3e-btn:first-child {
  border-top-left-radius: var(--md-sys-shape-corner-full);
  border-bottom-left-radius: var(--md-sys-shape-corner-full);
}
.m3e-btn-group--connected > .m3e-btn:last-child {
  border-top-right-radius: var(--md-sys-shape-corner-full);
  border-bottom-right-radius: var(--md-sys-shape-corner-full);
}
.m3e-btn-group--connected > .m3e-btn[aria-pressed="true"],
.m3e-btn-group--connected > .m3e-btn.m3e-btn--selected {
  border-radius: var(--md-sys-shape-corner-full);
}

/* --- Cards --- */
.m3e-card {
  border-radius: var(--md-sys-shape-corner-lg-increased);
  padding: 20px;
  transition:
    transform var(--md-sys-motion-spring-default-spatial),
    border-radius var(--md-sys-motion-spring-fast-spatial),
    background-color var(--md-sys-motion-spring-default-effects),
    box-shadow var(--md-sys-motion-spring-default-effects),
    border-color var(--md-sys-motion-spring-default-effects);
}

.m3e-card--elevated {
  background-color: var(--md-sys-color-surface-container-low);
  box-shadow: var(--md-sys-elevation-1);
}

.m3e-card--filled {
  background-color: var(--md-sys-color-surface-container-highest);
}

.m3e-card--outlined {
  background-color: var(--md-sys-color-surface);
  border: 1px solid var(--md-sys-color-outline-variant);
}

.m3e-card--interactive {
  cursor: pointer;
}
.m3e-card--interactive:hover {
  transform: translateY(-2px);
  box-shadow: var(--md-sys-elevation-2);
}
.m3e-card--interactive:active {
  border-radius: var(--md-sys-shape-corner-md);
  transform: scale(0.99);
}

/* --- Chips --- */
.m3e-chip {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-height: 32px;
  padding: 0 14px;
  border-radius: var(--md-sys-shape-corner-sm);
  border: 1px solid var(--md-sys-color-outline-variant);
  background-color: var(--md-sys-color-surface-container-low);
  color: var(--md-sys-color-on-surface-variant);
  font: inherit;
  font-size: 0.8125rem;
  font-weight: 600;
  cursor: pointer;
  transition:
    border-radius var(--md-sys-motion-spring-fast-spatial),
    transform var(--md-sys-motion-spring-fast-spatial),
    background-color var(--md-sys-motion-spring-fast-effects),
    color var(--md-sys-motion-spring-fast-effects),
    border-color var(--md-sys-motion-spring-fast-effects);
}
.m3e-chip:hover {
  background-color: var(--md-sys-color-surface-container-high);
  color: var(--md-sys-color-on-surface);
}
.m3e-chip:active {
  transform: scale(0.95);
}
.m3e-chip--selected,
.m3e-chip[aria-pressed="true"],
.m3e-chip[aria-selected="true"] {
  border-radius: var(--md-sys-shape-corner-full);
  border-color: transparent;
  background-color: var(--md-sys-color-secondary-container);
  color: var(--md-sys-color-on-secondary-container);
}
.m3e-chip--tonal {
  border-color: transparent;
  background-color: var(--md-sys-color-tertiary-container);
  color: var(--md-sys-color-on-tertiary-container);
}

/* --- TextFields & Selects --- */
.m3e-field {
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
}

.m3e-field__label {
  font-size: 0.8125rem;
  font-weight: 600;
  color: var(--md-sys-color-on-surface-variant);
}

.m3e-input,
.m3e-select,
.m3e-textarea {
  width: 100%;
  min-height: 42px;
  padding: 8px 14px;
  font: inherit;
  color: var(--md-sys-color-on-surface);
  background-color: var(--md-sys-color-surface-container-highest);
  border: 1px solid var(--md-sys-color-outline-variant);
  border-radius: var(--md-sys-shape-corner-md);
  transition:
    border-color var(--md-sys-motion-spring-fast-effects),
    box-shadow var(--md-sys-motion-spring-fast-effects),
    background-color var(--md-sys-motion-spring-fast-effects);
}

.m3e-input--outlined,
.m3e-select--outlined {
  background-color: var(--md-sys-color-surface);
  border-color: var(--md-sys-color-outline);
}

.m3e-input:focus,
.m3e-select:focus,
.m3e-textarea:focus {
  outline: none;
  border-color: var(--md-sys-color-primary);
  box-shadow: 0 0 0 2px color-mix(in srgb, var(--md-sys-color-primary) 26%, transparent);
}

.m3e-field__supporting {
  font-size: 0.75rem;
  color: var(--md-sys-color-on-surface-variant);
}

/* --- Dialog --- */
.m3e-dialog-backdrop {
  position: fixed;
  inset: 0;
  z-index: 60;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 16px;
  background-color: color-mix(in srgb, var(--md-sys-color-scrim) 48%, transparent);
  backdrop-filter: blur(4px);
}

.m3e-dialog {
  width: min(560px, 95vw);
  max-height: 88dvh;
  overflow: auto;
  padding: 24px;
  border: none;
  border-radius: var(--md-sys-shape-corner-xl);
  background-color: var(--md-sys-color-surface-container-high);
  color: var(--md-sys-color-on-surface);
  box-shadow: var(--md-sys-elevation-3);
}

.m3e-dialog__title {
  margin: 0 0 12px;
  font-size: 1.35rem;
  font-weight: 700;
}

.m3e-dialog__actions {
  margin-top: 20px;
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}

/* --- Toast / Snackbar --- */
.m3e-toast {
  display: inline-flex;
  align-items: center;
  gap: 12px;
  padding: 12px 20px;
  border-radius: var(--md-sys-shape-corner-lg);
  background-color: var(--md-sys-color-inverse-surface);
  color: var(--md-sys-color-inverse-on-surface);
  box-shadow: var(--md-sys-elevation-3);
  font-weight: 500;
  transition:
    transform var(--md-sys-motion-spring-default-spatial),
    opacity var(--md-sys-motion-spring-default-effects);
}

.m3e-toast--success {
  background-color: var(--md-sys-color-primary-container);
  color: var(--md-sys-color-on-primary-container);
}

.m3e-toast--error {
  background-color: var(--md-sys-color-error-container);
  color: var(--md-sys-color-on-error-container);
}

.m3e-toast-region {
  position: fixed;
  bottom: 24px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 80;
  max-width: 94vw;
}

/* --- Floating Toolbar & Progress --- */
.m3e-toolbar {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 8px 14px;
  border-radius: var(--md-sys-shape-corner-full);
  background-color: var(--md-sys-color-surface-container-high);
  box-shadow: var(--md-sys-elevation-2);
}

.m3e-spinner {
  width: 32px;
  height: 32px;
  border-radius: 50%;
  border: 3.5px solid var(--md-sys-color-secondary-container);
  border-top-color: var(--md-sys-color-primary);
  animation: m3e-spin 850ms cubic-bezier(0.4, 0.15, 0.6, 0.85) infinite;
}

@keyframes m3e-spin {
  to { transform: rotate(360deg); }
}

@media (max-width: 820px) {
  .m3e-body {
    flex-direction: column;
  }
  .m3e-nav:not(.m3e-nav--drawer) {
    width: 100%;
    flex-direction: row;
    overflow-x: auto;
    border-right: none;
    border-bottom: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 55%, transparent);
    padding: 8px 12px;
  }
  .m3e-main {
    padding: 14px;
  }
}
"#;

/// トークン定義とコンポーネント CSS を連結した完全なスタイルシートを返す。
#[must_use]
pub fn stylesheet(seed_rgb: u32) -> String {
    let tokens = theme_tokens_css(seed_rgb);
    let mut out = String::with_capacity(tokens.len() + EXPRESSIVE_COMPONENTS_CSS.len());
    out.push_str(&tokens);
    out.push_str(EXPRESSIVE_COMPONENTS_CSS);
    out
}

/// 既定シードカラー (#2563eb) の完全なスタイルシートを返す。
#[must_use]
pub fn default_stylesheet() -> String {
    stylesheet(DEFAULT_SEED_RGB)
}
