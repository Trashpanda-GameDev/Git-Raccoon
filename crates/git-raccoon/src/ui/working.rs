//! The right-hand pane when the working changes are selected: the staged
//! and unstaged files, and the commit message box.

use eframe::egui::{self, RichText, Stroke};
use egui_phosphor::regular as icon;
use git_raccoon_core::details::ChangedFile;
use git_raccoon_core::working::{Side, WorkingFile, WorkingStatus};

use crate::repo_view::CommitDraft;
use crate::theme;
use crate::ui::file_list;
use crate::ui::{details, widgets};

/// Summary lengths past these get an amber, then red, counter.
const SUMMARY_SOFT: usize = 50;
const SUMMARY_HARD: usize = 72;

/// The commit summary field, to focus it from a shortcut.
pub fn summary_id() -> egui::Id {
    egui::Id::new("commit-summary")
}

pub enum Action {
    Open(Side, String),
    /// Open a conflicted file for resolving.
    OpenConflict(String),
    Stage(String),
    Unstage(String),
    StageAll,
    UnstageAll,
    SetAmend(bool),
    Commit,
    /// Discard unstaged changes (after asking).
    Discard(Vec<String>),
    /// Open the stash dialog.
    Stash,
    /// Discard every change, staged or not (after asking).
    DiscardAll,
    /// Something done to several picked files (or a folder's) at once.
    Bulk(Bulk),
    /// Switch files between paths and folders.
    ToggleTree,
    Close,
    /// Commit as this profile from now on.
    UseProfile(usize),
    ManageProfiles,
}

/// Who commits: the profile in use, the others, and a warning when the
/// repository belongs to an account another profile has.
pub struct CommitAs<'a> {
    pub profiles: &'a [crate::profiles::Profile],
    pub active: usize,
    pub warning: Option<&'a crate::profiles::Warning>,
}

pub struct State<'a> {
    pub status: Option<&'a WorkingStatus>,
    pub loading: bool,
    /// A staging operation is running: file buttons are disabled.
    pub staging: bool,
    pub committing: bool,
    pub active: Option<(Side, &'a str)>,
    /// The conflicted file open for resolving.
    pub active_conflict: Option<&'a str>,
    pub draft: &'a mut CommitDraft,
    /// Files shown as a tree of folders.
    pub tree: bool,
    /// The files picked (to stage, discard, ignore or stash together).
    pub selection: &'a mut FileSelection,
    pub commit_as: Option<CommitAs<'a>>,
}

/// Files picked in one of the lists: a click picks one, Ctrl+click adds
/// or removes one, Shift+click picks a range.
#[derive(Debug, Default)]
pub struct FileSelection {
    pub side: Option<Side>,
    pub paths: Vec<String>,
    /// Where a Shift+click range starts.
    anchor: Option<String>,
}

impl FileSelection {
    /// Picks just `path`.
    pub fn only(&mut self, side: Side, path: &str) {
        self.side = Some(side);
        self.paths = vec![path.to_string()];
        self.anchor = Some(path.to_string());
    }

    /// A click on `path`, in a list shown in `order`. Returns whether it
    /// was a plain click (which also opens the file).
    pub fn click(&mut self, side: Side, path: &str, mods: egui::Modifiers, order: &[&str]) -> bool {
        if self.side != Some(side) {
            self.paths.clear();
            self.anchor = None;
        }
        self.side = Some(side);
        if mods.command {
            if let Some(i) = self.paths.iter().position(|p| p == path) {
                self.paths.remove(i);
            } else {
                self.paths.push(path.to_string());
            }
            self.anchor = Some(path.to_string());
            false
        } else if mods.shift
            && let Some(anchor) = &self.anchor
            && let (Some(a), Some(b)) = (
                order.iter().position(|p| p == anchor),
                order.iter().position(|p| *p == path),
            )
        {
            let (from, to) = if a <= b { (a, b) } else { (b, a) };
            self.paths = order[from..=to].iter().map(|p| (*p).to_string()).collect();
            false
        } else {
            self.only(side, path);
            true
        }
    }
}

