//! The commit details pane on the right.

use eframe::egui::{self, Pos2, Rect, RichText, Sense, Stroke};
use egui_phosphor::regular as icon;
use std::collections::HashMap;

use git_raccoon_core::details::{ChangedFile, CommitDetails, Person};
use git_raccoon_core::reword::Effects;

use crate::format;
use crate::repo_view::MessageDraft;
use crate::theme;
use crate::ui::file_list::{self, Shown};
use crate::ui::widgets;

pub enum Action {
    OpenFile(String),
    Select(String),
    StashApply,
    StashPop,
    StashDrop,
    /// Switch changed files between paths and folders.
    ToggleTree,
    Close,
    /// Give the commit the message in its draft.
    ApplyMessage,
}

/// Editing a commit's message, right where it's shown.
pub struct MessageEdit<'a> {
    /// Messages being edited, by commit.
    pub drafts: &'a mut HashMap<String, MessageDraft>,
    /// What applying would do, or why it can't be edited (`None` while
    /// that's being worked out).
    pub effects: Option<&'a Result<Effects, String>>,
    /// Move branches stacked on it along.
    pub move_stacked: &'a mut bool,
    /// Something's running: it waits.
    pub busy: bool,
    /// Put the cursor in the summary (once it can be edited).
    pub focus: &'a mut bool,
}

/// What's shown: a stash (with its buttons), or a commit (its message
/// editable).
pub enum Viewing<'a> {
    /// `busy` disables its buttons.
    Stash {
        busy: bool,
    },
    Commit(MessageEdit<'a>),
}

/// The summary's field (to put the cursor in it).
pub fn summary_id() -> egui::Id {
    egui::Id::new("commit-message-summary")
}

fn body_id() -> egui::Id {
    egui::Id::new("commit-message-body")
}

fn had_focus_id() -> egui::Id {
    egui::Id::new("commit-message-had-focus")
}

/// Whether the message's fields had the cursor (as of the last frame): Esc
/// is theirs then. egui takes the focus away on Esc before they're drawn.
pub fn message_had_focus(ctx: &egui::Context) -> bool {
    let frame = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<u64>(had_focus_id()))
        .is_some_and(|at| at + 1 >= frame)
}

/// How the changed files are shown.
#[derive(Clone, Copy)]
pub struct Files<'a> {
    /// The one whose diff is open.
    pub active: Option<&'a str>,
    /// As a tree of folders, rather than by path.
    pub tree: bool,
}

/// The button switching changed files between paths and a folder tree.
/// Returns whether it was clicked.
pub fn tree_toggle(ui: &mut egui::Ui, tree: bool) -> bool {
    let (glyph, name) = if tree {
        (icon::LIST, "Show paths")
    } else {
        (icon::TREE_STRUCTURE, "Show folders")
    };
    widgets::icon_button(ui, glyph, name).clicked()
}

