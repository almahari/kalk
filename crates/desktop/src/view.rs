use super::*;
use egui::text::{LayoutJob, TextFormat};

struct Palette {
    paper: Color32,
    strip: Color32,
    tint: Color32,
    ink: Color32,
    soft: Color32,
    line: Color32,
    accent: Color32,
    danger: Color32,
}
fn rgb([r, g, b]: [u8; 3]) -> Color32 {
    Color32::from_rgb(r, g, b)
}
impl Palette {
    fn new(s: &Session) -> Self {
        let accent = rgb(if s.dark { s.night_accent } else { s.accent });
        if s.dark {
            Self {
                paper: rgb([27, 29, 36]),
                strip: rgb([34, 36, 44]),
                tint: rgb([33, 35, 47]),
                ink: rgb([235, 236, 243]),
                soft: rgb([158, 165, 187]),
                line: rgb([53, 56, 70]),
                accent,
                danger: rgb([255, 153, 137]),
            }
        } else {
            Self {
                paper: Color32::WHITE,
                strip: rgb([247, 248, 251]),
                tint: rgb([248, 248, 255]),
                ink: rgb([36, 40, 57]),
                soft: rgb([107, 114, 138]),
                line: rgb([228, 230, 240]),
                accent,
                danger: rgb([187, 63, 45]),
            }
        }
    }
}

fn tool(ui: &mut Ui, label: &str, hint: &str) -> bool {
    ui.add(Button::new(RichText::new(label).size(14.)).frame_when_inactive(false))
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(hint)
        .clicked()
}
fn columns(rect: Rect) -> (f32, f32) {
    (
        rect.left() + if rect.width() < 620. { 42. } else { 64. },
        rect.right() - (rect.width() * 0.39).clamp(154., 390.),
    )
}

