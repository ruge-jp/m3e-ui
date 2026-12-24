//! OS 設定追従 + localStorage 永続化によるライト・ダーク切り替え。

/// ブラウザ localStorage に保存するテーマキー。
pub const THEME_STORAGE_KEY: &str = "m3e-theme";

/// 初期描画時のフラッシュ防止および WASM 起動前でも動作するテーマ切り替え初期化スクリプト。
pub const THEME_INIT_SCRIPT: &str = r#"(function(){
  var KEY = "m3e-theme";
  function apply(mode) {
    var root = document.documentElement;
    if (mode === "light" || mode === "dark") {
      root.dataset.theme = mode;
    } else {
      delete root.dataset.theme;
    }
    var icon = mode === "light" ? "☀" : (mode === "dark" ? "☾" : "◐");
    var label = mode === "light" ? "ライト" : (mode === "dark" ? "ダーク" : "自動");
    var nodes = document.querySelectorAll("[data-m3e-theme-toggle]");
    for (var i = 0; i < nodes.length; i++) {
      var ic = nodes[i].querySelector("[data-m3e-theme-icon]");
      var lb = nodes[i].querySelector("[data-m3e-theme-label]");
      if (ic) ic.textContent = icon;
      if (lb) lb.textContent = label;
      nodes[i].setAttribute("aria-label", "テーマ切替: 現在 " + label);
      nodes[i].setAttribute("data-theme-mode", mode || "auto");
    }
  }
  function current() {
    try {
      var v = localStorage.getItem(KEY);
      if (v === "light" || v === "dark") return v;
    } catch (_) {}
    return "auto";
  }
  window.__m3eSyncTheme = function() { apply(current()); };
  window.__m3eCycleTheme = function() {
    var cur = current();
    var next = cur === "auto" ? "light" : (cur === "light" ? "dark" : "auto");
    try {
      if (next === "auto") localStorage.removeItem(KEY);
      else localStorage.setItem(KEY, next);
    } catch (_) {}
    apply(next);
    return next;
  };
  apply(current());
  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", window.__m3eSyncTheme, { once: true });
  }
})();"#;

/// テーマモード（OS 自動追従 / ライト固定 / ダーク固定）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    Auto,
    Light,
    Dark,
}

impl ThemeMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Auto => "自動",
            Self::Light => "ライト",
            Self::Dark => "ダーク",
        }
    }

    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Auto => "◐",
            Self::Light => "☀",
            Self::Dark => "☾",
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Auto => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::Auto,
        }
    }

    #[must_use]
    pub fn parse(raw: &str) -> Self {
        match raw {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::Auto,
        }
    }
}

/// ブラウザ上で現在のテーマモードを読み取る（SSR 時は Auto を返す）。
#[must_use]
pub fn read_theme_mode() -> ThemeMode {
    #[cfg(all(target_arch = "wasm32", any(feature = "csr", feature = "hydrate")))]
    {
        if let Some(win) = web_sys::window()
            && let Ok(Some(storage)) = win.local_storage()
            && let Ok(Some(val)) = storage.get_item(THEME_STORAGE_KEY)
        {
            return ThemeMode::parse(&val);
        }
    }
    ThemeMode::Auto
}

/// ブラウザ上でテーマモードを適用・保存する（SSR 時は何もしない）。
pub fn apply_theme_mode(mode: ThemeMode) {
    #[cfg(all(target_arch = "wasm32", any(feature = "csr", feature = "hydrate")))]
    {
        if let Some(win) = web_sys::window() {
            if let Ok(Some(storage)) = win.local_storage() {
                match mode {
                    ThemeMode::Auto => {
                        let _ = storage.remove_item(THEME_STORAGE_KEY);
                    }
                    ThemeMode::Light | ThemeMode::Dark => {
                        let _ = storage.set_item(THEME_STORAGE_KEY, mode.as_str());
                    }
                }
            }
            if let Some(doc) = win.document()
                && let Some(root) = doc.document_element()
            {
                match mode {
                    ThemeMode::Auto => {
                        let _ = root.remove_attribute("data-theme");
                    }
                    ThemeMode::Light | ThemeMode::Dark => {
                        let _ = root.set_attribute("data-theme", mode.as_str());
                    }
                }
            }
        }
    }
    #[cfg(not(all(target_arch = "wasm32", any(feature = "csr", feature = "hydrate"))))]
    {
        let _ = mode;
    }
}

/// ブラウザ上で次のテーマモードへ切り替え、適用後のモードを返す。
pub fn cycle_theme_mode() -> ThemeMode {
    let next = read_theme_mode().next();
    apply_theme_mode(next);
    next
}
