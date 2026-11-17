/*
 * Copyright (c) 2026 Tim-Ruoff / PipeLink Contributors.
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

mod cli;
mod daemon;
#[cfg(feature = "gui")]
mod tray;

fn main() {
    cli::run();
}
