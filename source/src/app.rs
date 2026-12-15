use anyhow::Result;
use gpui_kit::*;
use gpui_kit_material::{
    color::themes::{Contrast, ThemeId, ThemeMode},
    icons::Assets,
    theme,
};

use crate::ui::screens::login::LoginView;

pub fn run() -> Result<()> {
    tracing::info!("opening login screen");

    if let Err(e) = crate::deps::check_dependencies() {
        tracing::error!("\n\n{}\n\n", e);
        eprintln!("\n\n{}\n\n", e);
        std::process::exit(1);
    }

    gpui_kit::application()
        .with_assets(Assets::new())
        .run(|cx| {
            gpui_kit::init(cx);
            gpui_kit_material::init(cx);

            // Initialize the dark theme
            let scheme = ThemeId::Baseline.scheme(ThemeMode::Dark, Contrast::Standard);
            theme::init_component_theme(scheme, 1.0, cx);

            gpui_kit::open_window(WindowOptions::default(), cx, |_window, cx| {
                cx.new(|cx| LoginView::new(cx))
            })
            .expect("failed to open window");
        });

    Ok(())
}
