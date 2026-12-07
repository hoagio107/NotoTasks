use gpui::{AppContext as _, Context, Entity, Window};
use gpui_component::input::InputState;
use notoplus_domain::i18n::DesktopStrings;
use notoplus_domain::models::{BacklinkRef, DiaryEntry, FolderNode, NoteDocument};

#[expect(
    clippy::struct_excessive_bools,
    reason = "Notes UI tracks orthogonal filter, inspector visibility, move popover, and slash preview flags"
)]
pub(crate) struct NotesUiState {
    pub(crate) all_notes: Vec<NoteDocument>,
    pub(crate) trashed_notes: Vec<NoteDocument>,
    pub(crate) templates: Vec<NoteDocument>,
    pub(crate) workspace_tree: Vec<FolderNode>,
    pub(crate) selected_folder: Option<String>,
    pub(crate) selected_tag: Option<String>,
    pub(crate) only_favorites: bool,
    pub(crate) show_move_menu: bool,
    pub(crate) pending_purge_rel_path: Option<String>,
    pub(crate) active_rel_path: Option<String>,
    pub(crate) incoming_backlinks: Vec<BacklinkRef>,
    pub(crate) show_inspector: bool,
    pub(crate) preserve_slash_once: bool,
    pub(crate) note_title_input: Entity<InputState>,
    pub(crate) new_folder_input: Entity<InputState>,
    pub(crate) pending_title_sync: Option<String>,
}

impl NotesUiState {
    pub(crate) fn new(
        window: &mut Window,
        cx: &mut Context<crate::shell::NotoShell>,
        strings: &DesktopStrings,
    ) -> Self {
        let note_title_input = cx.new(|c| InputState::new(window, c).placeholder("Note title..."));
        let new_folder_input = cx
            .new(|c| InputState::new(window, c).placeholder(strings.notes_new_folder_placeholder));
        Self {
            all_notes: Vec::new(),
            trashed_notes: Vec::new(),
            templates: Vec::new(),
            workspace_tree: Vec::new(),
            selected_folder: None,
            selected_tag: None,
            only_favorites: false,
            show_move_menu: false,
            pending_purge_rel_path: None,
            active_rel_path: None,
            incoming_backlinks: Vec::new(),
            show_inspector: true,
            preserve_slash_once: false,
            note_title_input,
            new_folder_input,
            pending_title_sync: None,
        }
    }

    pub(crate) fn refresh_placeholders(
        &self,
        strings: &DesktopStrings,
        window: &mut Window,
        cx: &mut Context<crate::shell::NotoShell>,
    ) {
        self.new_folder_input.update(cx, |state, c| {
            state.set_placeholder(strings.notes_new_folder_placeholder, window, c);
        });
    }

    #[must_use]
    pub(crate) fn active_note(&self) -> Option<&NoteDocument> {
        let rel = self.active_rel_path.as_deref()?;
        self.all_notes.iter().find(|n| n.meta.rel_path == rel)
    }
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Diary lock UI tracks orthogonal configured/unlocked/form-open/preview flags"
)]
pub(crate) struct DiaryUiState {
    pub(crate) is_pin_configured: bool,
    pub(crate) is_unlocked: bool,
    pub(crate) show_set_pin_form: bool,
    pub(crate) pin_error: Option<String>,
    pub(crate) entries: Vec<DiaryEntry>,
    pub(crate) active_entry_id: Option<String>,
    pub(crate) pending_delete_id: Option<String>,
    pub(crate) selected_emotion: String,
    pub(crate) selected_weather: Option<String>,
    pub(crate) pin_input: Entity<InputState>,
    pub(crate) title_input: Entity<InputState>,
    pub(crate) location_input: Entity<InputState>,
    pub(crate) pending_fields_sync: Option<(String, String)>,
    pub(crate) force_locked_preview: bool,
}

impl DiaryUiState {
    pub(crate) fn new(
        window: &mut Window,
        cx: &mut Context<crate::shell::NotoShell>,
        strings: &DesktopStrings,
        force_locked_preview: bool,
    ) -> Self {
        let pin_input = cx.new(|c| {
            InputState::new(window, c)
                .placeholder(strings.diary_pin_placeholder)
                .masked(true)
        });
        let title_input = cx.new(|c| InputState::new(window, c).placeholder("Diary title..."));
        let location_input =
            cx.new(|c| InputState::new(window, c).placeholder(strings.diary_location_label));
        Self {
            is_pin_configured: false,
            is_unlocked: !force_locked_preview,
            show_set_pin_form: false,
            pin_error: None,
            entries: Vec::new(),
            active_entry_id: None,
            pending_delete_id: None,
            selected_emotion: "happy".to_string(),
            selected_weather: Some("sunny".to_string()),
            pin_input,
            title_input,
            location_input,
            pending_fields_sync: None,
            force_locked_preview,
        }
    }

    pub(crate) fn refresh_placeholders(
        &self,
        strings: &DesktopStrings,
        window: &mut Window,
        cx: &mut Context<crate::shell::NotoShell>,
    ) {
        self.pin_input.update(cx, |state, c| {
            state.set_placeholder(strings.diary_pin_placeholder, window, c);
        });
        self.location_input.update(cx, |state, c| {
            state.set_placeholder(strings.diary_location_label, window, c);
        });
    }

    #[must_use]
    pub(crate) fn active_entry(&self) -> Option<&DiaryEntry> {
        let id = self.active_entry_id.as_deref()?;
        self.entries.iter().find(|e| e.id == id)
    }
}
