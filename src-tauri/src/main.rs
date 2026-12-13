// Release builds run without a console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Claude Code runs `limvo.exe --statusline` for its status line: print the
    // saved line and exit, without starting the app.
    match std::env::args().nth(1).as_deref() {
        Some(flag) if flag == limvo_lib::STATUSLINE_FLAG => {
            std::process::exit(limvo_lib::statusline_main());
        }
        // Scripts and other programs ask for the saved readings the same way.
        Some(flag) if flag == limvo_lib::STATUS_FLAG => {
            std::process::exit(limvo_lib::status_main());
        }
        _ => {}
    }
    limvo_lib::run();
}
