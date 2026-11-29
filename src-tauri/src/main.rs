// Release builds run without a console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Claude Code runs `limvo.exe --statusline` for its status line: print the
    // saved line and exit, without starting the app.
    if std::env::args().nth(1).as_deref() == Some(limvo_lib::STATUSLINE_FLAG) {
        std::process::exit(limvo_lib::statusline_main());
    }
    limvo_lib::run();
}
