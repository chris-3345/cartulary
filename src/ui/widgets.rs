use iced::widget::{button, pick_list, row, text};
use iced::{Element, Fill};

use crate::game::Rating;
use crate::message::Message;

// ======== SHARED HELPER FUNCTIONS ========
/// Rating `pick_list` with a ✕ button to clear it back to "no rating".
pub(super) fn rating_picker<'a>(
    current: Option<Rating>,
    on_change: impl Fn(Option<Rating>) -> Message + 'a,
) -> Element<'a, Message> {
    let clear_msg = on_change(None);

    let clear = button(text("✕")).style(button::secondary);
    let clear = if current.is_some() {
        clear.on_press(clear_msg)
    } else {
        clear
    };

    row![
        pick_list(&Rating::ALL[..], current, move |r| on_change(Some(r)))
            .width(Fill)
            .placeholder("Rating"),
        clear,
    ]
    .spacing(4)
    .width(Fill)
    .into()
}