pub fn show(
    ui: &mut egui::Ui,
    id: &str,
    details: Option<&Result<std::sync::Arc<CommitDetails>, String>>,
    loading: bool,
    files: Files<'_>,
    now: i64,
    what: Viewing<'_>,
) -> Option<Action> {
    let (stash, edit) = match what {
        Viewing::Stash { busy } => (Some(busy), None),
        Viewing::Commit(edit) => (None, Some(edit)),
    };
    let Files {
        active: active_file,
        tree,
    } = files;
    let mut action = None;
    ui.horizontal(|ui| {
        ui.set_height(36.0);
        ui.label(widgets::section_label(if stash.is_some() {
            "Stash"
        } else {
            "Commit"
        }));
        let mut text = egui::text::LayoutJob::default();
        text.append(
            format::short_sha(id),
            0.0,
            egui::TextFormat::simple(theme::mono(12.0), theme::text()),
        );
        text.append(
            icon::COPY,
            8.0,
            egui::TextFormat::simple(theme::body(12.0), theme::muted()),
        );
        let copy = ui
            .add(egui::Button::new(text))
            .on_hover_text("Copy full SHA");
        if copy.clicked() {
            ui.ctx().copy_text(id.to_string());
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::icon_button(ui, icon::X, "Close (Esc)").clicked() {
                action = Some(Action::Close);
            }
            if loading {
                ui.spinner();
            }
        });
    });
    ui.painter().hline(
        ui.max_rect().x_range(),
        ui.cursor().top(),
        Stroke::new(1.0, theme::border()),
    );
    ui.add_space(8.0);
    if let Some(busy) = stash {
        ui.horizontal(|ui| {
            let buttons = [
                (
                    "Apply",
                    "Put these changes back into the working tree, keeping the stash",
                    Action::StashApply,
                ),
                (
                    "Pop",
                    "Apply, then remove the stash (it is kept if applying conflicts)",
                    Action::StashPop,
                ),
                ("Delete", "Delete the stash (asks first)", Action::StashDrop),
            ];
            for (label, tip, act) in buttons {
                if ui
                    .add_enabled(!busy, egui::Button::new(label))
                    .on_hover_text(tip)
                    .clicked()
                {
                    action = Some(act);
                }
            }
        });
        ui.add_space(4.0);
    }

    let d = match details {
        Some(Ok(d)) => d,
        Some(Err(e)) => {
            ui.colored_label(theme::danger(), e);
            return action;
        }
        None => {
            ui.label(RichText::new("Loading…").color(theme::muted()));
            return action;
        }
    };

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 10.0;
            if let Some(edit) = edit {
                if message(ui, id, d, edit) {
                    action = Some(Action::ApplyMessage);
                }
            } else {
                if d.summary.is_empty() {
                    ui.label(RichText::new("(no message)").color(theme::muted()));
                } else {
                    ui.add(egui::Label::new(RichText::new(&d.summary).size(15.0).strong()).wrap());
                }
                for para in format::unwrap_paragraphs(&d.body) {
                    ui.add(
                        egui::Label::new(
                            RichText::new(para).color(theme::text().gamma_multiply(0.85)),
                        )
                        .wrap(),
                    );
                }
            }

            person(ui, &d.author, "authored", now);
            if d.committer.name != d.author.name || d.committer.email != d.author.email {
                person(ui, &d.committer, "committed", now);
            }

            if !d.parents.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(if d.parents.len() > 1 {
                            "Parents"
                        } else {
                            "Parent"
                        })
                        .color(theme::muted()),
                    );
                    for p in &d.parents {
                        let b = ui.add(egui::Button::new(
                            RichText::new(format::short_sha(p)).monospace().size(12.0),
                        ));
                        if b.on_hover_text(p).clicked() {
                            action = Some(Action::Select(p.clone()));
                        }
                    }
                    if d.parents.len() > 1 {
                        ui.label(RichText::new("· changes vs first parent").color(theme::muted()));
                    }
                });
            }

            ui.separator();
            ui.horizontal(|ui| {
                let n = d.files.len();
                ui.label(format!(
                    "{n} {} changed",
                    if n == 1 { "file" } else { "files" }
                ));
                ui.label(RichText::new(format!("+{}", d.additions)).color(theme::add()));
                ui.label(RichText::new(format!("−{}", d.deletions)).color(theme::del()));
                change_bar(ui, d.additions, d.deletions);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if tree_toggle(ui, tree) {
                        action = Some(Action::ToggleTree);
                    }
                });
            });

            ui.spacing_mut().item_spacing.y = 0.0;
            file_list::show(
                ui,
                "commit files",
                &d.files,
                |f| f.path.as_str(),
                tree,
                |ui, f, shown| {
                    let row = file_row_shown(ui, f, active_file == Some(f.path.as_str()), shown);
                    if row.clicked() {
                        action = Some(Action::OpenFile(f.path.clone()));
                    }
                    if f.status == git_raccoon_core::details::FileStatus::Deleted {
                        row.context_menu(|ui| widgets::reveal_item(ui, &f.path));
                    } else {
                        row.context_menu(|ui| widgets::file_items(ui, &f.path));
                    }
                },
                |_, _, _| {},
            );
        });
    action
}

