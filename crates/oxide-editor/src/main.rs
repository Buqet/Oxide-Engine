use eframe::egui::{self, Align, Color32, FontId, Layout, RichText, Stroke, Vec2};

const BG: Color32 = Color32::from_rgb(14, 17, 24);
const PANEL: Color32 = Color32::from_rgb(20, 24, 33);
const PANEL_ALT: Color32 = Color32::from_rgb(25, 30, 41);
const CARD: Color32 = Color32::from_rgb(30, 36, 49);
const BORDER: Color32 = Color32::from_rgb(52, 61, 78);
const TEXT: Color32 = Color32::from_rgb(229, 235, 246);
const MUTED: Color32 = Color32::from_rgb(145, 157, 178);
const ACCENT: Color32 = Color32::from_rgb(92, 177, 255);
const ACCENT_DARK: Color32 = Color32::from_rgb(35, 87, 134);
const GREEN: Color32 = Color32::from_rgb(99, 210, 157);
const ORANGE: Color32 = Color32::from_rgb(245, 177, 91);

#[derive(Debug, Clone)]
struct DialogueLine {
    speaker: String,
    text: String,
}

#[derive(Debug, Clone)]
struct SceneDocument {
    name: String,
    background: String,
    music: String,
    lines: Vec<DialogueLine>,
}

struct EditorApp {
    scenes: Vec<SceneDocument>,
    selected_scene: usize,
    selected_line: Option<usize>,
    project_dirty: bool,
    status: String,
}

impl Default for EditorApp {
    fn default() -> Self {
        Self {
            scenes: vec![SceneDocument {
                name: "forest".to_owned(),
                background: "assets/backgrounds/forest.png".to_owned(),
                music: "assets/audio/calm.opus".to_owned(),
                lines: vec![
                    DialogueLine {
                        speaker: "Анна".to_owned(),
                        text: "Ты опоздал.".to_owned(),
                    },
                    DialogueLine {
                        speaker: "Я".to_owned(),
                        text: "Пробки.".to_owned(),
                    },
                ],
            }],
            selected_scene: 0,
            selected_line: Some(0),
            project_dirty: false,
            status: "Проект готов к работе".to_owned(),
        }
    }
}

impl EditorApp {
    fn active_scene(&self) -> &SceneDocument {
        &self.scenes[self.selected_scene]
    }

    fn active_scene_mut(&mut self) -> &mut SceneDocument {
        &mut self.scenes[self.selected_scene]
    }

    fn mark_dirty(&mut self, status: impl Into<String>) {
        self.project_dirty = true;
        self.status = status.into();
    }

