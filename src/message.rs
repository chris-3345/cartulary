use chrono::NaiveDate;
use iced::Task;
use iced::widget::{operation, text_editor};
use std::path::PathBuf;
use uuid::Uuid;

use crate::game::Tombstone;
use crate::{GameEntry, Platform, Rating, Status, Store, storage::Settings};

pub struct AppState {
    pub games: Vec<GameEntry>,
    pub deleted: Vec<Tombstone>,
    pub page: Page,
    pub credits: text_editor::Content,
    pub draft: EntryDraft,
    pub create_error: Option<String>,
    pub edit_draft: EntryDraft,
    pub edit_error: Option<String>,
    pub settings: Settings,
    pub theme: iced::Theme,
}

#[derive(Debug, Clone)]
pub enum Message {
    OpenDetails(Uuid),
    OpenLibrary,
    OpenCreate,
    OpenCredits,
    OpenSettings,
    EditDetail(FieldEdit),
    SaveEdit(Uuid),
    RevertEdit(Uuid),
    EditDraft(FieldEdit),
    CreditsAction(text_editor::Action),
    CreateEntry,
    DeleteEntry(Uuid),
    ConfirmDelete(Uuid),
    ThemeChanged(iced::Theme),

    // It's called a "secondary" folder instead of a cloud sync folder
    // because it could be used for more than just cloud sync
    PickSecondaryFolder,
    SecondaryFolderPicked(Option<PathBuf>),

    // INTENTIONALLY NO-OP
    // For things that need to look active but are
    // just status indicators
    Unused,
}

#[derive(Debug, Clone)]
pub enum FieldEdit {
    Title(String),
    Platform(Platform),
    Store(Store),
    Rating(Option<Rating>),
    Year(String),
    DateStarted(String),
    DateFinished(String),
    Notes(text_editor::Action),
    Status(Status),
}

#[derive(Debug, Clone, Default)]
pub struct EntryDraft {
    // Rating, Store, Platform, and Status are dropdowns.
    pub title: String,
    pub platform: Platform,
    pub store: Store,
    pub rating: Option<Rating>,
    // Typed fields are Strings
    // Otherwise they wouldn't convert well halfway through typing
    pub year: String,
    pub date_started: String,
    pub date_finished: String,
    pub notes: text_editor::Content,
    pub status: Status,
}

impl EntryDraft {
    pub fn to_entry(&self) -> Result<GameEntry, String> {
        let id = Uuid::now_v7();
        let title = self.title.trim().to_string();
        let status = self.status;
        let rating = self.rating;
        let platform = self.platform;
        let store = self.store;

        let year = if self.year.is_empty() {
            None
        } else {
            let parsed = self
                .year
                .parse::<u16>()
                .map_err(|_| "Year is somehow not a number".to_string())?;
            Some(parsed)
        };

        let date_started = if self.date_started.is_empty() {
            None
        } else {
            let parsed = NaiveDate::parse_from_str(&self.date_started, "%Y-%m-%d")
                .map_err(|_| "Date started is not a real date".to_string())?;
            Some(parsed)
        };

        let date_finished = if self.date_finished.is_empty() {
            None
        } else {
            let parsed = NaiveDate::parse_from_str(&self.date_finished, "%Y-%m-%d")
                .map_err(|_| "Date finished is not a real date".to_string())?;
            Some(parsed)
        };

        let notes = self.notes.text();

        Ok(GameEntry {
            id,
            title,
            platform,
            store,
            rating,
            year,
            date_started,
            date_finished,
            notes,
            status,
            updated_at: chrono::Utc::now(),
        })
    }

    pub fn from_entry(game: &GameEntry) -> EntryDraft {
        EntryDraft {
            title: game.title.clone(),
            platform: game.platform,
            store: game.store,
            status: game.status,
            rating: game.rating,
            year: game.year.map(|y| y.to_string()).unwrap_or_default(),
            date_started: game.date_started.map(|d| d.to_string()).unwrap_or_default(),
            date_finished: game
                .date_finished
                .map(|d| d.to_string())
                .unwrap_or_default(),
            notes: text_editor::Content::with_text(&game.notes),
        }
    }

    pub fn apply(&mut self, field_edit: FieldEdit) -> Task<Message> {
        match field_edit {
            FieldEdit::Title(new_title) => {
                self.title = new_title;
                Task::none()
            }
            FieldEdit::Year(new_year) => {
                // If it's not a number then ignore the message
                if new_year.chars().all(|c| c.is_ascii_digit()) && new_year.len() <= 4 {
                    self.year = new_year;
                }
                Task::none()
            }
            FieldEdit::Status(new_status) => {
                self.status = new_status;
                Task::none()
            }
            FieldEdit::Rating(new_rating) => {
                self.rating = new_rating;
                Task::none()
            }
            FieldEdit::Platform(new_platform) => {
                self.platform = new_platform;
                Task::none()
            }
            FieldEdit::Store(new_store) => {
                self.store = new_store;
                Task::none()
            }
            FieldEdit::DateStarted(new_date) => {
                self.date_started = format_date_input(&new_date);
                operation::move_cursor_to_end("date_started")
            }
            FieldEdit::DateFinished(new_date) => {
                self.date_finished = format_date_input(&new_date);
                operation::move_cursor_to_end("date_finished")
            }
            FieldEdit::Notes(action) => {
                self.notes.perform(action);
                Task::none()
            }
        }
    }
}

fn format_date_input(raw: &str) -> String {
    let digits: String = raw.chars().filter(char::is_ascii_digit).take(8).collect();

    let mut formatted = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i == 4 || i == 6 {
            formatted.push('-');
        }
        formatted.push(c);
    }

    formatted
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Page {
    Library,
    Create,
    Detail(Uuid),
    Credits,
    Settings,
}