fn person(ui: &mut egui::Ui, p: &Person, verb: &str, now: i64) {
    ui.horizontal(|ui| {
        widgets::avatar(ui, &p.name, &p.email);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.horizontal(|ui| {
                ui.label(RichText::new(&p.name).strong());
                ui.label(RichText::new(verb).color(theme::muted()));
            });
            ui.label(
                RichText::new(format!(
                    "{} · {}",
                    format::date_time(p.time),
                    format::age(p.time, now)
                ))
                .color(theme::muted()),
            )
            .on_hover_text(&p.email);
        });
    });
}

fn change_bar(ui: &mut egui::Ui, additions: usize, deletions: usize) {
    let total = additions + deletions;
    if total == 0 {
        return;
    }
    let (rect, _) = ui.allocate_exact_size(egui::vec2(5.0 * 9.0, 10.0), Sense::hover());
    let adds = (additions * 5 + total / 2) / total;
    for i in 0..5 {
        #[expect(clippy::cast_precision_loss, reason = "i < 5")]
        let x = rect.left() + i as f32 * 9.0;
        let r = Rect::from_min_size(Pos2::new(x, rect.center().y - 3.5), egui::vec2(7.0, 7.0));
        ui.painter()
            .rect_filled(r, 1, if i < adds { theme::add() } else { theme::del() });
    }
}

pub fn file_row(ui: &mut egui::Ui, f: &ChangedFile, active: bool) -> egui::Response {
    file_row_shown(ui, f, active, Shown::PATH)
}

/// A changed file's row, indented and with just its name in a folder tree.
pub fn file_row_shown(
    ui: &mut egui::Ui,
    f: &ChangedFile,
    active: bool,
    shown: Shown,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 26.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &f.path));
    let painter = ui.painter();
    if active {
        painter.rect_filled(rect, 0, theme::bg_selected());
    } else if response.hovered() {
        painter.rect_filled(rect, 0, theme::bg_hover());
    }
    let badge = Rect::from_min_size(
        Pos2::new(rect.left() + 2.0 + shown.indent, rect.center().y - 9.0),
        egui::vec2(18.0, 18.0),
    );
    widgets::status_badge(painter, badge, f.status);

    // Counts on the right.
    let mut right = rect.right() - 4.0;
    let mut count = |text: String, colour| {
        let g = painter.layout_no_wrap(text, theme::body(12.0), colour);
        right -= g.size().x;
        painter.galley(
            Pos2::new(right, rect.center().y - g.size().y / 2.0),
            g,
            colour,
        );
        right -= 6.0;
    };
    if f.binary {
        count("binary".into(), theme::muted());
    } else {
        if f.deletions > 0 {
            count(format!("−{}", f.deletions), theme::del());
        }
        if f.additions > 0 {
            count(format!("+{}", f.additions), theme::add());
        }
    }

    // Path: the folder (and old name) shrink first; the file name stays whole.
    let (dir, name) = format::split_path(&f.path);
    let prefix = match (&f.old_path, shown.name_only) {
        (Some(old), _) => format!(
            "{old} {} {}",
            icon::ARROW_RIGHT,
            if shown.name_only { "" } else { dir }
        ),
        (None, true) => String::new(),
        (None, false) => dir.to_string(),
    };
    let left = badge.right() + 8.0;
    let name_galley = painter.layout_no_wrap(name.to_string(), theme::body(13.0), theme::text());
    let room = (right - left - name_galley.size().x - 4.0).max(0.0);
    let prefix_rect = widgets::text_in(
        painter,
        Rect::from_min_max(
            Pos2::new(left, rect.top()),
            Pos2::new(left + room, rect.bottom()),
        ),
        &prefix,
        theme::body(13.0),
        theme::muted(),
    );
    let x = if prefix.is_empty() {
        left
    } else {
        prefix_rect.right()
    };
    painter.galley(
        Pos2::new(x, rect.center().y - name_galley.size().y / 2.0),
        name_galley,
        theme::text(),
    );
    response.on_hover_text(&f.path)
}

