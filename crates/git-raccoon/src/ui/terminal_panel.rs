//! The built-in terminal's panel, under the graph: a repository tab's
//! terminals, each in its own small tab, and what they're for.

use eframe::egui::{self, RichText};
use egui_phosphor::regular as icon;

use crate::term::{Start, Terminal};
use crate::theme;
use crate::ui::widgets;

/// A repository tab's terminals.
#[derive(Default)]
pub struct Terminals {
    pub list: Vec<(u64, Terminal)>,
    pub active: usize,
    /// The panel is showing.
    pub shown: bool,
    /// It takes the whole of the area under the toolbar.
    pub full: bool,
    /// The active one has the keyboard (as of the last frame).
    pub focused: bool,
    /// Give it the keyboard on the next frame.
    pub focus_next: bool,
    /// Frames it has asked for the keyboard (a click elsewhere in the same
    /// frame can take it away again).
    focus_tries: u8,
    next: u64,
    /// Why the last one couldn't start.
    pub error: Option<String>,
}

impl Terminals {
    /// Starts another terminal, and makes it the one shown.
    pub fn open(&mut self, ctx: &egui::Context, start: &Start) {
        self.next += 1;
        match Terminal::start(ctx, start, self.next) {
            Ok(t) => {
                self.list.push((self.next, t));
                self.active = self.list.len() - 1;
                self.error = None;
                self.focus_next = true;
            }
            Err(e) => self.error = Some(e),
        }
        self.shown = true;
    }

    /// Ctrl+`: shows the panel (starting a terminal if there's none) and
    /// gives it the keyboard; with the keyboard already in it, hides it.
    pub fn toggle(&mut self, ctx: &egui::Context, start: &Start) {
        if self.shown && self.focused {
            self.shown = false;
            self.focused = false;
            return;
        }
        self.shown = true;
        self.focus_next = true;
        if self.list.is_empty() {
            self.open(ctx, start);
        }
    }

    /// Puts `text` at the prompt of the terminal in front (starting one if
    /// there's none), not run: the person presses Enter.
    pub fn put(&mut self, ctx: &egui::Context, start: &Start, text: &str) {
        if self.list.is_empty() {
            self.open(ctx, start);
        }
        self.shown = true;
        self.focus_next = true;
        if let Some(t) = self.current() {
            t.type_text(text);
        }
    }

    /// The terminal in front, if any.
    pub fn current(&mut self) -> Option<&mut Terminal> {
        let i = self.active.min(self.list.len().checked_sub(1)?);
        self.list.get_mut(i).map(|(_, t)| t)
    }
}

/// What the panel asks for.
pub enum Action {
    /// Another terminal, in this tab.
    New,
    /// Start one again (the shell ended).
    Restart(usize),
    /// A word in the output was clicked (a SHA, a file, a link).
    Clicked(String),
}

/// Draws the panel along the bottom of `ui`: its tabs and header, then the
/// terminal in front. `who` says who it commits and signs in as.
/// A terminal tab's name from the title its program gave: a path to a
/// program is cut to the program's name ("PowerShell", not
/// `C:\Windows\…\powershell.exe`), and anything else long to its start.
pub fn short_title(title: &str) -> String {
    let title = title.trim();
    let last = title.rsplit(['/', '\\']).next().unwrap_or(title);
    let looks_like_path = title.contains(['/', '\\']) && !title.contains(' ')
        || last.to_ascii_lowercase().ends_with(".exe");
    let name = if looks_like_path {
        let stem = last
            .strip_suffix(".exe")
            .or_else(|| last.strip_suffix(".EXE"))
            .unwrap_or(last);
        match stem.to_ascii_lowercase().as_str() {
            "powershell" | "pwsh" => "PowerShell".to_string(),
            "cmd" => "Command Prompt".to_string(),
            "wsl" => "WSL".to_string(),
            _ => stem.to_string(),
        }
    } else {
        title.to_string()
    };
    const LONGEST: usize = 28;
    if name.chars().count() > LONGEST {
        let cut: String = name.chars().take(LONGEST - 1).collect();
        format!("{}…", cut.trim_end())
    } else if name.is_empty() {
        "Terminal".to_string()
    } else {
        name
    }
}

