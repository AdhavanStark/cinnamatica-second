//! Runs the bundled converter on the library worker, away from the rendering thread.

use std::{path::Path, process::Command};

/// Opens a picker, converts the chosen schematics and waits for the atomic library publication.
pub(super) fn import(mods: &Path) -> Result<bool, String> {
    let helper = std::env::var_os("CINNABAR_SCHEMATICA_IMPORTER")
        .ok_or("Start Cinnamatica from its launcher or start script to import schematics.")?;
    let mut command = Command::new(helper);
    // Android's helper cannot show UI, so the host's document picker chooses the files.
    #[cfg(target_os = "android")]
    let _picked = {
        use crate::desktop::picker::{self, Filter};
        let picked = picker::pick_files(&Filter {
            title: "Import schematics",
            name: "Schematics",
            extensions: &["litematic", "schem", "schematic", "mcstructure"],
            unavailable_hint: "",
            max_bytes: None,
        })?;
        if picked.is_empty() {
            return Ok(false);
        }
        command.arg("append-library").arg(mods);
        command.args(picked.iter().map(|file| file.as_ref()));
        // Keeps the private copies alive until the importer has read them.
        picked
    };
    #[cfg(not(target_os = "android"))]
    command.arg("import-dialog").arg(mods);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let result = command
        .output()
        .map_err(|error| format!("Could not start the schematic importer: {error}"))?;
    if !result.status.success() {
        return Err(format!(
            "Schematic import failed. {}",
            String::from_utf8_lossy(&result.stderr).trim()
        ));
    }
    // `append-library` prints nothing; reaching here means it published the chosen files.
    Ok(cfg!(target_os = "android")
        || String::from_utf8_lossy(&result.stdout).contains("SCHEMATICA_IMPORTED"))
}
