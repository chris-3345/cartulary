use iced::widget::{
    button, column, container, pick_list, row, scrollable, space, text, text_editor, text_input,
};
use iced::{Element, Fill};

use super::widgets::rating_picker;
use crate::constants::TITLE_FONT;
use crate::game::{Platform, Status, Store};
use crate::message::{AppState, FieldEdit, Message};

// ======== EDIT PAGE ========
/// Helper function for the edit page's buttons (save/revert/delete + save error)
fn edit_buttons(state: &AppState, id: uuid::Uuid) -> Element<'_, Message> {
    let save = button(text("Save"));
    let save = if state.edit_draft.title.trim().is_empty() {
        save
    } else {
        save.on_press(Message::SaveEdit(id))
    };

    column![
        row![
            save,
            button(text("Revert"))
                .style(button::secondary)
                .on_press(Message::RevertEdit(id)),
            space::horizontal(),
            button(text("Delete"))
                .style(button::danger)
                .on_press(Message::DeleteEntry(id)),
        ]
        .spacing(8),
        state
            .edit_error
            .as_ref()
            .map(|err| text(err).style(text::danger)),
    ]
    .spacing(4)
    .into()
}

/// Edit page builder
pub fn edit_page(state: &AppState, id: uuid::Uuid) -> Element<'_, Message> {
    let Some(game) = state.games.iter().find(|g| g.id == id) else {
        return text("Game not found").into();
    };
    let draft = &state.edit_draft;

    scrollable(
        container(
            column![
                // Heading uses the saved title so it doesn't change while typing
                text(&game.title).font(TITLE_FONT).size(44),
                row![
                    text_input("Title (required)", &draft.title)
                        .on_input(|t| Message::EditDetail(FieldEdit::Title(t))),
                    text_input("Year (e.g. '2020')", &draft.year)
                        .on_input(|t| Message::EditDetail(FieldEdit::Year(t))),
                ]
                .spacing(6),
                row![
                    text_input("Date started (YYYY-MM-DD)", &draft.date_started)
                        .id("date_started")
                        .on_input(|t| Message::EditDetail(FieldEdit::DateStarted(t))),
                    text_input("Date finished (YYYY-MM-DD)", &draft.date_finished)
                        .id("date_finished")
                        .on_input(|t| Message::EditDetail(FieldEdit::DateFinished(t))),
                ]
                .spacing(6),
                row![
                    pick_list(&Status::ALL[..], Some(draft.status), |s| {
                        Message::EditDetail(FieldEdit::Status(s))
                    })
                    .width(Fill),
                    rating_picker(draft.rating, |r| Message::EditDetail(
                        FieldEdit::Rating(r)
                    )),
                    pick_list(&Platform::ALL[..], Some(draft.platform), |p| {
                        Message::EditDetail(FieldEdit::Platform(p))
                    })
                    .width(Fill),
                    pick_list(&Store::ALL[..], Some(draft.store), |s| {
                        Message::EditDetail(FieldEdit::Store(s))
                    })
                    .width(Fill),
                ]
                .spacing(6),
                text_editor(&draft.notes)
                    .min_height(150)
                    .max_height(300)
                    .on_action(|t| Message::EditDetail(FieldEdit::Notes(t))),
                edit_buttons(state, id),
            ]
            .max_width(600)
            .spacing(12),
        )
        .center_x(Fill),
    )
    .into()
}