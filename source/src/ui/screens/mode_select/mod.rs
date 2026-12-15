//! "Select Mode" screen: split-screen Rust (Red) vs Java (Blue)
//! with Material 3 Expressive spring entrance, hover elevation/scale,
//! center gradient blend, and dynamic cursor spotlight.

use gpui_kit::base::{spring, Spring};
use gpui_kit::*;
use gpui_kit_material::prelude::*;
use std::time::Duration;

use crate::assets::{engine_icon, Engine};
use crate::ui::root::RootView;

/// Pack 0xRRGGBBAA into gpui's `rgba(hex)` helper.
fn c(hex: u32, alpha: f32) -> Rgba {
    let a = (alpha.clamp(0.0, 1.0) * 255.0) as u32;
    rgba((hex << 8) | a)
}

pub struct ModeSelectView {
    _parent: WeakEntity<RootView>,
    entrance_id: &'static str,
    entrance_primed: bool,
    spot_x_id: &'static str,
    spot_y_id: &'static str,
    cursor_x: f32,
    cursor_y: f32,
    spot_initialized: bool,
    mouse_idle_secs: f32,
    has_mouse_moved: bool,
}

impl ModeSelectView {
    pub fn new(_parent: WeakEntity<RootView>, _cx: &mut Context<Self>) -> Self {
        let uid = uuid::Uuid::new_v4();
        let leak = |suffix: &str| -> &'static str {
            Box::leak(format!("mode-select-{}-{}", suffix, uid).into_boxed_str())
        };
        Self {
            _parent,
            entrance_id: leak("entrance"),
            entrance_primed: false,
            spot_x_id: leak("spot-x"),
            spot_y_id: leak("spot-y"),
            cursor_x: 600.0,
            cursor_y: 0.0,
            spot_initialized: false,
            mouse_idle_secs: 10.0,
            has_mouse_moved: false,
        }
    }
}

