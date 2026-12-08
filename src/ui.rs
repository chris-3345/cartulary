// Cartulary's UI (most of it moved to src/ui. This is now just the main page content.)cl
mod create;
mod detail;
mod library;
mod settings;
mod sidebar;
mod widgets;

pub use sidebar::sidebar;

use iced::widget::text_editor;
use iced::{Element, Fill, Font};

use crate::message::{AppState, Message, Page};


// ======== MAIN PAGE CONTENT ========
/// Builds the page content
pub fn page_content(state: &AppState) -> Element<'_, Message> {
    match state.page {
        Page::Library => {
            library::library_page(state)
        }
        Page::Create => create::create_page(state),
        Page::Detail(id) => detail::edit_page(state, id),
        Page::Credits => text_editor(&state.credits)
            .on_action(Message::CreditsAction)
            .font(Font::MONOSPACE)
            .size(12)
            .height(Fill)
            .into(),
        Page::Settings => settings::settings_page(state),
    }
}

