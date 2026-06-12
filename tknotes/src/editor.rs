use anyhow::Result;
use std::path::Path;
use std::process::Command;

/// Launch the user's $EDITOR on the given file.
/// Blocks until the editor exits, then returns.
pub fn open_in_editor(path: &Path) -> Result<()> {
    let editor = std::env::var("EDITOR")
        .or_else(|_| std::env::var("VISUAL"))
        .unwrap_or_else(|_| "nano".to_string());

    let status = Command::new(&editor)
        .arg(path)
        .status()
        .map_err(|e| anyhow::anyhow!("Failed to launch editor '{}': {}", editor, e))?;

    if !status.success() {
        // Non-zero exit from editor is not fatal — user may have quit intentionally
    }

    Ok(())
}
