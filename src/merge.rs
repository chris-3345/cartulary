// Merges two copies of the library into one.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::game::{GameEntry, Tombstone};

// Whole library (games and tombstones)
pub type Library = (Vec<GameEntry>, Vec<Tombstone>);

// Combines 2 libraries
// Deletions stay unless the game was edited after it was deleted
pub fn merge(a: Library, b: Library) -> Library {
    let (a_games, a_deleted) = a;
    let (b_games, b_deleted) = b;

    // Merge tombstones
    let mut deleted_at: HashMap<Uuid, DateTime<Utc>> = HashMap::new();
    for t in a_deleted.into_iter().chain(b_deleted) {
        let entry = deleted_at.entry(t.id).or_insert(t.deleted_at);
        if t.deleted_at > *entry {
            *entry = t.deleted_at;
        }
    }

    // Merge games (one copy per game; keep whichever was edited most recently)
    let mut games: HashMap<Uuid, GameEntry> = HashMap::new();
    for game in a_games.into_iter().chain(b_games) {
        match games.get(&game.id) {
            Some(existing) if existing.updated_at >= game.updated_at => {} // keep existing
            _ => {
                games.insert(game.id, game);
            }
        }
    }

    // Remove games whose tombstone is as new or is newer than its last edit
    games.retain(|id, game| match deleted_at.get(id) {
        Some(when) => game.updated_at > *when,
        None => true,
    });

    // Clean up for saving
    let mut games: Vec<GameEntry> = games.into_values().collect();
    games.sort_by_key(|g| g.id);

    let mut deleted: Vec<Tombstone> = deleted_at
        .into_iter()
        .map(|(id, deleted_at)| Tombstone { id, deleted_at })
        .collect();
    deleted.sort_by_key(|t| t.id);

    (games, deleted)
}
