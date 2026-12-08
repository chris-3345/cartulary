use iced::widget::{column, container, mouse_area, row, scrollable, space, text};
use iced::{Element, mouse};

use crate::constants::TITLE_FONT;
use crate::game::GameEntry;
use crate::message::{AppState, Message};
pub fn library_page(state: &AppState) -> Element<'_, Message> {
    let cards = state.games.iter().map(game_card);

    scrollable(
        row(cards).spacing(12).wrap(), // Make the cards a grid instead of a long row
    )
        .into()
}

// ======== GAME CARD ========
/// Builds a game card UI element from a `GameEntry` struct
fn game_card(game: &GameEntry) -> Element<'_, Message> {
    // Prepare the text first, then build the UI.
    let title = if let Some(y) = game.year {
        format!("{} ({})", game.title, y)
    } else {
        game.title.clone()
    };

    // Empty string when unrated: on a card, missing info just isn't shown.
    let rating = if let Some(r) = game.rating {
        format!("{r}")
    } else {
        String::new()
    };

    let card = container(
        column![
            text(title).size(20).font(TITLE_FONT),
            // Muted secondary text for the meta line.
            text(format!("{} · {}", game.platform, game.store))
                .size(14)
                .style(text::secondary),
            // Bottom line: status on the left, rating pushed to the right.
            // space::horizontal() is an invisible spacer that fills all leftover width.
            row![
                text(game.status.to_string()),
                space::horizontal(),
                text(rating),
            ],
        ]
        .spacing(6),
    )
    .padding(12)
    .width(220)
    .style(container::rounded_box);

    // Wrap the whole card so clicking anywhere on it opens the detail page.
    mouse_area(card)
        .on_press(Message::OpenDetails(game.id))
        .interaction(mouse::Interaction::Pointer)
        .into()
}