impl Kalk {
    pub(super) fn draw(&mut self, ctx: &Context) {
        let p = Palette::new(&self.state);
        let mut visuals = if self.state.dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        visuals.override_text_color = Some(p.ink);
        visuals.window_fill = p.paper;
        visuals.panel_fill = p.paper;
        visuals.selection.bg_fill = p.accent.gamma_multiply(0.3);
        visuals.selection.stroke.color = p.accent;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.line);
        visuals.widgets.inactive.weak_bg_fill = p.strip;
        visuals.widgets.hovered.weak_bg_fill = p.accent.gamma_multiply(0.12);
        ctx.set_visuals(visuals);
        ctx.style_mut(|s| {
            s.spacing.button_padding = vec2(9., 6.);
            s.spacing.item_spacing = vec2(6., 5.);
            s.spacing.interact_size.y = 28.;
        });
        self.header(ctx, &p);
        self.footer(ctx, &p);
        CentralPanel::default()
            .frame(Frame::NONE.fill(p.paper))
            .show(ctx, |ui| self.editor(ui, &p));
        self.dialogs(ctx, &p);
    }
    fn header(&mut self, ctx: &Context, p: &Palette) {
        let mut action = None;
        TopBottomPanel::top("tools")
            .default_height(49.)
            .show_separator_line(false)
            .frame(
                Frame::NONE
                    .fill(p.paper)
                    .inner_margin(Margin::symmetric(14, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let wide = ui.available_width() > 610.;
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(29.), Sense::hover());
                    ui.painter().rect_filled(r, 8., p.accent);
                    for y in [-3.5, 3.5] {
                        ui.painter().hline(
                            r.x_range().shrink(7.),
                            r.center().y + y,
                            Stroke::new(2.5_f32, Color32::WHITE),
                        );
                    }
                    if wide {
                        ui.label(RichText::new("Kalk").size(21.).strong());
                        ui.add_space(14.);
                    }
                    if tool(ui, "Open", "Open files  •  Ctrl / ⌘ O") {
                        action = Some(Action::Open);
                    }
                    if tool(ui, "Save", "Save file  •  Ctrl / ⌘ S") {
                        action = Some(Action::Save);
                    }
                    if wide && tool(ui, "Save as…", "Save a copy  •  Ctrl / ⌘ Shift S") {
                        action = Some(Action::SaveAs);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if tool(ui, "⚙  Settings", "Preferences and extensions") {
                            action = Some(Action::Settings);
                        }
                        if tool(ui, "Examples", "Open an example notebook") {
                            action = Some(Action::Examples);
                        }
                        if !wide && tool(ui, "Save as…", "Save a copy") {
                            action = Some(Action::SaveAs);
                        }
                    });
                });
            });
        TopBottomPanel::top("tabs")
            .default_height(40.)
            .show_separator_line(false)
            .frame(
                Frame::NONE
                    .fill(p.strip)
                    .inner_margin(Margin::symmetric(12, 5)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if tool(ui, "+ New", "New note  •  Ctrl / ⌘ N") {
                        action = Some(Action::New);
                    }
                    ScrollArea::horizontal()
                        .id_salt("tabs-scroll")
                        .scroll_bar_visibility(scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                for (i, n) in self.state.notes.iter().enumerate() {
                                    let active = i == self.state.active;
                                    let frame = Frame::NONE
                                        .fill(if active {
                                            p.paper
                                        } else {
                                            Color32::TRANSPARENT
                                        })
                                        .corner_radius(6.)
                                        .inner_margin(Margin::symmetric(4, 1));
                                    let tab = frame.show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 0.;
                                            let name = format!(
                                                "{}{}",
                                                if n.dirty { "• " } else { "" },
                                                n.title
                                            );
                                            let title = ui.add_sized(
                                                [128., 28.],
                                                Button::new(
                                                    RichText::new(name).size(14.).color(
                                                        if active { p.accent } else { p.soft },
                                                    ),
                                                )
                                                .truncate()
                                                .frame(false),
                                            );
                                            if title.clicked() {
                                                action = Some(Action::Select(i));
                                            }
                                            if title.middle_clicked() {
                                                action = Some(Action::Close(i));
                                            }
                                            title.on_hover_text(n.path.as_ref().map_or_else(
                                                || n.title.clone(),
                                                |path| path.display().to_string(),
                                            ));
                                            if tool(ui, "×", "Close note") {
                                                action = Some(Action::Close(i));
                                            }
                                        });
                                    });
                                    if active && self.reveal {
                                        tab.response.scroll_to_me(None);
                                    }
                                }
                            });
                        });
                });
            });
        self.reveal = false;
        if let Some(a) = action {
            self.act(a);
            ctx.request_repaint();
        }
    }
    fn footer(&mut self, ctx: &Context, p: &Palette) {
        if let Some(error) = self.error.clone() {
            TopBottomPanel::bottom("error")
                .show_separator_line(false)
                .frame(Frame::NONE.fill(p.strip).inner_margin(6))
                .show(ctx, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if tool(ui, "×", "Dismiss") {
                            self.error = None;
                        }
                        ui.colored_label(p.danger, error);
                    });
                });
        }
        TopBottomPanel::bottom("status")
            .show_separator_line(false)
            .frame(
                Frame::NONE
                    .fill(p.strip)
                    .inner_margin(Margin::symmetric(15, 4)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let text = if let Some((msg, t)) = &self.toast
                        && t.elapsed() < Duration::from_secs(2)
                    {
                        msg.as_str()
                    } else if self.path.is_none() {
                        "Autosave off"
                    } else if self.pending.is_some() {
                        "Saving session…"
                    } else {
                        "Session saved"
                    };
                    ui.label(RichText::new(text).size(12.).color(p.soft));
                    if ui.available_width() > 480. {
                        ui.separator();
                        ui.label(
                            RichText::new(format!(
                                "{} lines",
                                self.state.current().text.split('\n').count()
                            ))
                            .size(12.)
                            .color(p.soft),
                        );
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let status = self.engine.rate_status();
                        if ui
                            .add(
                                Button::new(RichText::new(&status).size(12.).color(p.soft))
                                    .truncate()
                                    .frame_when_inactive(false),
                            )
                            .on_hover_text(format!("{status}\nExchange rate settings"))
                            .clicked()
                        {
                            self.act(Action::Settings);
                        }
                    });
                });
            });
    }

    fn editor(&mut self, ui: &mut Ui, p: &Palette) {
        let rect = ui.max_rect();
        let (left, split) = columns(rect);
        let right = rect.right() - 22.;
        let painter = ui.painter().clone();
        painter.rect_filled(
            Rect::from_min_max(pos2(split, rect.top()), rect.max),
            0.,
            p.tint,
        );
        painter.vline(split, rect.y_range(), (1., p.line));
        let y = rect.top() + 21.;
        for (x, align, text) in [
            (left, Align2::LEFT_CENTER, "EXPRESSION"),
            (right, Align2::RIGHT_CENTER, "RESULT"),
        ] {
            painter.text(pos2(x, y), align, text, FontId::proportional(11.5), p.soft);
        }
        painter.hline(rect.x_range(), rect.top() + 40., (1., p.line));
        ui.add_space(41.);
        let id = self.state.current().id;
        let size = self.state.size;
        let font = if self.state.mono {
            FontId::monospace(size)
        } else {
            FontId::proportional(size)
        };
        let height = ui.available_height();
        let font_height = ui.fonts_mut(|f| f.row_height(&font));
        ScrollArea::vertical()
            .id_salt(("scroll", id))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let top = ui.cursor().top() + 16.;
                let content =
                    Rect::from_min_max(pos2(left, top), pos2(split - 14., top + height - 22.));
                let mut child = ui.new_child(
                    UiBuilder::new()
                        .max_rect(content)
                        .layout(Layout::top_down(Align::Min)),
                );
                let mut layouter = |ui: &Ui, buf: &dyn TextBuffer, width: f32| {
                    let mut job = LayoutJob::default();
                    job.wrap.max_width = width;
                    job.append(
                        buf.as_str(),
                        0.,
                        TextFormat {
                            font_id: font.clone(),
                            color: p.ink,
                            line_height: Some(size * 1.96),
                            ..Default::default()
                        },
                    );
                    ui.fonts_mut(|f| f.layout_job(job))
                };
                let note = &mut self.state.notes[self.state.active];
                let output = TextEdit::multiline(&mut note.text)
                    .id_salt(("input", id))
                    .font(font.clone())
                    .layouter(&mut layouter)
                    .frame(false)
                    .margin(0.)
                    .desired_width(content.width())
                    .desired_rows(1)
                    .min_size(content.size())
                    .hint_text("Type a calculation…")
                    .show(&mut child);
                if self.focus {
                    output.response.request_focus();
                    self.focus = false;
                }
                if output.response.changed() {
                    note.dirty = note.original.as_ref() != Some(&note.text);
                    self.changed();
                }
                ui.advance_cursor_after_rect(output.response.rect.expand2(vec2(0., 4.)));
                if self
                    .evaluated
                    .is_none_or(|t| t.elapsed() >= Duration::from_millis(950))
                {
                    self.answers = self.engine.evaluate(&self.state.current().text);
                    self.evaluated = Some(Instant::now());
                }
                let mut copied = false;
                for (index, row) in logical_rows(&output.galley).enumerate() {
                    let cy = output.galley_pos.y + row.top() + font_height * 0.5;
                    let cell = Rect::from_min_max(
                        pos2(split + 1., cy - row.height() / 2.),
                        pos2(rect.right() - 9., cy + row.height() / 2.),
                    );
                    if !ui.is_rect_visible(cell) {
                        continue;
                    }
                    ui.painter().text(
                        pos2(left - 16., cy),
                        Align2::RIGHT_CENTER,
                        (index + 1).to_string(),
                        FontId::monospace(12.),
                        p.soft,
                    );
                    let Some(answer) = self.answers.get(index) else {
                        continue;
                    };
                    let (text, color) = match answer {
                        Ok(t) if t.is_empty() => continue,
                        Ok(t) => (t, p.accent),
                        Err(e) => (e, p.danger),
                    };
                    let hit = ui.interact(cell, ui.id().with((id, index)), Sense::click());
                    if hit.hovered() {
                        ui.painter()
                            .rect_filled(cell, 4., color.gamma_multiply(0.08));
                    }
                    if hit.clicked() {
                        ui.ctx().copy_text(text.clone());
                        copied = true;
                    }
                    hit.on_hover_cursor(CursorIcon::PointingHand)
                        .on_hover_text(format!("{text}\nClick to copy"));
                    let available = right - split - 14.;
                    let mut result_font = font.clone();
                    if answer.is_ok() && text.len() > 10 {
                        let width = ui.fonts_mut(|f| {
                            f.layout_no_wrap(text.clone(), font.clone(), color).size().x
                        });
                        if width > available {
                            result_font.size = (size * available / width - 0.25).max(size.min(13.));
                        }
                    }
                    let mut job = LayoutJob::simple_singleline(
                        text.replace(['\n', '\r'], " "),
                        if answer.is_ok() {
                            result_font
                        } else {
                            FontId::proportional(14.)
                        },
                        color,
                    );
                    job.wrap = egui::text::TextWrapping::truncate_at_width(available);
                    let galley = ui.fonts_mut(|f| f.layout_job(job));
                    let origin = pos2(right - galley.size().x, cy - galley.size().y / 2.);
                    ui.painter().galley(origin, galley, color);
                }
                if copied {
                    self.notify("Copied to clipboard");
                }
            });
    }
    fn dialogs(&mut self, ctx: &Context, p: &Palette) {
        if let Some(i) = self.closing {
            let modal = Modal::new("close".into()).show(ctx, |ui| {
                ui.set_width(330.);
                ui.heading("Save changes?");
                ui.label(format!(
                    "Closing {} will remove this draft from the session.",
                    self.state.notes[i].title
                ));
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() {
                        self.closing = None;
                    }
                    if ui.button("Discard").clicked() {
                        self.state.remove(i);
                        self.switch();
                        self.closing = None;
                    }
                    if ui.button("Save").clicked() {
                        if self.save_file(false) {
                            self.state.remove(i);
                            self.switch();
                        }
                        self.closing = None;
                    }
                });
            });
            if modal.should_close() {
                self.closing = None;
            }
        }
        let Some(mut prefs) = self.prefs.take() else {
            return;
        };
        let mut done = false;
        let modal = Modal::new("settings".into()).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 60.).min(470.));
            ui.horizontal(|ui| {
                ui.heading("Settings");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if tool(ui, "×", "Close settings") {
                        done = true;
                    }
                });
            });
            ScrollArea::vertical()
                .max_height(ctx.content_rect().height() - 115.)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width() - 8.);
                    ui.add_space(6.);
                    ui.strong("Appearance");
                    let mut changed = false;
                    ui.horizontal_wrapped(|ui| {
                        changed |= ui
                            .selectable_value(&mut self.state.dark, false, "Light")
                            .changed();
                        changed |= ui
                            .selectable_value(&mut self.state.dark, true, "Dark")
                            .changed();
                        ui.separator();
                        ui.label("Accent");
                        let color = if self.state.dark {
                            &mut self.state.night_accent
                        } else {
                            &mut self.state.accent
                        };
                        changed |= ui.color_edit_button_srgb(color).changed();
                        if tool(ui, "Reset", "Reset accent") {
                            *color = if self.state.dark {
                                [177, 162, 255]
                            } else {
                                [89, 69, 205]
                            };
                            changed = true;
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        changed |= ui
                            .selectable_value(&mut self.state.mono, true, "Mono")
                            .changed();
                        changed |= ui
                            .selectable_value(&mut self.state.mono, false, "Sans")
                            .changed();
                        changed |= ui
                            .add(
                                Slider::new(&mut self.state.size, 12.0..=26.)
                                    .suffix(" pt")
                                    .step_by(1.),
                            )
                            .changed();
                    });
                    if changed {
                        self.changed();
                    }
                    ui.separator();
                    ui.strong("Exchange rates");
                    ui.checkbox(&mut prefs.online, "Allow online rate updates");
                    ui.small(self.engine.rate_status());
                    ui.separator();
                    ui.strong("Custom units and function plugins");
                    ui.label("Enter one definition per line.");
                    ui.add(
                        TextEdit::multiline(&mut prefs.definitions)
                            .desired_width(f32::INFINITY)
                            .desired_rows(5)
                            .font(TextStyle::Monospace)
                            .hint_text("unit box = 12 kg\nfn double(x) = x * 2"),
                    );
                    if !prefs.error.is_empty() {
                        ui.colored_label(p.danger, &prefs.error);
                    }
                });
            ui.horizontal(|ui| {
                ui.small("Appearance saves instantly.");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Apply settings").clicked() {
                        match self.engine.configure(&prefs.definitions, prefs.online) {
                            Ok(()) => {
                                self.state.definitions = std::mem::take(&mut prefs.definitions);
                                self.state.online = prefs.online;
                                self.changed();
                                done = true;
                            }
                            Err(e) => {
                                prefs.error = e;
                                let _ = self
                                    .engine
                                    .configure(&self.state.definitions, self.state.online);
                            }
                        }
                    }
                });
            });
        });
        if !done && !modal.should_close() {
            self.prefs = Some(prefs);
        } else {
            self.focus = true;
        }
    }
}

// A wrapped paragraph can span multiple visual rows. Its first row owns the result.
fn logical_rows(galley: &Galley) -> impl Iterator<Item = Rect> + '_ {
    galley
        .rows
        .iter()
        .enumerate()
        .filter(|&(i, _)| i == 0 || galley.rows[i - 1].ends_with_newline)
        .map(|(_, row)| row.rect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wrapped_unicode_blank_and_trailing_lines_keep_their_results() {
        let ctx = Context::default();
        let _ = ctx.run(Default::default(), |ctx| {
            let galley = ctx.fonts_mut(|f| {
                f.layout(
                    "π + 123456789012345\n\n42\n".into(),
                    FontId::monospace(20.),
                    Color32::WHITE,
                    55.,
                )
            });
            let rows: Vec<_> = logical_rows(&galley).collect();
            assert_eq!(rows.len(), 4);
            assert!(rows[1].top() > rows[0].bottom());
            assert_eq!(rows[3], galley.rows.last().unwrap().rect());
        });
    }
}