/// A commit's summary and description, as fields: editable when it can
/// be edited, with Apply and Discard once changed (and what applying will
/// do). Returns whether Apply was asked for.
fn message(ui: &mut egui::Ui, id: &str, d: &CommitDetails, edit: MessageEdit<'_>) -> bool {
    let MessageEdit {
        drafts,
        effects,
        move_stacked,
        busy,
        focus,
    } = edit;
    let original = MessageDraft {
        summary: d.summary.clone(),
        body: d.body.trim().to_string(),
    };
    let why_not = match effects {
        Some(Err(why)) => Some(why.as_str()),
        _ => None,
    };
    let editable = matches!(effects, Some(Ok(_)));
    let mut draft = drafts.get(id).cloned().unwrap_or_else(|| original.clone());
    let in_fields = ui.memory(|m| m.has_focus(summary_id()) || m.has_focus(body_id()))
        || message_had_focus(ui.ctx());
    // Ctrl+Enter applies (before the description takes it as a new line).
    let mut apply = editable
        && in_fields
        && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter));
    let changed_before = drafts.contains_key(id);
    // Esc in them puts the message back (read before the fields take it).
    let escaped = in_fields && ui.input(|i| i.key_pressed(egui::Key::Escape));

    if *focus && effects.is_some() {
        *focus = false;
        if editable {
            ui.memory_mut(|m| m.request_focus(summary_id()));
        }
    }
    let width = ui.available_width();
    let summary = if editable {
        ui.add(
            egui::TextEdit::singleline(&mut draft.summary)
                .id(summary_id())
                .font(egui::FontId::new(15.0, theme::bold()))
                .text_color(theme::text())
                .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(5, 3)))
                .desired_width(width)
                .hint_text("A summary"),
        )
    } else {
        let mut text = d.summary.as_str();
        ui.add(
            egui::TextEdit::singleline(&mut text)
                .id(summary_id())
                .font(egui::FontId::new(15.0, theme::bold()))
                .text_color(theme::text())
                .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(5, 3)))
                .desired_width(width),
        )
    };
    ui.ctx()
        .accesskit_node_builder(summary.id, |n| n.set_label("Commit summary"));
    let body = if editable {
        ui.add(
            egui::TextEdit::multiline(&mut draft.body)
                .id(body_id())
                .text_color(theme::text().gamma_multiply(0.85))
                .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(5, 3)))
                .desired_rows(1)
                .desired_width(width)
                .hint_text(
                    RichText::new("Add a description").color(theme::muted().gamma_multiply(0.6)),
                ),
        )
    } else if d.body.trim().is_empty() {
        // Nothing to show, and nothing to type into.
        ui.allocate_response(egui::Vec2::ZERO, Sense::hover())
    } else {
        let mut text = d.body.trim();
        ui.add(
            egui::TextEdit::multiline(&mut text)
                .id(body_id())
                .text_color(theme::text().gamma_multiply(0.85))
                .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(5, 3)))
                .desired_rows(1)
                .desired_width(width),
        )
    };
    ui.ctx()
        .accesskit_node_builder(body.id, |n| n.set_label("Commit description"));

    // The fields look like the text they are; a frame shows they're fields.
    for field in [&summary, &body] {
        let stroke = if field.has_focus() && editable {
            Some(theme::accent())
        } else if changed_before {
            Some(theme::border())
        } else if field.hovered() {
            Some(theme::border().gamma_multiply(0.7))
        } else {
            None
        };
        if let Some(colour) = stroke {
            ui.painter().rect_stroke(
                field.rect.expand(1.0),
                5.0,
                Stroke::new(1.0, colour),
                egui::StrokeKind::Inside,
            );
        }
    }
    if let Some(why) = why_not {
        let lock = egui::pos2(summary.rect.right() - 10.0, summary.rect.center().y);
        ui.painter().text(
            lock,
            egui::Align2::CENTER_CENTER,
            icon::LOCK_SIMPLE,
            theme::body(12.0),
            theme::muted(),
        );
        let tip = format!("Can't edit this message: {why}");
        summary.clone().on_hover_text(&tip);
        body.clone().on_hover_text(&tip);
    } else if editable && !changed_before && !summary.has_focus() && !body.has_focus() {
        summary.clone().on_hover_text("Click to edit the message");
        body.clone().on_hover_text("Click to edit the message");
    }

    let focused = summary.has_focus() || body.has_focus();
    if focused {
        let frame = ui.ctx().cumulative_pass_nr();
        ui.data_mut(|d| d.insert_temp(had_focus_id(), frame));
    } else {
        ui.data_mut(|d| d.remove::<u64>(had_focus_id()));
    }
    if escaped {
        draft = original.clone();
    }
    if !editable {
        return false;
    }
    if draft == original {
        drafts.remove(id);
        return false;
    }
    drafts.insert(id.to_string(), draft.clone());

    ui.label(
        RichText::new(format!("{}  Edited, not applied", icon::CIRCLE))
            .size(12.0)
            .color(theme::modified()),
    );
    if let Some(Ok(e)) = effects {
        notes(ui, e, move_stacked);
    }
    let empty = draft.summary.trim().is_empty();
    let mut discard = false;
    ui.horizontal(|ui| {
        let b = ui
            .add_enabled(
                !busy && !empty,
                egui::Button::new(RichText::new("Apply").color(theme::on_accent()).strong())
                    .fill(theme::accent_fill())
                    .shortcut_text("Ctrl+Enter"),
            )
            .on_disabled_hover_text(if empty {
                "The summary can't be empty"
            } else {
                "Waiting for what's running"
            });
        ui.ctx()
            .accesskit_node_builder(b.id, |n| n.set_label("Apply the new message"));
        if b.clicked() {
            apply = true;
        }
        let x = ui.add(egui::Button::new("Discard").shortcut_text("Esc"));
        ui.ctx()
            .accesskit_node_builder(x.id, |n| n.set_label("Discard the edit"));
        if x.clicked() {
            discard = true;
        }
    });
    if discard {
        drafts.remove(id);
        return false;
    }
    apply && !busy && !empty
}

