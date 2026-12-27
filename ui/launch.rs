#![windows_subsystem = "windows"]
// Self-contained edition. No localhost server or network dependency.
use std::{fs, io, process::Command};
fn main() -> io::Result<()> {
    let root = std::env::temp_dir().join(format!(
        "Op125-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root)?;
    let page = root.join("Beethoven.html");
    fs::write(&page, include_bytes!("../Beethoven.html"))?;
    for var in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Some(dir) = std::env::var_os(var) {
            let edge = std::path::PathBuf::from(dir).join(r"Microsoft\Edge\Application\msedge.exe");
            if edge.exists() {
                let file = page
                    .to_string_lossy()
                    .replace('\\', "/")
                    .replace(' ', "%20")
                    .replace('#', "%23");
                if Command::new(edge)
                    .arg(format!("--app=file:///{file}"))
                    .arg("--window-size=1210,900")
                    .spawn()
                    .is_ok()
                {
                    return Ok(());
                }
            }
        }
    }
    Command::new("explorer.exe").arg(page).spawn()?;
    Ok(())
}
