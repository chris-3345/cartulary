use iced::widget::{button, column, container, row, space, svg, text};
use iced::{Element, Fill, padding};

use crate::constants::{ICON_FONT, WORDMARK_FOR_DARK, WORDMARK_FOR_LIGHT};
use crate::message::{AppState, Message, Page};

// ======== SIDEBAR ========
/// Builds the sidebar
pub fn sidebar(state: &AppState) -> Element<'_, Message> {
    let wordmark = if state.theme.extended_palette().is_dark {
        WORDMARK_FOR_DARK
    } else {
        WORDMARK_FOR_LIGHT
    };
    let page = state.page;

    let detail_button: Element<'_, Message> = if matches!(page, Page::Detail(_)) {
        nav_button('\u{e4f0}', "Details", true, Message::Unused)
    } else {
        space().into()
    };

    container(
        column![
            container(svg(svg::Handle::from_memory(wordmark)).width(175))
                .center_x(Fill)
                .padding(padding::bottom(10).top(5)),
            nav_button(
                '\u{e0e9}',
                "Library",
                page == Page::Library,
                Message::OpenLibrary
            ),
            nav_button(
                '\u{e173}',
                "New Entry",
                page == Page::Create,
                Message::OpenCreate
            ),
            detail_button,
            space::vertical(),
            nav_button(
                '\u{e154}',
                "Settings",
                page == Page::Settings,
                Message::OpenSettings,
            ),
        ]
        .spacing(15)
        .height(Fill),
    )
    .height(Fill)
    .padding(padding::right(15).left(10).bottom(10).top(10))
    .width(200)
    .style(|theme: &iced::Theme| {
        let bg = theme.extended_palette().background.base.color;
        container::Style {
            background: Some(
                iced::Color {
                    r: bg.r * 0.8,
                    g: bg.g * 0.8,
                    b: bg.b * 0.8,
                    ..bg
                }
                .into(),
            ),
            ..Default::default()
        }
    })
    .into()
}

/// Sidebar nav button; uses the primary style when `active`, otherwise a muted one.
fn nav_button(icon: char, label: &str, active: bool, msg: Message) -> Element<'_, Message> {
    button(row![text(icon).font(ICON_FONT), text(label)].spacing(8))
        .width(Fill)
        .style(if active {
            button::primary
        } else {
            button::secondary
        })
        .on_press(msg)
        .into()
}