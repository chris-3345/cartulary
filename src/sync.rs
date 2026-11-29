// Keeps the secondary folder's library in sync with the main one

use crate::merge::merge;
use crate::message::AppState;
use crate::storage::{load_library, save_entries, save_library, secondary_library_path};
/// Merges secondary library into the main one & saves the result to both places (does nothing if secondary folder isn't set)
pub fn sync_secondary(state: &mut AppState) -> Result<(), String> {
    let Some(folder) = state.settings.secondary_folder.clone() else {
        return Ok(()); // no secondary folder
    };

    // Don't try to recreate a folder that's missing (for example an unplugged drive)
    if !folder.is_dir() {
        return Err(format!(
            "The secondary folder ({}) isn't available so it wasn't synced (main library still saved)",
            folder.display()
        ));
    }

    let path = secondary_library_path(&folder);

    // Load secondary library
    let secondary =
        load_library(&path).map_err(|e| format!("Couldn't read {}: {e}", path.display()))?;

    // Load main & merge
    let main = (
        std::mem::take(&mut state.games),
        std::mem::take(&mut state.deleted),
    );

    let (games, deleted) = merge(main, secondary);
    state.games = games;
    state.deleted = deleted;

    // Save to main & secondary libraries
    save_entries(&state.games, &state.deleted)
        .map_err(|e| format!("Couldn't save your library: {e}"))?;
    save_library(&path, &state.games, &state.deleted)
        .map_err(|e| format!("Couldn't save to {}: {e}", path.display()))?;

    Ok(())
}