/// What to do with several files at once.
pub enum Bulk {
    Stage(Vec<String>),
    Unstage(Vec<String>),
    /// Discard their changes (staged ones too, from the staged list).
    Discard(Side, Vec<String>),
    /// Add these patterns to the .gitignore.
    Ignore(Vec<String>),
    Stash(Vec<String>),
}

/// The right-click menu for `files` in a list (or in a folder of it).
fn bulk_menu(
    ui: &mut egui::Ui,
    side: Side,
    files: &[&WorkingFile],
    folder: Option<&str>,
) -> Option<Action> {
    if files.is_empty() {
        return None;
    }
    let paths: Vec<String> = files.iter().map(|f| f.path.clone()).collect();
    let what = match (folder, paths.as_slice()) {
        (Some(folder), _) => format!("{folder}/"),
        (None, [one]) => one.rsplit('/').next().unwrap_or(one).to_string(),
        (None, many) => format!("{} files", many.len()),
    };
    let untracked: Vec<String> = files
        .iter()
        .filter(|f| f.status == git_raccoon_core::details::FileStatus::Untracked)
        .map(|f| f.path.clone())
        .collect();
    let mut chosen = None;
    match (folder, files) {
        (Some(folder), _) => {
            widgets::reveal_item(ui, folder);
            ui.separator();
        }
        (None, [one]) if one.status == git_raccoon_core::details::FileStatus::Deleted => {
            widgets::reveal_item(ui, &one.path);
            ui.separator();
        }
        (None, [one]) => {
            widgets::file_items(ui, &one.path);
            ui.separator();
        }
        _ => {}
    }
    let mut item = |ui: &mut egui::Ui, glyph: &str, text: String, enabled: bool, bulk: Bulk| {
        if ui
            .add_enabled(enabled, egui::Button::new(format!("{glyph}  {text}")))
            .clicked()
        {
            chosen = Some(Action::Bulk(bulk));
        }
    };
    match side {
        Side::Unstaged => item(
            ui,
            icon::PLUS,
            format!("Stage {what}"),
            true,
            Bulk::Stage(paths.clone()),
        ),
        Side::Staged => item(
            ui,
            icon::MINUS,
            format!("Unstage {what}"),
            true,
            Bulk::Unstage(paths.clone()),
        ),
    }
    item(
        ui,
        icon::STACK,
        format!("Stash {what}…"),
        true,
        Bulk::Stash(paths.clone()),
    );
    // A folder of new files is ignored as a folder; otherwise the new files.
    let ignore = match folder {
        Some(folder) if untracked.len() == files.len() => vec![format!("{folder}/")],
        _ => untracked.clone(),
    };
    let ignore_what = match (folder, untracked.as_slice()) {
        (Some(_), _) if untracked.len() == files.len() => what.clone(),
        (_, [one]) => one.rsplit('/').next().unwrap_or(one).to_string(),
        (_, many) => format!("{} new files", many.len()),
    };
    item(
        ui,
        icon::EYE_SLASH,
        format!("Ignore {ignore_what}"),
        !ignore.is_empty(),
        Bulk::Ignore(ignore),
    );
    ui.separator();
    item(
        ui,
        icon::TRASH,
        format!("Discard changes to {what}…"),
        true,
        Bulk::Discard(side, paths),
    );
    chosen
}