/// What applying a new message will do, said before it's applied.
fn notes(ui: &mut egui::Ui, e: &Effects, move_stacked: &mut bool) {
    let note = |ui: &mut egui::Ui, glyph: &str, warn: bool, add: &mut dyn FnMut(&mut egui::Ui)| {
        egui::Frame::new()
            .fill(if warn {
                theme::modified().gamma_multiply(0.15)
            } else {
                theme::bg_hover()
            })
            .corner_radius(6.0)
            .inner_margin(egui::Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.label(RichText::new(glyph).color(if warn {
                        theme::modified()
                    } else {
                        theme::muted()
                    }));
                    add(ui);
                });
            });
    };
    let names = |list: &[String]| match list {
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
        [] => String::new(),
    };
    ui.spacing_mut().item_spacing.y = 6.0;
    if !e.pushed.is_empty() {
        note(ui, icon::WARNING, true, &mut |ui| {
            ui.label(format!(
                "Already on {}: afterwards you'll need to force-push (Push offers it, safely).",
                names(&e.pushed)
            ));
        });
    }
    if e.after > 0 {
        note(ui, icon::ARROWS_CLOCKWISE, false, &mut |ui| {
            let n = e.after;
            ui.label(if n == 1 {
                "Rewrites the commit after it too: it gets a new SHA.".to_string()
            } else {
                format!("Rewrites the {n} commits after it too: they get new SHAs.")
            });
        });
    }
    if !e.stacked.is_empty() {
        note(ui, icon::GIT_BRANCH, false, &mut |ui| {
            let list = names(&e.stacked);
            if e.can_move {
                ui.checkbox(move_stacked, format!("Move {list} along"))
                    .on_hover_text("They point at this commit or one after it: moved, they keep up with the new message");
            } else {
                ui.label(format!(
                    "{list} keep the old commits: moving them along needs Git 2.38 or later."
                ));
            }
        });
    }
    if !e.keep_old.is_empty() {
        note(ui, icon::GIT_FORK, false, &mut |ui| {
            let n = e.keep_old.len();
            ui.label(format!(
                "{} also {} this commit and {} the old message.",
                names(&e.keep_old),
                if n == 1 { "has" } else { "have" },
                if n == 1 { "keeps" } else { "keep" },
            ));
        });
    }
}
