use iced::widget::{
    button, column, container, pick_list, row, scrollable, text, text_editor, text_input,
};
use iced::{Element, Fill};

use super::widgets::rating_picker;
use crate::constants::TITLE_FONT;
use crate::game::{Platform, Status, Store};
use crate::message::{AppState, FieldEdit, Message};
// ======== CREATE PAGE ========
/// The Create page
pub fn create_page(state: &AppState) -> Element<'_, Message> {
    scrollable(
        container(
            column![
                text("Create an entry:").font(TITLE_FONT).size(36),
                row![
                    text_input("Title (required)", &state.draft.title)
                        .on_input(|t| Message::EditDraft(FieldEdit::Title(t))),
                    text_input("Year (e.g. '2020')", &state.draft.year)
                        .on_input(|t| Message::EditDraft(FieldEdit::Year(t))),
                ]
                .spacing(6),
                row![
                    text_input("Date started (YYYY-MM-DD)", &state.draft.date_started)
                        .id("date_started")
                        .on_input(|t| Message::EditDraft(FieldEdit::DateStarted(t))),
                    text_input("Date finished (YYYY-MM-DD)", &state.draft.date_finished)
                        .id("date_finished")
                        .on_input(|t| Message::EditDraft(FieldEdit::DateFinished(t))),
                ]
                .spacing(6),
                row![
                    pick_list(&Status::ALL[..], Some(state.draft.status), |s| {
                        Message::EditDraft(FieldEdit::Status(s))
                    })
                    .width(Fill),
                    rating_picker(state.draft.rating, |r| Message::EditDraft(
                        FieldEdit::Rating(r)
                    )),
                    pick_list(&Platform::ALL[..], Some(state.draft.platform), |p| {
                        Message::EditDraft(FieldEdit::Platform(p))
                    })
                    .width(Fill),
                    pick_list(&Store::ALL[..], Some(state.draft.store), |s| {
                        Message::EditDraft(FieldEdit::Store(s))
                    })
                    .width(Fill),
                ]
                .spacing(6),
                text_editor(&state.draft.notes)
                    .min_height(150)
                    .max_height(300)
                    .on_action(|t| Message::EditDraft(FieldEdit::Notes(t))),
                create_button(state),
            ]
            .max_width(600)
            .spacing(12),
        )
        .center_x(Fill),
    )
    .into()
}

/// Handles the create button and its errors
fn create_button(state: &AppState) -> Element<'_, Message> {
    let create_button = button(text("Create"));

    column![
        if state.draft.title.trim().is_empty() {
            create_button
        } else {
            create_button.on_press(Message::CreateEntry)
        },
        state
            .create_error
            .as_ref()
            .map(|err| text(err).style(text::danger)),
    ]
    .spacing(4)
    .into()
}