pub fn show(ui: &mut egui::Ui, st: State<'_>) -> Option<Action> {
    let mut action = None;
    let State {
        status,
        loading,
        staging,
        committing,
        active,
        active_conflict,
        draft,
        tree,
        selection,
        commit_as,
    } = st;
    ui.horizontal(|ui| {
        ui.set_height(36.0);
        ui.label(widgets::section_label("Working changes"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::icon_button(ui, icon::X, "Close (Esc)").clicked() {
                action = Some(Action::Close);
            }
            let has_changes = status.is_some_and(|s| !s.is_clean());
            let conflicts = status.is_some_and(|s| !s.conflicted.is_empty());
            let changed = status.map_or(0, |s| {
                let mut paths: Vec<&str> = s
                    .staged
                    .iter()
                    .chain(&s.unstaged)
                    .map(|f| f.path.as_str())
                    .collect();
                paths.sort_unstable();
                paths.dedup();
                paths.len()
            });
            // The picked files', if there are any; otherwise everything.
            let picked: Vec<String> = match (status, selection.side) {
                (Some(s), Some(side)) => s
                    .files(side)
                    .iter()
                    .filter(|f| selection.paths.contains(&f.path))
                    .map(|f| f.path.clone())
                    .collect(),
                _ => Vec::new(),
            };
            // One picked file is just the open one: still discard all.
            let picked = if picked.len() > 1 { picked } else { Vec::new() };
            let n = picked.len();
            let (count, name) = if n == 0 {
                (changed, "Discard all changes".to_string())
            } else {
                let files = if n == 1 { "file" } else { "files" };
                (n, format!("Discard changes to the {n} picked {files}"))
            };
            if widgets::count_button(
                ui,
                icon::TRASH,
                count,
                &name,
                has_changes && !conflicts && !staging && !committing,
                true,
            )
            .clicked()
            {
                action = Some(match selection.side {
                    Some(side) if n > 0 => Action::Bulk(Bulk::Discard(side, picked)),
                    _ => Action::DiscardAll,
                });
            }
            if details::tree_toggle(ui, tree) {
                action = Some(Action::ToggleTree);
            }
            if loading || staging || committing {
                ui.spinner();
            }
        });
    });
    ui.painter().hline(
        ui.max_rect().x_range(),
        ui.cursor().top(),
        Stroke::new(1.0, theme::border()),
    );

    let Some(status) = status else {
        ui.add_space(8.0);
        ui.label(RichText::new("Loading…").color(theme::muted()));
        return action;
    };

    // The commit box sits at the bottom; the file lists fill the rest.
    let staged = status.staged.len();
    // Its height can be dragged (its top edge), within reason: room is left
    // for the file lists above it.
    let most = (ui.available_height() * 0.7).max(240.0);
    egui::Panel::bottom("commit-box")
        .resizable(true)
        .default_size(250.0)
        .size_range(200.0..=most)
        .frame(
            egui::Frame::new()
                .fill(theme::bg_raised())
                .inner_margin(egui::Margin::symmetric(0, 10)),
        )
        .show(ui, |ui| {
            let can_stash = !status.is_clean() && !staging && !committing;
            if let Some(a) =
                commit_box(ui, draft, staged, committing, can_stash, commit_as.as_ref())
            {
                action = Some(a);
            }
        });

    ui.add_space(8.0);
    if status.is_clean() {
        ui.label(RichText::new("No uncommitted changes.").color(theme::muted()));
        return action;
    }
    // Conflicts first, scrolling within a third of the height at most.
    egui::ScrollArea::vertical()
        .id_salt("conflicted")
        .max_height(ui.available_height() / 3.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            if !status.conflicted.is_empty() {
                ui.horizontal(|ui| {
                    ui.label(widgets::section_label("Conflicted files").color(theme::danger()));
                    ui.label(
                        RichText::new(status.conflicted.len().to_string())
                            .size(11.0)
                            .color(theme::muted()),
                    );
                });
                ui.spacing_mut().item_spacing.y = 0.0;
                for f in &status.conflicted {
                    let row = details::file_row(
                        ui,
                        &as_changed(f),
                        active_conflict == Some(f.path.as_str()),
                    );
                    if row.clicked() {
                        action = Some(Action::OpenConflict(f.path.clone()));
                    }
                    row.context_menu(|ui| widgets::file_items(ui, &f.path));
                }
                ui.add_space(14.0);
                ui.spacing_mut().item_spacing.y = 6.0;
            }
        });
    // Unstaged and staged files share the rest, like the sidebar's
    // sections: half each to start with, a line between them to drag
    // (double-click: half each again), each list scrolling on its own. A
    // folded list gives its room to the other.
    let folded_id = |side: Side| egui::Id::new(("list folded", side == Side::Staged));
    let folded = |side: Side| ui.data(|d| d.get_temp::<bool>(folded_id(side)).unwrap_or(false));
    let (unstaged_folded, staged_folded) = (folded(Side::Unstaged), folded(Side::Staged));
    let share_id = egui::Id::new("working-lists-share");
    let share = ui.data_mut(|d| d.get_persisted::<f32>(share_id).unwrap_or(0.5));
    // How tall a folded list's heading is (measured; a guess at first).
    let folded_height_id = egui::Id::new("working-list-folded-height");
    let folded_height = ui.data(|d| d.get_temp::<f32>(folded_height_id).unwrap_or(40.0));
    let both = !unstaged_folded && !staged_folded;
    let space = ui.available_height() - 2.0 * LIST_CHROME - if both { HANDLE } else { 0.0 };
    let space = space.max(2.0 * FILE_ROW);
    let unstaged = if both {
        (space * share).clamp(FILE_ROW, space - FILE_ROW)
    } else if staged_folded {
        space + LIST_CHROME - folded_height
    } else {
        0.0
    };
    for (side, folded) in [
        (Side::Unstaged, unstaged_folded),
        (Side::Staged, staged_folded),
    ] {
        // The staged list takes what's left, down to the commit box.
        let height = match side {
            Side::Unstaged => unstaged,
            Side::Staged => (ui.available_height() - LIST_CHROME).max(FILE_ROW),
        };
        let top = ui.cursor().top();
        let list = List {
            side,
            busy: staging,
            active,
            height,
            folded,
            tree,
        };
        match file_list(ui, status, &list, selection) {
            Some(ListAction::Fold) => {
                ui.data_mut(|d| d.insert_temp(folded_id(side), !folded));
            }
            Some(ListAction::Do(a)) => action = Some(a),
            None => {}
        }
        if folded {
            let h = ui.cursor().top() - top;
            ui.data_mut(|d| d.insert_temp(folded_height_id, h));
        }
        // The line between them, to drag.
        if side == Side::Unstaged && both {
            let width = ui.available_width();
            let (rect, handle) =
                ui.allocate_exact_size(egui::vec2(width, HANDLE), egui::Sense::click_and_drag());
            handle.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Other, true, "Resize Unstaged files")
            });
            let handle = handle
                .on_hover_cursor(egui::CursorIcon::ResizeVertical)
                .on_hover_text("Drag to share the space; double-click for half each");
            let (thickness, colour) = if handle.hovered() || handle.dragged() {
                (2.0, theme::accent())
            } else {
                (1.0, theme::border())
            };
            ui.painter().hline(
                rect.x_range(),
                rect.center().y,
                Stroke::new(thickness, colour),
            );
            if handle.double_clicked() {
                ui.data_mut(|d| d.insert_persisted(share_id, 0.5_f32));
            } else if handle.dragged() {
                // Applied next frame: the staged list is drawn from this
                // frame's split, so nothing below jumps while dragging.
                let next = ((unstaged + handle.drag_delta().y) / space).clamp(0.05, 0.95);
                ui.data_mut(|d| d.insert_persisted(share_id, next));
                ui.ctx().request_repaint();
            }
            ui.add_space(4.0);
        }
    }
    action
}

