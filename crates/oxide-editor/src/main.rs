use eframe::egui::{self, Color32, RichText, Stroke, Vec2};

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
            status: "Готово. Проект ещё не сохранён.".to_owned(),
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

    fn draw_toolbar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading(RichText::new("Oxide Editor").strong());
                ui.separator();
                if ui.button("Новый проект").clicked() {
                    self.status = "Новый проект пока создаётся в памяти.".to_owned();
                }
                if ui.button("Сохранить").clicked() {
                    self.project_dirty = false;
                    self.status = "Сохранение будет подключено к SOML следующим этапом.".to_owned();
                }
                if ui.button("▶ Запустить").clicked() {
                    self.status =
                        "Preview runtime будет подключён к oxide-core следующим этапом.".to_owned();
                }
                ui.separator();
                ui.label(if self.project_dirty {
                    "● Есть несохранённые изменения"
                } else {
                    "● Сохранено"
                });
            });
        });
    }

    fn draw_scene_tree(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("scene_tree")
            .resizable(true)
            .default_width(220.0)
            .show(ctx, |ui| {
                ui.heading("Проект");
                ui.collapsing("Сцены", |ui| {
                    for (index, scene) in self.scenes.iter().enumerate() {
                        let selected = index == self.selected_scene;
                        if ui
                            .selectable_label(selected, format!("▸ {}", scene.name))
                            .clicked()
                        {
                            self.selected_scene = index;
                            self.selected_line = Some(0);
                            self.status = format!("Открыта сцена {}", scene.name);
                        }
                    }
                    if ui.button("+ Новая сцена").clicked() {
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
                });
                ui.collapsing("Ресурсы", |ui| {
                    ui.label("▸ backgrounds/");
                    ui.label("▸ characters/");
                    ui.label("▸ audio/");
                });
                ui.add_space(12.0);
                ui.label(RichText::new("Формат проекта").small().weak());
                ui.label("SOML + assets/");
            });
    }

    fn draw_inspector(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("inspector")
            .resizable(true)
            .default_width(280.0)
            .show(ctx, |ui| {
                ui.heading("Инспектор");
                ui.separator();
                let (scene_name, mut background, mut music) = {
                    let scene = self.active_scene();
                    (
                        scene.name.clone(),
                        scene.background.clone(),
                        scene.music.clone(),
                    )
                };
                ui.label(RichText::new(format!("Сцена: {}", scene_name)).strong());
                ui.add_space(8.0);

                ui.label("Фон");
                if ui.text_edit_singleline(&mut background).changed() {
                    self.active_scene_mut().background = background;
                    self.mark_dirty("Изменён фон сцены");
                }

                ui.label("Музыка (Opus)");
                if ui.text_edit_singleline(&mut music).changed() {
                    self.active_scene_mut().music = music;
                    self.mark_dirty("Изменена музыка сцены");
                }

                ui.separator();
                if let Some(line_index) = self.selected_line {
                    let line_data = self
                        .active_scene()
                        .lines
                        .get(line_index)
                        .map(|line| (line.speaker.clone(), line.text.clone()));
                    if let Some((mut speaker, mut text)) = line_data {
                        ui.label(RichText::new(format!("Реплика #{}", line_index + 1)).strong());
                        ui.label("Персонаж");
                        if ui.text_edit_singleline(&mut speaker).changed() {
                            self.active_scene_mut().lines[line_index].speaker = speaker;
                            self.mark_dirty("Изменён персонаж реплики");
                        }
                        ui.label("Текст");
                        if ui.text_edit_multiline(&mut text).changed() {
                            self.active_scene_mut().lines[line_index].text = text;
                            self.mark_dirty("Изменён текст реплики");
                        }
                    }
                } else {
                    ui.label("Выбери реплику в таймлайне.");
                }
            });
    }

    fn draw_preview(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Preview");
            ui.label(RichText::new(format!("Сцена: {}", self.active_scene().name)).weak());
            ui.add_space(8.0);

            let available = ui.available_size();
            let preview_height = (available.y - 190.0).max(240.0);
            let preview_size = Vec2::new(available.x, preview_height);
            let (rect, response) = ui.allocate_exact_size(preview_size, egui::Sense::hover());
            let painter = ui.painter_at(rect);

            painter.rect_filled(rect, 6.0, Color32::from_rgb(22, 28, 43));
            let horizon = rect.top() + rect.height() * 0.58;
            painter.rect_filled(
                egui::Rect::from_min_max(rect.left_top(), egui::pos2(rect.right(), horizon)),
                0.0,
                Color32::from_rgb(49, 76, 109),
            );
            painter.rect_filled(
                egui::Rect::from_min_max(egui::pos2(rect.left(), horizon), rect.right_bottom()),
                0.0,
                Color32::from_rgb(33, 49, 46),
            );
            painter.circle_filled(
                egui::pos2(
                    rect.left() + rect.width() * 0.78,
                    rect.top() + rect.height() * 0.24,
                ),
                rect.height() * 0.09,
                Color32::from_rgb(245, 208, 126),
            );
            painter.text(
                rect.center_top() + Vec2::new(0.0, 18.0),
                egui::Align2::CENTER_TOP,
                "Игровой preview",
                egui::FontId::proportional(20.0),
                Color32::from_white_alpha(210),
            );
            if response.hovered() {
                painter.rect_stroke(
                    rect,
                    6.0,
                    Stroke::new(1.0_f32, Color32::from_rgb(93, 177, 255)),
                    egui::StrokeKind::Inside,
                );
            }

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Timeline").strong());
                if ui.button("+ Реплика").clicked() {
                    self.active_scene_mut().lines.push(DialogueLine {
                        speaker: "Персонаж".to_owned(),
                        text: "Новая реплика".to_owned(),
                    });
                    self.selected_line = Some(self.active_scene().lines.len() - 1);
                    self.mark_dirty("Добавлена реплика");
                }
                if ui.button("+ Выбор").clicked() {
                    self.status =
                        "Меню выбора будет добавлено в модель Line следующим этапом.".to_owned();
                }
            });
            egui::ScrollArea::horizontal().show(ui, |ui| {
                ui.horizontal(|ui| {
                    let lines = self.active_scene().lines.clone();
                    for (index, line) in lines.iter().enumerate() {
                        let selected = self.selected_line == Some(index);
                        let label = format!("{}: {}", index + 1, line.text);
                        if ui.selectable_label(selected, label).clicked() {
                            self.selected_line = Some(index);
                        }
                    }
                });
            });
        });
    }

    fn draw_console(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("console")
            .resizable(true)
            .default_height(74.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("События").strong());
                    ui.separator();
                    ui.label(&self.status);
                });
            });
    }
}

impl eframe::App for EditorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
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
            .with_title("Oxide Editor")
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
