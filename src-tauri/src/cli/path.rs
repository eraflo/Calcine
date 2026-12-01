//! `calcine-cli path`: put calcine-cli on the account's PATH (Windows).

/// Put the folder holding `calcine-cli` on the user's `PATH`, or take it off.
#[cfg(windows)]
pub(super) fn path(action: &str) -> Result<(), String> {
    const NAME: &str = "Path";
    let exe = std::env::current_exe().map_err(|err| err.to_string())?;
    let dir = exe
        .parent()
        .ok_or("can't tell where calcine-cli is")?
        .display()
        .to_string();
    match action {
        "add" => {
            if crate::user_path::add(NAME, &dir)? {
                println!("Added {dir} to your PATH. New terminals will find calcine-cli.");
            } else {
                println!("{dir} is already on your PATH.");
            }
        }
        "remove" => {
            if crate::user_path::remove(NAME, &dir)? {
                println!("Removed {dir} from your PATH.");
            } else {
                println!("{dir} wasn't on your PATH.");
            }
        }
        "status" => {
            if crate::user_path::is_added(NAME, &dir)? {
                println!("{dir} is on your PATH.");
            } else {
                println!("{dir} isn't on your PATH. Add it with: calcine-cli path add");
            }
        }
        other => return Err(format!("unknown action {other}: add, remove or status")),
    }
    Ok(())
}

/// The Linux package installs calcine-cli in `/usr/bin`: nothing to do.
#[cfg(not(windows))]
pub(super) fn path(action: &str) -> Result<(), String> {
    match action {
        "add" | "remove" | "status" => {
            println!("The Calcine package installs calcine-cli in /usr/bin, already on your PATH.");
            Ok(())
        }
        other => Err(format!("unknown action {other}: add, remove or status")),
    }
}