/// How one of the two file lists is shown.
struct List<'a> {
    side: Side,
    /// Staging is running: buttons are disabled.
    busy: bool,
    active: Option<(Side, &'a str)>,
    height: f32,
    folded: bool,
    tree: bool,
}

enum ListAction {
    /// Its heading was clicked: fold or unfold it.
    Fold,
    Do(Action),
}

const FILE_ROW: f32 = 26.0;
/// The line between the two lists, to drag.
const HANDLE: f32 = 6.0;
/// A list's heading and the space after it.
const LIST_CHROME: f32 = 50.0;

fn file_list(
    ui: &mut egui::Ui,
    status: &WorkingStatus,
    list: &List<'_>,
    selection: &mut FileSelection,
) -> Option<ListAction> {
    let &List {
        side,
        busy,
        active,
        height,
        folded,
        tree,
    } = list;
    let mut action = None;
    let mut fold = false;
    let files = status.files(side);
    // The files picked in this list (that are still in it); one alone is
    // just the file open, so the buttons stay as they are for it.
    let picked: Vec<String> = if selection.side == Some(side) {
        files
            .iter()
            .filter(|f| selection.paths.contains(&f.path))
            .map(|f| f.path.clone())
            .collect()
    } else {
        Vec::new()
    };
    let picked = if picked.len() > 1 { picked } else { Vec::new() };
    let (title, all_label, all_glyph, all_action) = match side {
        Side::Unstaged => (
            "Unstaged files",
            "Stage all",
            icon::PLUS_CIRCLE,
            Action::StageAll,
        ),
        Side::Staged => (
            "Staged files",
            "Unstage all",
            icon::MINUS_CIRCLE,
            Action::UnstageAll,
        ),
    };
    ui.horizontal(|ui| {
        // The heading folds and unfolds the list.
        let caret = if folded {
            icon::CARET_RIGHT
        } else {
            icon::CARET_DOWN
        };
        let heading = ui.add(
            egui::Label::new(
                RichText::new(format!("{caret} {} {}", title.to_uppercase(), files.len()))
                    .size(11.0)
                    .strong()
                    .color(theme::muted()),
            )
            .sense(egui::Sense::click()),
        );
        let name = if folded {
            format!("Show {}", title.to_lowercase())
        } else {
            format!("Hide {}", title.to_lowercase())
        };
        heading.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
        if heading.on_hover_text(&name).clicked() {
            fold = true;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // With files picked here, the buttons act on those.
            if picked.is_empty() {
                let button = egui::Button::new(
                    RichText::new(format!("{all_glyph}  {all_label}")).size(12.0),
                );
                if ui.add_enabled(!busy && !files.is_empty(), button).clicked() {
                    action = Some(all_action);
                }
                if side == Side::Unstaged
                    && widgets::named_icon_button(
                        ui,
                        icon::ARROW_COUNTER_CLOCKWISE,
                        "Discard all unstaged changes",
                        !busy && !files.is_empty(),
                    )
                    .clicked()
                {
                    action = Some(Action::Discard(
                        files.iter().map(|f| f.path.clone()).collect(),
                    ));
                }
            } else {
                let n = picked.len();
                let files_word = if n == 1 { "file" } else { "files" };
                let (glyph, verb) = match side {
                    Side::Unstaged => (icon::PLUS_CIRCLE, "Stage"),
                    Side::Staged => (icon::MINUS_CIRCLE, "Unstage"),
                };
                let label = format!("{verb} {n} {files_word}");
                let button =
                    egui::Button::new(RichText::new(format!("{glyph}  {label}")).size(12.0));
                if ui.add_enabled(!busy, button).clicked() {
                    action = Some(Action::Bulk(match side {
                        Side::Unstaged => Bulk::Stage(picked.clone()),
                        Side::Staged => Bulk::Unstage(picked.clone()),
                    }));
                }
            }
        });
    });
    ui.spacing_mut().item_spacing.y = 0.0;
    if folded {
        ui.add_space(8.0);
        ui.spacing_mut().item_spacing.y = 6.0;
        return if fold {
            Some(ListAction::Fold)
        } else {
            action.map(ListAction::Do)
        };
    }
    let order: Vec<&str> = file_list::order(files, |f| f.path.as_str(), tree)
        .into_iter()
        .map(|f| f.path.as_str())
        .collect();
    let mut folder_action = None;
    egui::ScrollArea::vertical()
        .id_salt(("files", side == Side::Staged))
        .max_height(height)
        .min_scrolled_height(height)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if files.is_empty() {
                ui.label(RichText::new("None").size(12.0).color(theme::muted()));
            }
            file_list::show(
                ui,
                ("tree", side == Side::Staged),
                files,
                |f| f.path.as_str(),
                tree,
                |ui, f, shown| {
                    let chosen = selection.side == Some(side) && selection.paths.contains(&f.path);
                    let is_active = chosen || active.is_some_and(|(s, p)| s == side && p == f.path);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        // Room for the buttons: stage/unstage, plus discard when unstaged.
                        let buttons = if side == Side::Unstaged { 2.0 } else { 1.0 };
                        let row_width = ui.available_width() - 26.0 * buttons;
                        let row = ui
                            .allocate_ui(egui::vec2(row_width, 26.0), |ui| {
                                details::file_row_shown(ui, &as_changed(f), is_active, shown)
                            })
                            .inner;
                        if row.clicked() {
                            let mods = ui.input(|i| i.modifiers);
                            if selection.click(side, &f.path, mods, &order) {
                                action = Some(Action::Open(side, f.path.clone()));
                            }
                        }
                        // Right-click acts on the selection, or on this file
                        // if it isn't part of it.
                        if row.secondary_clicked() && !chosen {
                            selection.only(side, &f.path);
                        }
                        row.context_menu(|ui| {
                            let chosen: Vec<&WorkingFile> = files
                                .iter()
                                .filter(|f| selection.paths.contains(&f.path))
                                .collect();
                            if let Some(a) = bulk_menu(ui, side, &chosen, None) {
                                action = Some(a);
                                ui.close();
                            }
                        });
                        let (glyph, verb) = match side {
                            Side::Unstaged => (icon::PLUS, "Stage"),
                            Side::Staged => (icon::MINUS, "Unstage"),
                        };
                        if side == Side::Unstaged
                            && widgets::named_icon_button(
                                ui,
                                icon::ARROW_COUNTER_CLOCKWISE,
                                &format!("Discard changes to {}", f.path),
                                !busy,
                            )
                            .clicked()
                        {
                            action = Some(Action::Discard(vec![f.path.clone()]));
                        }
                        if widgets::named_icon_button(
                            ui,
                            glyph,
                            &format!("{verb} {}", f.path),
                            !busy,
                        )
                        .clicked()
                        {
                            action = Some(match side {
                                Side::Unstaged => Action::Stage(f.path.clone()),
                                Side::Staged => Action::Unstage(f.path.clone()),
                            });
                        }
                    });
                },
                |response, folder, inside| {
                    response.context_menu(|ui| {
                        if let Some(a) = bulk_menu(ui, side, &inside, Some(folder)) {
                            folder_action = Some(a);
                            ui.close();
                        }
                    });
                },
            );
        });
    if folder_action.is_some() {
        action = folder_action;
    }
    ui.add_space(14.0);
    ui.spacing_mut().item_spacing.y = 6.0;
    if fold {
        Some(ListAction::Fold)
    } else {
        action.map(ListAction::Do)
    }
}

