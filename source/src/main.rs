//! dayz-horizon-m3 — Material 3 Expressive launcher for Horizon.
//!
//! Independent implementation. Contains no code from the Horizon project.
//!
//! Copyright (C) <year>  <Your Name>
//!
//! This program is free software: you can redistribute it and/or modify
//! it under the terms of the GNU General Public License as published by
//! the Free Software Foundation, either version 3 of the License, or
//! (at your option) any later version.
//!
//! This program is distributed in the hope that it will be useful,
//! but WITHOUT ANY WARRANTY; without even the implied warranty of
//! MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
//! GNU General Public License for more details.
//!
//! You should have received a copy of the GNU General Public License
//! along with this program.  If not, see <https://www.gnu.org/licenses/>.

mod app;
mod assets;
mod auth;
mod data;
mod deps;
mod launcher;
mod ui;

use anyhow::Result;

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    tracing::info!("Starting dayz-horizon-m3 v{}", env!("CARGO_PKG_VERSION"));

    app::run()
}