pub fn show(ui: &mut egui::Ui, terms: &mut Terminals, folder: &str, who: &str) -> Option<Action> {
    let mut action = None;
    let full = terms.full;
    let mut panel = egui::Panel::bottom("terminal-panel")
        .resizable(!full)
        .default_size(280.0)
        .size_range(120.0..=f32::INFINITY)
        .frame(
            egui::Frame::new()
                .fill(theme::bg())
                .stroke(egui::Stroke::new(1.0, theme::border())),
        );
    if full {
        let h = ui.available_height();
        panel = panel.exact_size(h);
    }
    panel.show(ui, |ui| {
        // Its tabs, and what it's for.
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(8, 3))
            .fill(theme::bg_raised())
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let mut close = None;
                    for (i, (_, t)) in terms.list.iter().enumerate() {
                        let on = i == terms.active;
                        // A short name ("PowerShell", not its whole path),
                        // with the title the program gave in full on hover.
                        let short = short_title(&t.title);
                        let name = if t.ended.is_some() {
                            format!("{short} (ended)")
                        } else {
                            short
                        };
                        let tab = ui
                            .selectable_label(on, RichText::new(&name).size(12.0))
                            .on_hover_text(&t.title);
                        let label = format!("Terminal: {name}");
                        ui.ctx()
                            .accesskit_node_builder(tab.id, |n| n.set_label(label));
                        let x = ui
                            .add(
                                egui::Button::new(
                                    RichText::new(icon::X).size(11.0).color(theme::muted()),
                                )
                                .frame(false),
                            )
                            .on_hover_text("Close this terminal");
                        let close_label = format!("Close the terminal {name}");
                        ui.ctx()
                            .accesskit_node_builder(x.id, |n| n.set_label(close_label));
                        if x.clicked() {
                            close = Some(i);
                        }
                        ui.add_space(6.0);
                        if tab.clicked() {
                            terms.active = i;
                            terms.focus_next = true;
                        }
                        if tab.middle_clicked() {
                            close = Some(i);
                        }
                        tab.context_menu(|ui| {
                            if ui.button("Close").clicked() {
                                close = Some(i);
                                ui.close();
                            }
                        });
                    }
                    if let Some(i) = close {
                        terms.list.remove(i);
                        terms.active = terms.active.min(terms.list.len().saturating_sub(1));
                        if terms.list.is_empty() {
                            terms.shown = false;
                        }
                    }
                    let add = widgets::icon_button(ui, icon::PLUS, "Another terminal");
                    if add.clicked() {
                        action = Some(Action::New);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::icon_button(ui, icon::X, "Hide the terminal (Ctrl+`)").clicked()
                        {
                            terms.shown = false;
                        }
                        let (glyph, tip) = if full {
                            (icon::ARROWS_IN_SIMPLE, "Back under the graph")
                        } else {
                            (icon::ARROWS_OUT_SIMPLE, "Take the whole window")
                        };
                        if widgets::icon_button(ui, glyph, tip).clicked() {
                            terms.full = !full;
                        }
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!("{folder} · {who}"))
                                    .size(11.0)
                                    .color(theme::muted()),
                            )
                            .truncate(),
                        );
                    });
                });
            });
        if let Some(e) = &terms.error {
            ui.label(RichText::new(e).color(theme::danger()));
        }
        let focus_next = std::mem::take(&mut terms.focus_next);
        let active = terms.active;
        let Some((key, t)) = terms.list.get_mut(active) else {
            terms.focused = false;
            return;
        };
        let id = egui::Id::new(("terminal", *key));
        if focus_next {
            ui.memory_mut(|m| m.request_focus(id));
        }
        if let Some(code) = t.ended {
            // Said under what it printed, with a way to start again.
            ui.horizontal(|ui| {
                ui.add_space(8.0);
                let how = match code {
                    Some(0) | None => "The shell ended.".to_string(),
                    Some(c) => format!("The shell ended ({c})."),
                };
                ui.label(RichText::new(how).size(12.0).color(theme::muted()));
                if ui
                    .link(RichText::new("Start it again").size(12.0))
                    .clicked()
                {
                    action = Some(Action::Restart(active));
                }
            });
        }
        let shown = crate::term::view::show(ui, t, id);
        terms.focused = ui.memory(|m| m.has_focus(id));
        // Asked for but not had yet: asked again next frame, a few times.
        if focus_next && !terms.focused && terms.focus_tries < 5 {
            terms.focus_tries += 1;
            terms.focus_next = true;
            ui.ctx().request_repaint();
        } else if !terms.focus_next {
            terms.focus_tries = 0;
        }
        if let Some(word) = shown.clicked_word {
            action = Some(Action::Clicked(word));
        }
    });
    action
}

#[cfg(test)]
mod tests {
    use super::short_title;

    #[test]
    fn names_a_terminal_by_its_program_not_its_path() {
        assert_eq!(
            short_title(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe"),
            "PowerShell"
        );
        assert_eq!(
            short_title(r"C:\Program Files\PowerShell\7\pwsh.exe"),
            "PowerShell"
        );
        assert_eq!(
            short_title(r"C:\Windows\system32\cmd.exe"),
            "Command Prompt"
        );
        assert_eq!(short_title("/bin/zsh"), "zsh");
        assert_eq!(short_title("bash"), "bash");
        // A title of its own stays, cut short when long.
        assert_eq!(short_title("vim README.md"), "vim README.md");
        assert_eq!(
            short_title("ada@machine: ~/Projects/work/stash-box/src"),
            "ada@machine: ~/Projects/wor…"
        );
        assert_eq!(short_title("  "), "Terminal");
    }
}