fn commit_box(
    ui: &mut egui::Ui,
    draft: &mut CommitDraft,
    staged: usize,
    committing: bool,
    can_stash: bool,
    commit_as: Option<&CommitAs<'_>>,
) -> Option<Action> {
    let mut action = None;
    ui.horizontal(|ui| {
        ui.label(widgets::section_label(if draft.amend {
            "Amend"
        } else {
            "Commit"
        }));
        // How long the summary is, against the usual 50/72 guides.
        let n = draft.summary.chars().count();
        let colour = if n > SUMMARY_HARD {
            theme::danger()
        } else if n > SUMMARY_SOFT {
            theme::modified()
        } else {
            theme::muted()
        };
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(n.to_string()).size(11.0).color(colour))
                .on_hover_text(
                    "Summary length. Aim for 50 characters or fewer; Git tools cut lines past 72.",
                );
        });
    });

    let width = ui.available_width();
    let summary = ui.add_enabled(
        !committing,
        egui::TextEdit::singleline(&mut draft.summary)
            .id(summary_id())
            .hint_text("Summary (required)")
            .desired_width(width),
    );
    ui.ctx()
        .accesskit_node_builder(summary.id, |n| n.set_label("Commit summary"));
    // The description takes the room the box has (what's below it measured
    // last frame), and scrolls when it's longer than that.
    let below_id = egui::Id::new("commit-box-below");
    let below = ui.data(|d| d.get_temp::<f32>(below_id).unwrap_or(70.0));
    let room = (ui.available_height() - below).max(48.0);
    let row = ui.text_style_height(&egui::TextStyle::Body);
    #[expect(clippy::cast_possible_truncation, reason = "a few rows")]
    #[expect(clippy::cast_sign_loss, reason = "at least one")]
    let rows = ((room - 8.0) / row).floor().max(1.0) as usize;
    let body = egui::ScrollArea::vertical()
        .id_salt("commit-description")
        .max_height(room)
        .min_scrolled_height(room)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let body = ui.add_enabled(
                !committing,
                egui::TextEdit::multiline(&mut draft.body)
                    .hint_text("Description")
                    .desired_rows(rows)
                    .desired_width(width - 12.0),
            );
            ui.ctx()
                .accesskit_node_builder(body.id, |n| n.set_label("Commit description"));
            body
        })
        .inner;
    let below_top = ui.cursor().top();

    let mut amend = draft.amend;
    if ui
        .add_enabled(
            !committing,
            egui::Checkbox::new(&mut amend, "Amend last commit"),
        )
        .changed()
    {
        action = Some(Action::SetAmend(amend));
    }
    if draft.amend && draft.head_pushed {
        ui.label(
            RichText::new(format!(
                "{}  This commit is already pushed. Amending rewrites it, and you'll need to force-push.",
                icon::WARNING
            ))
            .size(12.0)
            .color(theme::modified()),
        );
    }

    // Who it's committed as.
    let profile = commit_as.and_then(|c| c.profiles.get(c.active));
    if let Some(c) = commit_as
        && let Some(a) = committing_as(ui, c)
    {
        action = Some(a);
    }

    let can_commit = !committing && !draft.summary.trim().is_empty() && (draft.amend || staged > 0);
    // "as Work" once there's more than one profile.
    let as_whom = match (commit_as, profile) {
        (Some(c), Some(p)) if c.profiles.len() > 1 => format!(" as {}", p.name),
        _ => String::new(),
    };
    let label = if committing {
        "Committing…".to_string()
    } else if draft.amend {
        format!("Amend commit{as_whom}")
    } else {
        format!(
            "Commit {staged} {}{as_whom}",
            if staged == 1 { "file" } else { "files" }
        )
    };
    let button = egui::Button::new(
        RichText::new(&label)
            .color(if can_commit {
                theme::on_accent()
            } else {
                theme::muted()
            })
            .strong(),
    )
    .fill(if can_commit {
        theme::accent_fill()
    } else {
        theme::bg_hover()
    });
    // Stash sits beside Commit: the other way to put changes away.
    const STASH_WIDTH: f32 = 84.0;
    let gap = ui.spacing().item_spacing.x;
    let button = button.min_size(egui::vec2(width - STASH_WIDTH - gap, 30.0));
    let (clicked, stash) = ui
        .horizontal(|ui| {
            let clicked = ui.add_enabled(can_commit, button).on_disabled_hover_text(
                if draft.summary.trim().is_empty() {
                    "Write a summary first."
                } else {
                    "Stage some changes first."
                },
            );
            let stash = ui.add_enabled(
                can_stash,
                egui::Button::new(RichText::new(format!("{}  Stash", icon::STACK)).size(12.0))
                    .min_size(egui::vec2(STASH_WIDTH, 30.0)),
            );
            ui.ctx()
                .accesskit_node_builder(stash.id, |n| n.set_label("Stash changes"));
            let stash = stash.on_hover_text(
                "Put uncommitted changes aside in a stash: all of them, or just the staged ones",
            );
            (clicked, stash)
        })
        .inner;
    let below_now = ui.cursor().top() - below_top;
    if (below_now - below).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(below_id, below_now));
        ui.ctx().request_repaint();
    }
    if stash.clicked() {
        action = Some(Action::Stash);
    }
    // Ctrl/Cmd+Enter in either field commits.
    let shortcut = (summary.has_focus() || body.has_focus())
        && ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter));
    if can_commit && (clicked.clicked() || shortcut) {
        action = Some(Action::Commit);
    }
    action
}

