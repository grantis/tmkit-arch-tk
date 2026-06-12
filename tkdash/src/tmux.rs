use anyhow::Result;
use std::process::Command;

/// Switch to a named tmux window, or launch the given fallback command if not
/// inside a tmux session.
pub fn switch_window(window: &str, fallback_cmd: &str) {
    if std::env::var("TMUX").is_ok() {
        let _ = Command::new("tmux")
            .args(["select-window", "-t", &format!("main:{}", window)])
            .status();
    } else {
        // Not in tmux — try to launch the app in a new terminal process.
        // We exec so the current process is replaced; the user returns to
        // tkdash when they quit the launched app.
        let parts: Vec<&str> = fallback_cmd.split_whitespace().collect();
        if let Some((cmd, args)) = parts.split_first() {
            let _ = Command::new(cmd).args(args).status();
        }
    }
}