    fn configure_theme(ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(11.0, 7.0);
        style.visuals = egui::Visuals::dark();
        style.visuals.panel_fill = PANEL;
        style.visuals.window_fill = PANEL;
        style.visuals.extreme_bg_color = BG;
        style.visuals.faint_bg_color = PANEL_ALT;
        style.visuals.override_text_color = Some(TEXT);
        style.visuals.widgets.noninteractive.bg_fill = PANEL_ALT;
        style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, MUTED);
        style.visuals.widgets.inactive.bg_fill = CARD;
        style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
        style.visuals.widgets.hovered.bg_fill = ACCENT_DARK;
        style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
        style.visuals.widgets.active.bg_fill = ACCENT;
        style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
        style.visuals.selection.bg_fill = ACCENT_DARK;
        style.visuals.selection.stroke = Stroke::new(1.0, ACCENT);
        ctx.set_style(style);
    }

    fn section_title(ui: &mut egui::Ui, eyebrow: &str, title: &str) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(eyebrow.to_uppercase()).small().color(ACCENT));
            ui.add_space(4.0);
            ui.label(RichText::new(title).strong().size(16.0));
        });
    }

    fn draw_toolbar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("toolbar")
            .exact_height(62.0)
            .frame(
                egui::Frame::none()
                    .fill(PANEL)
                    .inner_margin(egui::Margin::symmetric(18, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new("◈").size(28.0).color(ACCENT));
                    ui.add_space(5.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("OXIDE").strong().size(15.0).color(TEXT));
                        ui.label(RichText::new("VISUAL NOVEL EDITOR").small().color(MUTED));
                    });
                    ui.separator();
                    ui.label(RichText::new("untitled.oxide").color(MUTED));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let status_color = if self.project_dirty { ORANGE } else { GREEN };
                        let status_text = if self.project_dirty {
                            "●  Изменения не сохранены"
                        } else {
                            "●  Сохранено"
                        };
                        ui.label(RichText::new(status_text).small().color(status_color));
                        ui.separator();
                        if ui
                            .add(
                                egui::Button::new(RichText::new("▶  Запустить").strong())
                                    .fill(ACCENT_DARK),
                            )
                            .clicked()
                        {
                            self.status =
                                "Preview runtime будет подключён следующим этапом".to_owned();
                        }
                        if ui.button("Сохранить").clicked() {
                            self.project_dirty = false;
                            self.status =
                                "Сохранение в SOML будет подключено следующим этапом".to_owned();
                        }
                        if ui.button("Новый проект").clicked() {
                            self.status = "Новый проект пока создаётся в памяти".to_owned();
                        }
                    });
                });
            });
    }

    fn draw_scene_tree(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("scene_tree")
            .resizable(true)
            .default_width(245.0)
            .min_width(210.0)
            .frame(
                egui::Frame::none()
                    .fill(PANEL)
                    .inner_margin(egui::Margin::symmetric(14, 16)),
            )
            .show(ctx, |ui| {
                Self::section_title(ui, "Проект", "Содержание");
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("СЦЕНЫ").small().strong().color(MUTED));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{}", self.scenes.len()))
                                .small()
                                .color(ACCENT),
                        );
                    });
                });
                ui.add_space(6.0);
                let mut scene_to_select = None;
                for (index, scene) in self.scenes.iter().enumerate() {
                    let selected = index == self.selected_scene;
                    let response = ui.add_sized(
                        [ui.available_width(), 38.0],
                        egui::SelectableLabel::new(
                            selected,
                            RichText::new(format!("  ◇   {}", scene.name)).size(14.0),
                        ),
                    );
                    if response.clicked() {
                        scene_to_select = Some((index, scene.name.clone()));
                    }
                }
                if let Some((index, name)) = scene_to_select {
                    self.selected_scene = index;
                    self.selected_line = Some(0);
                    self.status = format!("Открыта сцена {}", name);
                }
                ui.add_space(6.0);
                if ui
                    .add_sized(
                        [ui.available_width(), 34.0],
                        egui::Button::new("＋  Новая сцена"),
                    )
                    .clicked()
                {
                    self.scenes.push(SceneDocument {
                        name: format!("scene_{}", self.scenes.len() + 1),
                        background: String::new(),
                        music: String::new(),
                        lines: Vec::new(),
                    });
                    self.selected_scene = self.scenes.len() - 1;
                    self.selected_line = None;
                    self.mark_dirty("Добавлена новая сцена");
                }
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("РЕСУРСЫ").small().strong().color(MUTED));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new("assets/").small().color(MUTED));
                    });
                });
                ui.add_space(8.0);
                for (icon, name) in [("▣", "backgrounds"), ("♙", "characters"), ("♪", "audio")]
                {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(icon).color(ACCENT));
                        ui.label(RichText::new(format!("{name}/")).color(MUTED));
                    });
                }
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.separator();
                    ui.label(RichText::new("SOML project • v0.1.0").small().color(MUTED));
                });
            });
    }

    fn draw_inspector(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("inspector")
            .resizable(true)
            .default_width(300.0)
            .min_width(270.0)
            .frame(
                egui::Frame::none()
                    .fill(PANEL)
                    .inner_margin(egui::Margin::symmetric(16, 16)),
            )
            .show(ctx, |ui| {
                Self::section_title(ui, "Свойства", "Инспектор");
                ui.add_space(14.0);
                let (scene_name, mut background, mut music) = {
                    let scene = self.active_scene();
                    (
                        scene.name.clone(),
                        scene.background.clone(),
                        scene.music.clone(),
                    )
                };
                ui.label(RichText::new("СЦЕНА").small().strong().color(MUTED));
                ui.add_space(4.0);
                ui.label(RichText::new(&scene_name).size(18.0).strong().color(TEXT));
                ui.add_space(14.0);
                ui.label(RichText::new("Визуал").strong());
                ui.add_space(5.0);
                ui.label(RichText::new("Фоновое изображение").small().color(MUTED));
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut background)
                            .hint_text("assets/backgrounds/scene.png"),
                    )
                    .changed()
                {
                    self.active_scene_mut().background = background;
                    self.mark_dirty("Изменён фон сцены");
                }
                ui.add_space(10.0);
                ui.label(RichText::new("Музыка • Ogg Opus").small().color(MUTED));
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut music).hint_text("assets/audio/theme.opus"),
                    )
                    .changed()
                {
                    self.active_scene_mut().music = music;
                    self.mark_dirty("Изменена музыка сцены");
                }
                ui.add_space(18.0);
                ui.separator();
                ui.add_space(12.0);
                if let Some(line_index) = self.selected_line {
                    let line_data = self
                        .active_scene()
                        .lines
                        .get(line_index)
                        .map(|line| (line.speaker.clone(), line.text.clone()));
                    if let Some((mut speaker, mut text)) = line_data {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("РЕПЛИКА").small().strong().color(MUTED));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!("{:02}", line_index + 1)).color(ACCENT),
                                );
                            });
                        });
                        ui.add_space(8.0);
                        ui.label(RichText::new("Персонаж").small().color(MUTED));
                        if ui.text_edit_singleline(&mut speaker).changed() {
                            self.active_scene_mut().lines[line_index].speaker = speaker;
                            self.mark_dirty("Изменён персонаж реплики");
                        }
                        ui.add_space(8.0);
                        ui.label(RichText::new("Текст реплики").small().color(MUTED));
                        if ui
                            .add(
                                egui::TextEdit::multiline(&mut text)
                                    .desired_rows(5)
                                    .hint_text("Введите текст..."),
                            )
                            .changed()
                        {
                            self.active_scene_mut().lines[line_index].text = text;
                            self.mark_dirty("Изменён текст реплики");
                        }
                    }
                } else {
                    ui.label(RichText::new("Выбери реплику на таймлайне").color(MUTED));
                }
            });
    }

    fn draw_preview(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(BG)
                    .inner_margin(egui::Margin::symmetric(18, 16)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    Self::section_title(ui, "Рабочая область", "Preview");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new("16:9").small().color(MUTED));
                        ui.separator();
                        ui.label(
                            RichText::new(format!("Сцена / {}", self.active_scene().name))
                                .small()
                                .color(MUTED),
                        );
                    });
                });
                ui.add_space(12.0);
                let available = ui.available_size();
                let preview_height = (available.y - 205.0).max(250.0);
                let preview_size = Vec2::new(available.x, preview_height);
                let (rect, response) = ui.allocate_exact_size(preview_size, egui::Sense::hover());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 10.0, Color32::from_rgb(21, 29, 43));
                let horizon = rect.top() + rect.height() * 0.57;
                painter.rect_filled(
                    egui::Rect::from_min_max(rect.left_top(), egui::pos2(rect.right(), horizon)),
                    10.0,
                    Color32::from_rgb(48, 76, 108),
                );
                painter.rect_filled(
                    egui::Rect::from_min_max(egui::pos2(rect.left(), horizon), rect.right_bottom()),
                    0.0,
                    Color32::from_rgb(30, 55, 51),
                );
                painter.circle_filled(
                    egui::pos2(
                        rect.left() + rect.width() * 0.79,
                        rect.top() + rect.height() * 0.22,
                    ),
                    rect.height() * 0.085,
                    Color32::from_rgb(248, 210, 133),
                );
                for offset in [0.16, 0.30, 0.44, 0.61, 0.75] {
                    let x = rect.left() + rect.width() * offset;
                    let tree_top = horizon - rect.height() * (0.16 + offset * 0.08);
                    painter.line_segment(
                        [egui::pos2(x, horizon + 5.0), egui::pos2(x, tree_top)],
                        Stroke::new(3.0, Color32::from_rgb(24, 48, 45)),
                    );
                }
                let dialogue_rect = egui::Rect::from_min_max(
                    egui::pos2(rect.left() + 24.0, rect.bottom() - 116.0),
                    egui::pos2(rect.right() - 24.0, rect.bottom() - 24.0),
                );
                painter.rect_filled(dialogue_rect, 8.0, Color32::from_black_alpha(175));
                painter.rect_stroke(
                    dialogue_rect,
                    8.0,
                    Stroke::new(1.0, Color32::from_white_alpha(35)),
                    egui::StrokeKind::Inside,
                );
                let preview_line = self
                    .selected_line
                    .and_then(|index| self.active_scene().lines.get(index));
                if let Some(line) = preview_line {
                    painter.text(
                        dialogue_rect.left_top() + Vec2::new(18.0, 13.0),
                        egui::Align2::LEFT_TOP,
                        &line.speaker,
                        FontId::proportional(15.0),
                        ACCENT,
                    );
                    painter.text(
                        dialogue_rect.left_top() + Vec2::new(18.0, 39.0),
                        egui::Align2::LEFT_TOP,
                        &line.text,
                        FontId::proportional(17.0),
                        TEXT,
                    );
                }
                painter.text(
                    rect.center_top() + Vec2::new(0.0, 18.0),
                    egui::Align2::CENTER_TOP,
                    "OXIDE PREVIEW",
                    FontId::proportional(12.0),
                    Color32::from_white_alpha(145),
                );
                if response.hovered() {
                    painter.rect_stroke(
                        rect,
                        10.0,
                        Stroke::new(1.0, ACCENT),
                        egui::StrokeKind::Inside,
                    );
                }
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("TIMELINE").small().strong().color(MUTED));
                    ui.separator();
                    if ui.button("＋ Реплика").clicked() {
                        self.active_scene_mut().lines.push(DialogueLine {
                            speaker: "Персонаж".to_owned(),
                            text: "Новая реплика".to_owned(),
                        });
                        self.selected_line = Some(self.active_scene().lines.len() - 1);
                        self.mark_dirty("Добавлена реплика");
                    }
                    if ui.button("＋ Выбор").clicked() {
                        self.status = "Меню выбора будет добавлено следующим этапом".to_owned();
                    }
                });
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let lines = self.active_scene().lines.clone();
                        for (index, line) in lines.iter().enumerate() {
                            let selected = self.selected_line == Some(index);
                            let card = egui::Frame::none()
                                .fill(if selected { ACCENT_DARK } else { CARD })
                                .stroke(Stroke::new(1.0, if selected { ACCENT } else { BORDER }))
                                .rounding(7.0)
                                .inner_margin(egui::Margin::symmetric(12, 8));
                            let response = card.show(ui, |ui| {
                                ui.set_min_width(150.0);
                                ui.label(
                                    RichText::new(format!("{:02}  {}", index + 1, line.speaker))
                                        .small()
                                        .color(if selected { TEXT } else { ACCENT }),
                                );
                                ui.label(RichText::new(&line.text).size(13.0).color(TEXT));
                            });
                            if response.response.interact(egui::Sense::click()).clicked() {
                                self.selected_line = Some(index);
                            }
                        }
                    });
                });
            });
    }

    fn draw_console(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("console")
            .resizable(false)
            .exact_height(32.0)
            .frame(
                egui::Frame::none()
                    .fill(PANEL)
                    .inner_margin(egui::Margin::symmetric(16, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("●").color(GREEN));
                    ui.label(RichText::new("СИСТЕМА").small().strong().color(MUTED));
                    ui.separator();
                    ui.label(RichText::new(&self.status).small().color(TEXT));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new("oxide-core  •  SOML").small().color(MUTED));
                    });
                });
            });
    }
}

impl eframe::App for EditorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        Self::configure_theme(ctx);
        self.draw_toolbar(ctx);
        self.draw_scene_tree(ctx);
        self.draw_inspector(ctx);
        self.draw_console(ctx);
        self.draw_preview(ctx);
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Oxide Editor — Visual Novel Studio")
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([1000.0, 650.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Oxide Editor",
        options,
        Box::new(|_creation_context| Ok(Box::new(EditorApp::default()))),
    )
}