/// "Committing as" the profile in use (click to switch), and a warning
/// when the repository belongs to an account another profile has.
fn committing_as(ui: &mut egui::Ui, c: &CommitAs<'_>) -> Option<Action> {
    let mut action = None;
    let p = c.profiles.get(c.active)?;
    let several = c.profiles.len() > 1;
    let width = ui.available_width();
    let (rect, row) = ui.allocate_exact_size(egui::vec2(width, 38.0), egui::Sense::click());
    row.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            true,
            format!("Committing as {}, {}. Change profile", p.name, p.who()),
        )
    });
    let painter = ui.painter();
    let fill = if row.hovered() {
        theme::bg_hover()
    } else {
        theme::bg()
    };
    painter.rect(
        rect,
        6,
        fill,
        egui::Stroke::new(1.0, theme::border()),
        egui::StrokeKind::Inside,
    );
    crate::ui::profiles::paint_badge(
        painter,
        egui::pos2(rect.left() + 20.0, rect.center().y),
        p,
        22.0,
    );
    let text = egui::Rect::from_min_max(
        egui::pos2(rect.left() + 40.0, rect.top() + 3.0),
        egui::pos2(rect.right() - 70.0, rect.bottom() - 3.0),
    );
    let mid = text.center().y;
    widgets::text_in(
        painter,
        egui::Rect::from_min_max(text.min, egui::pos2(text.right(), mid)),
        &format!("Committing as {}", p.name),
        theme::body(11.0),
        theme::muted(),
    );
    widgets::text_in(
        painter,
        egui::Rect::from_min_max(egui::pos2(text.left(), mid), text.max),
        &p.who(),
        theme::body(12.5),
        theme::text(),
    );
    painter.text(
        egui::pos2(rect.right() - 10.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        if several {
            format!("Change {}", icon::CARET_DOWN)
        } else {
            "Profiles…".to_string()
        },
        theme::body(11.5),
        theme::muted(),
    );
    let row = row.on_hover_text(
        "New commits use this name and email; push, pull and requests use its accounts",
    );
    egui::Popup::menu(&row).width(width).show(|ui| {
        for (i, other) in c.profiles.iter().enumerate() {
            let text = format!("{} · {}", other.name, other.who());
            if ui
                .add(egui::Button::selectable(i == c.active, text))
                .clicked()
            {
                action = Some(Action::UseProfile(i));
                ui.close();
            }
        }
        ui.separator();
        if ui
            .button(format!("{}  Manage profiles…", icon::GEAR_SIX))
            .clicked()
        {
            action = Some(Action::ManageProfiles);
            ui.close();
        }
    });
    if let Some(w) = c.warning {
        egui::Frame::new()
            .fill(theme::modified().gamma_multiply(0.15))
            .stroke(egui::Stroke::new(
                1.0,
                theme::modified().gamma_multiply(0.6),
            ))
            .corner_radius(6)
            .inner_margin(egui::Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.set_width(width - 16.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.label(
                        RichText::new(format!("{}  {}", icon::WARNING, w.text))
                            .size(12.0)
                            .color(theme::modified()),
                    );
                    match w.switch.and_then(|i| c.profiles.get(i).map(|p| (i, p))) {
                        Some((i, other)) => {
                            let switch = ui.link(
                                RichText::new(format!("Switch to {}", other.name))
                                    .size(12.0)
                                    .strong(),
                            );
                            if switch.clicked() {
                                action = Some(Action::UseProfile(i));
                            }
                        }
                        None => {
                            if ui
                                .link(RichText::new("Manage profiles").size(12.0).strong())
                                .clicked()
                            {
                                action = Some(Action::ManageProfiles);
                            }
                        }
                    }
                });
            });
    }
    action
}

/// The file row widget is shared with commit details; line counts aren't
/// known for working files, so they are left out.
fn as_changed(f: &WorkingFile) -> ChangedFile {
    ChangedFile {
        path: f.path.clone(),
        old_path: f.old_path.clone(),
        status: f.status,
        additions: 0,
        deletions: 0,
        binary: false,
    }
}