impl Render for ModeSelectView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let vp = window.viewport_size();
        let vp_w: f32 = vp.width.into();
        let vp_h: f32 = vp.height.into();

        let spatial = Spring::new(Duration::from_millis(520)).with_damping(0.55);
        let p_raw = if !self.entrance_primed {
            let _ = spring(self.entrance_id, 0.0, spatial, window, cx);
            self.entrance_primed = true;
            0.0
        } else {
            spring(self.entrance_id, 1.0, spatial, window, cx)
        };
        let p = p_raw.clamp(0.0, 1.0);

        if self.has_mouse_moved {
            self.mouse_idle_secs += 0.016;
            if self.mouse_idle_secs < 4.5 {
                cx.notify();
            }
        }
        let idle = !self.has_mouse_moved || self.mouse_idle_secs > 3.0;
        let target_spot_x = if idle { vp_w * 0.5 } else { self.cursor_x };
        let target_spot_y = if idle { 0.0 } else { self.cursor_y };

        let spot_policy = Spring::new(Duration::from_millis(320)).with_damping(0.82);
        let spot_x = if !self.spot_initialized {
            let _ = spring(self.spot_x_id, target_spot_x, spot_policy, window, cx);
            target_spot_x
        } else {
            spring(self.spot_x_id, target_spot_x, spot_policy, window, cx)
        };
        let spot_y = if !self.spot_initialized {
            let _ = spring(self.spot_y_id, target_spot_y, spot_policy, window, cx);
            self.spot_initialized = true;
            target_spot_y
        } else {
            spring(self.spot_y_id, target_spot_y, spot_policy, window, cx)
        };

        let rust_cx = vp_w * 0.25;
        let java_cx = vp_w * 0.75;
        let cy = vp_h * 0.5;
        let d_rust = ((spot_x - rust_cx).powi(2) + (spot_y - cy).powi(2)).sqrt();
        let d_java = ((spot_x - java_cx).powi(2) + (spot_y - cy).powi(2)).sqrt();
        let illum_rust = (1.0 - d_rust / (vp_w * 0.75).max(1.0)).clamp(0.0, 1.0);
        let illum_java = (1.0 - d_java / (vp_w * 0.75).max(1.0)).clamp(0.0, 1.0);

        // linear_gradient(angle, from: impl Into<LinearColorStop>, to: impl Into<LinearColorStop>)
        // LinearColorStop is (position: f32, color: Rgba) via tuple conversion.
        let left_grad = linear_gradient(
            155.0,
            linear_color_stop(c(0xF05A46, 1.0), 0.0),
            linear_color_stop(c(0x781914, 1.0), 1.0),
        );
        let right_grad = linear_gradient(
            155.0,
            linear_color_stop(c(0x3C78EB, 1.0), 0.0),
            linear_color_stop(c(0x142878, 1.0), 1.0),
        );
        let center_blend = linear_gradient(
            90.0,
            linear_color_stop(c(0x8C2823, 0.0), 0.0),
            linear_color_stop(c(0x1E3C96, 0.0), 1.0),
        );

        let spotlight_layers: Vec<Div> = (0..12)
            .map(|i| {
                let frac = i as f32 / 11.0;
                let radius = 90.0 + frac * 430.0;
                let alpha = (1.0 - frac).powf(2.2) * 0.085 * p.max(0.4);
                div()
                    .absolute()
                    .left(px(spot_x - radius))
                    .top(px(spot_y - radius))
                    .w(px(radius * 2.0))
                    .h(px(radius * 2.0))
                    .rounded_full()
                    .bg(c(0xFFFFFF, alpha))
            })
            .collect();

        let slide_in = 48.0 * (1.0 - p_raw);

        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(c(0x0A0A0C, 1.0))
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _window, cx| {
                let x: f32 = ev.position.x.into();
                let y: f32 = ev.position.y.into();
                this.cursor_x = x;
                this.cursor_y = y;
                this.has_mouse_moved = true;
                this.mouse_idle_secs = 0.0;
                cx.notify();
            }))
            .child(
                div()
                    .size_full()
                    .flex()
                    .flex_row()
                    .child(div().flex_1().h_full().bg(left_grad))
                    .child(div().flex_1().h_full().bg(right_grad)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(0.0))
                    .bottom(px(0.0))
                    .left(relative(0.5))
                    .ml(px(-120.0))
                    .w(px(240.0))
                    .bg(center_blend),
            )
            .child(div().absolute().inset_0().children(spotlight_layers))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .flex_row()
                    // LEFT: Rust
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .relative()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap(px(18.0))
                                    .p(px(28.0))
                                    .w(px(420.0))
                                    .bg(c(0x501412, 0.55 + 0.1 * illum_rust))
                                    .rounded(px(28.0))
                                    .border_1()
                                    .border_color(c(0xFF9682, 0.4))
                                    .mt(px(-slide_in))
                                    .hover(|s| s.bg(c(0x6E1C18, 0.7)))
                                    .child(engine_icon(Engine::Rust, 132.0))
                                    .child(
                                        div()
                                            .text_size(px(32.0))
                                            .text_color(c(0xFAFAFA, 1.0))
                                            .child("Rust Engine"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(14.0))
                                            .text_color(c(0xF0D2CD, 0.92))
                                            .text_center()
                                            .child("High-performance native Rust runtime. Instant startup, low memory footprint, Vulkan/wgpu rendering."),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .gap(px(8.0))
                                            .child(
                                                div()
                                                    .px(px(12.0))
                                                    .py(px(6.0))
                                                    .rounded(px(12.0))
                                                    .bg(c(0xFFB4A0, 0.22))
                                                    .text_size(px(12.0))
                                                    .text_color(c(0xFFE6DC, 1.0))
                                                    .child("Native Speed"),
                                            )
                                            .child(
                                                div()
                                                    .px(px(12.0))
                                                    .py(px(6.0))
                                                    .rounded(px(12.0))
                                                    .bg(c(0xFFB4A0, 0.22))
                                                    .text_size(px(12.0))
                                                    .text_color(c(0xFFE6DC, 1.0))
                                                    .child("Low RAM"),
                                            ),
                                    )
                                    .child(
                                        div().w(px(300.0)).child(
                                            material_button("launch-rust", ButtonVariant::Filled)
                                                .child("Launch Rust Engine")
                                                .on_click(cx.listener(|_, _, _, _cx| {
                                                    tracing::info!("Rust Engine selected");
                                                })),
                                        ),
                                    ),
                            ),
                    )
                    // RIGHT: Java
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .relative()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap(px(18.0))
                                    .p(px(28.0))
                                    .w(px(420.0))
                                    .bg(c(0x142850, 0.55 + 0.1 * illum_java))
                                    .rounded(px(28.0))
                                    .border_1()
                                    .border_color(c(0x82B4FF, 0.4))
                                    .mt(px(-slide_in))
                                    .hover(|s| s.bg(c(0x1C376E, 0.7)))
                                    .child(engine_icon(Engine::Java, 132.0))
                                    .child(
                                        div()
                                            .text_size(px(32.0))
                                            .text_color(c(0xFAFAFA, 1.0))
                                            .child("Java Engine"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(14.0))
                                            .text_color(c(0xCDE1F0, 0.92))
                                            .text_center()
                                            .child("Official Minecraft: Java Edition runtime. Full compatibility with vanilla, Fabric, Forge, and mods."),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .gap(px(8.0))
                                            .child(
                                                div()
                                                    .px(px(12.0))
                                                    .py(px(6.0))
                                                    .rounded(px(12.0))
                                                    .bg(c(0xA0C8FF, 0.22))
                                                    .text_size(px(12.0))
                                                    .text_color(c(0xDCEBFF, 1.0))
                                                    .child("Full Mod Support"),
                                            )
                                            .child(
                                                div()
                                                    .px(px(12.0))
                                                    .py(px(6.0))
                                                    .rounded(px(12.0))
                                                    .bg(c(0xA0C8FF, 0.22))
                                                    .text_size(px(12.0))
                                                    .text_color(c(0xDCEBFF, 1.0))
                                                    .child("Vanilla Parity"),
                                            ),
                                    )
                                    .child(
                                        div().w(px(300.0)).child(
                                            material_button("launch-java", ButtonVariant::Filled)
                                                .child("Launch Java Engine")
                                                .on_click(cx.listener(|_, _, _, _cx| {
                                                    tracing::info!("Java Engine selected");
                                                })),
                                        ),
                                    ),
                            ),
                    ),
            )
    }
}
