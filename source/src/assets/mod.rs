//! Embedded launcher assets with resolution folders: 96, 128, 256, 512.
//!
//! PNG files (`rust.png`, `java.png`) placed under `src/assets/<size>/`
//! are compiled into the binary via `rust-embed`. If a PNG has not been
//! added yet, a stylized colored glyph is rendered as fallback.

use gpui_kit::prelude::*;
use gpui_kit::*;
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "src/assets/"]
pub struct EmbeddedAssets;

/// Supported asset resolution folders.
pub const SIZES: [u32; 4] = [96, 128, 256, 512];

/// Game engine mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    Rust,
    Java,
}

impl Engine {
    pub fn file_stem(self) -> &'static str {
        match self {
            Engine::Rust => "rust",
            Engine::Java => "java",
        }
    }

    /// Fallback letter for the stylized glyph when no PNG is embedded.
    pub fn fallback_letter(self) -> &'static str {
        match self {
            Engine::Rust => "R",
            Engine::Java => "J",
        }
    }

    /// Fallback accent hue for the stylized glyph (0..1 HSL hue).
    pub fn fallback_hue(self) -> f32 {
        match self {
            Engine::Rust => 0.02,
            Engine::Java => 0.60,
        }
    }
}

/// Choose resolution folder based on effective window width.
pub fn pick_size(window_width: f32, scale: f32) -> u32 {
    let effective = window_width * scale;
    if effective >= 1920.0 {
        512
    } else if effective >= 1280.0 {
        256
    } else if effective >= 800.0 {
        128
    } else {
        96
    }
}

/// Returns an asset URI if the PNG exists inside `src/assets/<size>/`,
/// otherwise `None` (caller should use the fallback glyph).
pub fn icon_uri(engine: Engine, size: u32) -> Option<String> {
    let png = format!("{}/{}.png", size, engine.file_stem());
    if EmbeddedAssets::get(&png).is_some() {
        return Some(format!("assets/{}", png));
    }
    None
}

/// Image element for a given engine, sized for the folder resolution.
/// Falls back to a stylized circular glyph when no PNG is embedded.
pub fn engine_icon(engine: Engine, icon_size: f32) -> AnyElement {
    let uri = icon_uri(engine, pick_size(1280.0, 1.0));
    if let Some(path) = uri {
        img(SharedString::from(path))
            .w(px(icon_size))
            .h(px(icon_size))
            .into_any_element()
    } else {
        let hue = engine.fallback_hue();
        let letter = engine.fallback_letter();
        div()
            .w(px(icon_size))
            .h(px(icon_size))
            .rounded_full()
            .bg(hsla(hue, 0.85, 0.28, 1.0))
            .border_2()
            .border_color(hsla(hue, 0.95, 0.72, 0.7))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .text_size(px(icon_size * 0.42))
                    .text_color(hsla(0.0, 0.0, 0.98, 1.0))
                    .child(letter),
            )
            .into_any_element()
    }
}
