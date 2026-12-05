//! Recoil recompiled to native code with recomp_kit.
//!
//! ```text
//! rustcoil [path to the EXE]     the game (default: game_files next to the program)
//! rustcoil <CD image>            the same, installed from the image first when needed
//! ```

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    win32::run(&rustcoil::GAME)
}
