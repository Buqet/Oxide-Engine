use std::{collections::BTreeMap, fs, path::PathBuf, time::Instant};

use eframe::egui::{self, Align, Color32, FontId, Layout, RichText, Stroke, Vec2};
use oxide_core::{Character, EditorData, Line, MenuChoice, Scenario, Scene};

// Палитра перенесена из Makepad-концепта app.rs: почти чёрный фон,
// графитовые панели и один акцент — белый.
const BG: Color32 = Color32::from_rgb(10, 10, 10);
const PANEL: Color32 = Color32::from_rgb(17, 17, 17);
const PANEL_ALT: Color32 = Color32::from_rgb(24, 24, 24);
const CARD: Color32 = Color32::from_rgb(24, 24, 24);
const BORDER: Color32 = Color32::from_rgb(38, 38, 38);
const TEXT: Color32 = Color32::from_rgb(245, 245, 245);
const MUTED: Color32 = Color32::from_rgb(163, 163, 163);
const ACCENT: Color32 = Color32::from_rgb(245, 245, 245);
const ACCENT_DARK: Color32 = Color32::from_rgb(58, 58, 58);
const GREEN: Color32 = Color32::from_rgb(245, 245, 245);
const ORANGE: Color32 = Color32::from_rgb(190, 190, 190);

#[derive(Debug, Clone)]
struct DialogueLine {
    speaker: String,
    text: String,
    menu: Option<Vec<MenuChoice>>,
}

#[derive(Debug, Clone)]
struct SceneDocument {
    name: String,
    background: String,
    music: String,
    next_scene: String,
    lines: Vec<DialogueLine>,
}

#[derive(Debug, Clone)]
struct ProjectAsset {
    relative_path: String,
    kind: &'static str,
}

struct ProjectSetup {
    icon: String,
    name: String,
    folder: String,
    error: String,
}

struct ProjectState {
    icon: String,
    name: String,
    start: String,
    characters: BTreeMap<String, Character>,
    selected_character: Option<String>,
    folder: PathBuf,
    scenes: Vec<SceneDocument>,
    scene_positions: BTreeMap<String, [f32; 2]>,
    assets: Vec<ProjectAsset>,
    selected_scene: usize,
    selected_line: Option<usize>,
    dirty: bool,
    status: String,
    playing: bool,
    playback_index: usize,
    playback_elapsed: f32,
    last_tick: Instant,
}

struct EditorApp {
    setup: ProjectSetup,
    project: Option<ProjectState>,
    show_project_form: bool,
    graph_mode: bool,
    graph_zoom: f32,
    graph_pan: Vec2,
}

impl Default for EditorApp {
    fn default() -> Self {
        Self {
            setup: ProjectSetup {
                icon: String::new(),
                name: String::new(),
                folder: String::new(),
                error: String::new(),
            },
            project: None,
            show_project_form: false,
            graph_mode: false,
            graph_zoom: 1.0,
            graph_pan: Vec2::ZERO,
        }
    }
}

impl EditorApp {
    fn configure_theme(ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = Vec2::new(8.0, 6.0);
        style.spacing.button_padding = Vec2::new(12.0, 7.0);
        style.visuals = egui::Visuals::dark();
        style.visuals.panel_fill = PANEL;
        style.visuals.window_fill = PANEL;
        style.visuals.extreme_bg_color = BG;
        style.visuals.faint_bg_color = PANEL_ALT;
        style.visuals.override_text_color = Some(TEXT);
        style.visuals.widgets.noninteractive.bg_fill = PANEL_ALT;
        style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, MUTED);
        style.visuals.widgets.inactive.bg_fill = CARD;
        style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
        style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(34, 34, 34);
        style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
        style.visuals.widgets.active.bg_fill = TEXT;
        style.visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, BG);
        style.visuals.selection.bg_fill = Color32::from_rgb(48, 48, 48);
        style.visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
        ctx.set_style(style);
    }

    fn section_title(ui: &mut egui::Ui, eyebrow: &str, title: &str) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(eyebrow.to_uppercase()).small().color(MUTED));
            ui.add_space(4.0);
            ui.label(RichText::new(title).strong().size(16.0));
        });
    }

    fn project_icon(ui: &mut egui::Ui) {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(56.0), egui::Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 6.0, BG);
        painter.rect_stroke(
            rect,
            6.0,
            Stroke::new(1.0_f32, BORDER),
            egui::StrokeKind::Inside,
        );
        painter.circle_stroke(rect.center(), 11.0, Stroke::new(2.0_f32, TEXT));
        painter.circle_filled(rect.center(), 3.0, TEXT);
    }

    fn setup_screen(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                ctx.set_cursor_icon(egui::CursorIcon::Default);
                let available = ctx.viewport_rect().size();
                ui.set_min_size(available);
                let background_rect = egui::Rect::from_min_size(ui.max_rect().min, available);
                egui::Image::new(egui::include_image!(
                    "../resources/start-background.png"
                ))
                .fit_to_exact_size(background_rect.size())
                .tint(Color32::from_white_alpha(92))
                .paint_at(ui, background_rect);
                ui.painter_at(background_rect).rect_filled(
                    background_rect,
                    0.0,
                    Color32::from_black_alpha(178),
                );
                let library_width = 560.0_f32.min(available.x * 0.48);
                let brand_width = (available.x - library_width - 1.0).max(0.0);
                let brand_rect = egui::Rect::from_min_size(
                    background_rect.min,
                    Vec2::new(brand_width, available.y),
                );
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(brand_rect), |ui| {
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                            ui.add_space(((available.y - 330.0) * 0.5).max(0.0));
                            ui.horizontal(|ui| {
                                ui.add_space(82.0);
                                ui.vertical(|ui| {
                                    ui.add(
                                        egui::Image::new(egui::include_image!("../resources/icon.png"))
                                            .fit_to_exact_size(Vec2::splat(96.0)),
                                    );
                                    ui.add_space(16.0);
                                    ui.label(RichText::new("O X I D E").strong().size(50.0).color(TEXT));
                                    ui.label(
                                        RichText::new("V I S U A L   N O V E L   S T U D I O")
                                            .size(10.0)
                                            .color(MUTED),
                                    );
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new(
                                            "Собирайте визуальные новеллы из сцен, реплик и\nвыборов. Весь сюжет виден на одном графе.",
                                        )
                                        .size(14.0)
                                        .color(MUTED),
                                    );
                                    ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    if ui
                                        .add_sized(
                                            [170.0, 52.0],
                                            egui::Button::new(RichText::new("Новый проект").color(BG))
                                            .fill(TEXT),
                                        )
                                        .clicked()
                                    {
                                        self.setup.error.clear();
                                        self.setup.name = "Новая новелла".to_owned();
                                        self.show_project_form = true;
                                    }
                                    if ui
                                        .add_sized([170.0, 52.0], egui::Button::new("Открыть проект…"))
                                        .clicked()
                                    {
                                        self.setup.error.clear();
                                        self.show_project_form = true;
                                    }
                                });
                                ui.add_space(6.0);
                                ui.label(RichText::new("SOML • oxide-core").monospace().small().color(MUTED));
                                });
                            });
                    });
                });
                let library_rect = egui::Rect::from_min_size(
                    background_rect.min + Vec2::new(brand_width + 1.0, 0.0),
                    Vec2::new(library_width, available.y),
                );
                    ui.painter_at(library_rect).rect_filled(
                        library_rect,
                        0.0,
                        Color32::from_rgba_premultiplied(17, 17, 17, 214),
                    );
                    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(library_rect), |ui| {
                        ui.with_layout(Layout::top_down(Align::Min), |ui| {
                            ui.add_space(56.0);
                            ui.horizontal(|ui| {
                                ui.add_space(40.0);
                                ui.vertical(|ui| {
                                    ui.label(RichText::new("НЕДАВНИЕ ПРОЕКТЫ").small().strong().color(MUTED));
                            ui.add_space(12.0);
                            for (name, path, when) in [
                                ("Лес без названия", "~/novels/forest/project.soml", "сегодня"),
                                ("Письма к Анне", "~/novels/letters/project.soml", "вчера"),
                                ("Тихий причал", "~/novels/pier/project.soml", "3 дня назад"),
                            ] {
                                egui::Frame::NONE
                                    .fill(CARD)
                                    .stroke(Stroke::new(1.0_f32, BORDER))
                                    .corner_radius(8.0)
                                    .inner_margin(10.0)
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            Self::project_icon(ui);
                                            ui.add_space(2.0);
                                            ui.allocate_ui_with_layout(
                                                Vec2::new(ui.available_width() - 70.0, 56.0),
                                                Layout::centered_and_justified(egui::Direction::TopDown),
                                                |ui| {
                                                    ui.vertical(|ui| {
                                                        ui.label(RichText::new(name).size(12.0).color(TEXT));
                                                        ui.label(RichText::new(path).monospace().small().color(MUTED));
                                                    });
                                                },
                                            );
                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                ui.label(RichText::new(when).monospace().small().color(MUTED));
                                            });
                                        });
                                    });
                                ui.add_space(12.0);
                            }
                            ui.add_space(4.0);
                            ui.label(RichText::new("ШАБЛОНЫ").small().strong().color(MUTED));
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                for (title, description) in [
                                    ("Пустой проект", "Одна сцена и один персонаж."),
                                    ("Новелла с выбором", "Три сцены и ветвление на двоих."),
                                ] {
                                    egui::Frame::NONE
                                        .fill(CARD)
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .corner_radius(8.0)
                                        .inner_margin(14.0)
                                        .show(ui, |ui| {
                                            ui.set_min_size(Vec2::new(205.0, 112.0));
                                            ui.vertical(|ui| {
                                                ui.label(RichText::new(title).size(11.0).color(TEXT));
                                                ui.add_space(8.0);
                                                ui.label(RichText::new(description).small().color(MUTED));
                                            });
                                        });
                                }
                            });
                                });
                            });
                        });
                    });
            });

        if self.show_project_form && self.project.is_none() {
            let mut form_open = true;
            egui::Window::new("Проект")
                .open(&mut form_open)
                .collapsible(false)
                .resizable(false)
                .default_width(520.0)
                .frame(
                    egui::Frame::NONE
                        .fill(PANEL)
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .corner_radius(8.0)
                        .inner_margin(20.0),
                )
                .show(ctx, |ui| {
                    Self::section_title(ui, "Проект", "Создать или открыть");
                    ui.add_space(12.0);
                    ui.label(RichText::new("Название").small().color(MUTED));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.setup.name).hint_text("Моя новелла"),
                    );
                    ui.add_space(8.0);
                    ui.label(RichText::new("Папка проекта").small().color(MUTED));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.setup.folder)
                            .hint_text("~/novels/my-novel"),
                    );
                    ui.add_space(8.0);
                    ui.label(RichText::new("Иконка проекта").small().color(MUTED));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.setup.icon)
                            .hint_text("assets/icon.png — необязательно"),
                    );
                    if !self.setup.error.is_empty() {
                        ui.add_space(6.0);
                        ui.colored_label(ORANGE, &self.setup.error);
                    }
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add_sized(
                                [ui.available_width() * 0.5 - 4.0, 36.0],
                                egui::Button::new(RichText::new("Создать проект").color(BG))
                                    .fill(TEXT),
                            )
                            .clicked()
                        {
                            self.create_project();
                        }
                        if ui
                            .add_sized(
                                [ui.available_width(), 36.0],
                                egui::Button::new("Открыть project.soml"),
                            )
                            .clicked()
                        {
                            self.open_project();
                        }
                    });
                });
            if !form_open || self.project.is_some() {
                self.show_project_form = false;
            }
        }
    }

    fn scan_assets(folder: &PathBuf) -> Vec<ProjectAsset> {
        fn visit(root: &PathBuf, current: &PathBuf, result: &mut Vec<ProjectAsset>) {
            let Ok(entries) = fs::read_dir(current) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.file_name().is_some_and(|name| name == "target") {
                    continue;
                }
                if path.is_dir() {
                    visit(root, &path, result);
                } else if let Ok(relative) = path.strip_prefix(root) {
                    let extension = path
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    let kind = match extension.as_str() {
                        "png" | "jpg" | "jpeg" | "webp" => "IMAGE",
                        "opus" => "OPUS",
                        "soml" => "SOML",
                        _ => "FILE",
                    };
                    result.push(ProjectAsset {
                        relative_path: relative.to_string_lossy().replace('\\', "/"),
                        kind,
                    });
                }
            }
        }
        let mut result = Vec::new();
        visit(folder, folder, &mut result);
        result.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
        result
    }

    fn process_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|input| input.raw.dropped_files.clone());
        if dropped.is_empty() {
            return;
        }
        let Some(project) = self.project.as_mut() else {
            return;
        };
        let assets_dir = project.folder.join("assets");
        let _ = fs::create_dir_all(&assets_dir);
        for file in dropped {
            let Some(source) = file.path else {
                continue;
            };
            let Some(name) = source.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            let extension = source
                .extension()
                .and_then(|ext| ext.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let destination = assets_dir.join(name);
            let relative = format!("assets/{name}");
            let result = if source.starts_with(&project.folder) {
                Ok(())
            } else {
                fs::copy(&source, &destination).map(|_| ())
            };
            match result {
                Ok(()) => {
                    if matches!(extension.as_str(), "png" | "jpg" | "jpeg" | "webp") {
                        if let Some(scene) = project.scenes.get_mut(project.selected_scene) {
                            scene.background = relative.clone();
                        }
                    } else if extension == "opus" {
                        if let Some(scene) = project.scenes.get_mut(project.selected_scene) {
                            scene.music = relative.clone();
                        }
                    }
                    project.status = format!("Добавлен файл: {relative}");
                    project.dirty = true;
                }
                Err(error) => project.status = format!("Не удалось добавить {name}: {error}"),
            }
        }
        project.assets = Self::scan_assets(&project.folder);
    }

    fn tick_player(&mut self, ctx: &egui::Context) {
        let Some(project) = self.project.as_mut() else {
            return;
        };
        let now = Instant::now();
        let delta = now
            .duration_since(project.last_tick)
            .as_secs_f32()
            .min(0.25);
        project.last_tick = now;
        if !project.playing {
            return;
        }
        project.playback_elapsed += delta;
        if project.playback_elapsed >= 2.8 {
            project.playback_elapsed = 0.0;
            let line_count = project
                .scenes
                .get(project.selected_scene)
                .map(|scene| scene.lines.len())
                .unwrap_or(0);
            if project.playback_index + 1 < line_count {
                project.playback_index += 1;
                project.selected_line = Some(project.playback_index);
            } else {
                project.playing = false;
                project.status = "Проигрывание сцены завершено".to_owned();
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }

    fn create_project(&mut self) {
        let name = self.setup.name.trim().to_owned();
        let folder_text = self.setup.folder.trim().to_owned();
        if name.is_empty() {
            self.setup.error = "Укажи название проекта".to_owned();
            return;
        }
        if folder_text.is_empty() {
            self.setup.error = "Укажи папку проекта".to_owned();
            return;
        }
        let folder = PathBuf::from(folder_text);
        if let Err(error) = fs::create_dir_all(&folder) {
            self.setup.error = format!("Не удалось создать папку: {error}");
            return;
        }
        self.project = Some(ProjectState {
            icon: self.setup.icon.trim().to_owned(),
            name,
            start: String::new(),
            characters: BTreeMap::new(),
            selected_character: None,
            folder: folder.clone(),
            scenes: Vec::new(),
            scene_positions: BTreeMap::new(),
            assets: Self::scan_assets(&folder),
            selected_scene: 0,
            selected_line: None,
            dirty: true,
            status: "Пустой проект создан".to_owned(),
            playing: false,
            playback_index: 0,
            playback_elapsed: 0.0,
            last_tick: Instant::now(),
        });
        self.save_project();
    }

    fn open_project(&mut self) {
        let folder_text = self.setup.folder.trim().to_owned();
        if folder_text.is_empty() {
            self.setup.error = "Укажи папку проекта".to_owned();
            return;
        }
        let folder = PathBuf::from(folder_text);
        let file = folder.join("project.soml");
        let source = match fs::read_to_string(&file) {
            Ok(source) => source,
            Err(error) => {
                self.setup.error = format!("Не удалось открыть {}: {error}", file.display());
                return;
            }
        };
        match Scenario::from_soml(&source) {
            Ok(scenario) => {
                let scenes = scenario
                    .scenes
                    .into_iter()
                    .map(|(name, scene)| SceneDocument {
                        name,
                        background: scene.background.unwrap_or_default(),
                        music: scene.music.unwrap_or_default(),
                        next_scene: scene.next.unwrap_or_default(),
                        lines: scene
                            .lines
                            .into_iter()
                            .filter_map(|line| match line {
                                Line::Dialogue { who, text } => Some(DialogueLine {
                                    speaker: who.unwrap_or_default(),
                                    text,
                                    menu: None,
                                }),
                                Line::Menu { menu } => Some(DialogueLine {
                                    speaker: String::new(),
                                    text: String::new(),
                                    menu: Some(menu),
                                }),
                            })
                            .collect(),
                    })
                    .collect::<Vec<_>>();
                self.project = Some(ProjectState {
                    icon: scenario.icon.unwrap_or_default(),
                    name: if scenario.title.is_empty() {
                        "Без названия".to_owned()
                    } else {
                        scenario.title
                    },
                    start: scenario.start,
                    characters: scenario.characters,
                    selected_character: None,
                    assets: Self::scan_assets(&folder),
                    scene_positions: scenario.editor.scene_positions,
                    folder,
                    scenes,
                    selected_scene: 0,
                    selected_line: None,
                    dirty: false,
                    status: "Проект загружен из project.soml".to_owned(),
                    playing: false,
                    playback_index: 0,
                    playback_elapsed: 0.0,
                    last_tick: Instant::now(),
                });
                self.setup.error.clear();
            }
            Err(error) => self.setup.error = format!("Ошибка SOML: {error}"),
        }
    }

    fn save_project(&mut self) {
        let Some(project) = self.project.as_mut() else {
            return;
        };
        let scenario = Self::scenario_from_project(project);
        let file = project.folder.join("project.soml");
        match scenario
            .to_soml()
            .and_then(|source| fs::write(&file, source).map_err(oxide_core::ScenarioError::Io))
        {
            Ok(()) => {
                project.dirty = false;
                project.status = format!("Сохранено: {}", file.display());
            }
            Err(error) => project.status = format!("Ошибка сохранения: {error}"),
        }
    }

    fn scenario_from_project(project: &ProjectState) -> Scenario {
        let mut scenes = BTreeMap::new();
        for scene in &project.scenes {
            scenes.insert(
                scene.name.clone(),
                Scene {
                    background: (!scene.background.is_empty()).then(|| scene.background.clone()),
                    music: (!scene.music.is_empty()).then(|| scene.music.clone()),
                    next: (!scene.next_scene.is_empty()).then(|| scene.next_scene.clone()),
                    lines: scene
                        .lines
                        .iter()
                        .map(|line| match &line.menu {
                            Some(menu) => Line::Menu { menu: menu.clone() },
                            None => Line::Dialogue {
                                who: (!line.speaker.is_empty()).then(|| line.speaker.clone()),
                                text: line.text.clone(),
                            },
                        })
                        .collect(),
                },
            );
        }
        Scenario {
            title: project.name.clone(),
            start: if project.start.is_empty() {
                project
                    .scenes
                    .first()
                    .map(|scene| scene.name.clone())
                    .unwrap_or_default()
            } else {
                project.start.clone()
            },
            icon: (!project.icon.is_empty()).then(|| project.icon.clone()),
            characters: project.characters.clone(),
            scenes,
            editor: EditorData {
                scene_positions: project.scene_positions.clone(),
            },
        }
    }

    fn active_scene(&self) -> Option<&SceneDocument> {
        self.project
            .as_ref()?
            .scenes
            .get(self.project.as_ref()?.selected_scene)
    }

    fn active_scene_mut(&mut self) -> Option<&mut SceneDocument> {
        let project = self.project.as_mut()?;
        project.scenes.get_mut(project.selected_scene)
    }

    fn draw_toolbar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("toolbar")
            .exact_height(62.0)
            .frame(
                egui::Frame::NONE
                    .fill(PANEL)
                    .inner_margin(egui::Margin::symmetric(18, 10)),
            )
            .show(ctx, |ui| {
                let Some(project) = self.project.as_ref() else {
                    return;
                };
                let project_name = project.name.clone();
                let project_folder = project.folder.to_string_lossy().to_string();
                let project_dirty = project.dirty;
                let project_playing = project.playing;
                let graph_mode = self.graph_mode;
                let mut save_clicked = false;
                let mut close_clicked = false;
                let mut run_clicked = false;
                let mut graph_clicked = false;
                ui.horizontal_centered(|ui| {
                    ui.add(
                        egui::Image::new(egui::include_image!("../resources/icon.png"))
                            .fit_to_exact_size(Vec2::splat(32.0)),
                    );
                    ui.add_space(5.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("OXIDE").strong().size(15.0));
                        ui.label(RichText::new(project_name).small().color(MUTED));
                    });
                    ui.separator();
                    ui.label(RichText::new(project_folder).small().color(MUTED));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let status_color = if project_dirty { ORANGE } else { GREEN };
                        ui.label(
                            RichText::new(if project_dirty {
                                "●  Не сохранено"
                            } else {
                                "●  Сохранено"
                            })
                            .small()
                            .color(status_color),
                        );
                        ui.separator();
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(if project_playing {
                                        "⏸  Пауза"
                                    } else {
                                        "▶  Играть"
                                    })
                                    .strong(),
                                )
                                .fill(ACCENT_DARK),
                            )
                            .clicked()
                        {
                            run_clicked = true;
                        }
                        if ui
                            .button(if graph_mode {
                                "▦  Сцены"
                            } else {
                                "⌘  Граф"
                            })
                            .clicked()
                        {
                            graph_clicked = true;
                        }
                        if ui.button("Сохранить").clicked() {
                            save_clicked = true;
                        }
                        if ui.button("Закрыть проект").clicked() {
                            close_clicked = true;
                        }
                    });
                });
                if run_clicked {
                    if let Some(project) = self.project.as_mut() {
                        if project.scenes.is_empty() {
                            project.status = "Сначала создай сцену".to_owned();
                        } else {
                            let validation_errors = Self::scenario_from_project(project).validate();
                            if let Some(error) = validation_errors.first() {
                                project.playing = false;
                                project.status = format!("Нельзя запустить сценарий: {error}");
                            } else {
                                project.playing = !project.playing;
                                if project.playing {
                                    project.playback_index = project.selected_line.unwrap_or(0);
                                    project.playback_elapsed = 0.0;
                                    project.selected_line = Some(project.playback_index);
                                    project.status = "Проигрывание сцены запущено".to_owned();
                                } else {
                                    project.status = "Проигрывание приостановлено".to_owned();
                                }
                            }
                        }
                    }
                }
                if save_clicked {
                    self.save_project();
                }
                if close_clicked {
                    self.project = None;
                    self.setup.error.clear();
                }
                if graph_clicked {
                    self.graph_mode = !self.graph_mode;
                }
            });
    }

    fn draw_scene_tree(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("scene_tree")
            .resizable(true)
            .default_width(245.0)
            .min_width(210.0)
            .frame(
                egui::Frame::NONE
                    .fill(PANEL)
                    .inner_margin(egui::Margin::symmetric(14, 16)),
            )
            .show(ctx, |ui| {
                let Some(project) = self.project.as_mut() else {
                    return;
                };
                Self::section_title(ui, "Проект", "Содержание");
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("СЦЕНЫ").small().strong().color(MUTED));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(project.scenes.len().to_string())
                                .small()
                                .color(ACCENT),
                        );
                    });
                });
                ui.add_space(6.0);
                let mut selected = None;
                for (index, scene) in project.scenes.iter().enumerate() {
                    if ui
                        .add_sized(
                            [ui.available_width(), 38.0],
                            egui::Button::selectable(
                                index == project.selected_scene,
                                RichText::new(format!("  ◇   {}", scene.name)).size(14.0),
                            ),
                        )
                        .clicked()
                    {
                        selected = Some(index);
                    }
                }
                if let Some(index) = selected {
                    project.selected_scene = index;
                    project.selected_line = None;
                    project.playing = false;
                    project.playback_index = 0;
                    project.playback_elapsed = 0.0;
                }
                ui.add_space(6.0);
                if ui
                    .add_sized(
                        [ui.available_width(), 34.0],
                        egui::Button::new("＋  Новая сцена"),
                    )
                    .clicked()
                {
                    let index = project.scenes.len() + 1;
                    project.scenes.push(SceneDocument {
                        name: format!("scene_{index}"),
                        background: String::new(),
                        music: String::new(),
                        next_scene: String::new(),
                        lines: Vec::new(),
                    });
                    project.selected_scene = project.scenes.len() - 1;
                    project.selected_line = None;
                    project.dirty = true;
                    project.status = "Добавлена новая сцена".to_owned();
                }
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("ПЕРСОНАЖИ").small().strong().color(MUTED));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(project.characters.len().to_string())
                                .small()
                                .color(ACCENT),
                        );
                    });
                });
                ui.add_space(6.0);
                let character_names = project.characters.keys().cloned().collect::<Vec<_>>();
                for character_id in &character_names {
                    if ui
                        .add_sized(
                            [ui.available_width(), 30.0],
                            egui::Button::selectable(
                                project.selected_character.as_deref() == Some(character_id),
                                RichText::new(format!("  ●   {character_id}")).size(13.0),
                            ),
                        )
                        .clicked()
                    {
                        project.selected_character = Some(character_id.clone());
                    }
                }
                ui.horizontal(|ui| {
                    if ui.button("＋ Персонаж").clicked() {
                        let mut index = project.characters.len() + 1;
                        let character_id = loop {
                            let candidate = format!("character_{index}");
                            if !project.characters.contains_key(&candidate) {
                                break candidate;
                            }
                            index += 1;
                        };
                        project.characters.insert(
                            character_id.clone(),
                            Character {
                                name: "Новый персонаж".to_owned(),
                                color: Some(0xFFFFFF),
                            },
                        );
                        project.selected_character = Some(character_id);
                        project.dirty = true;
                        project.status = "Добавлен персонаж".to_owned();
                    }
                    if project.selected_character.is_some() && ui.button("Удалить").clicked()
                    {
                        if let Some(character_id) = project.selected_character.take() {
                            project.characters.remove(&character_id);
                            project.dirty = true;
                            project.status = "Удалён персонаж".to_owned();
                        }
                    }
                });
                if let Some(selected_character) = project.selected_character.clone() {
                    if let Some(character) = project.characters.get(&selected_character).cloned() {
                        let mut character_id = selected_character.clone();
                        let mut character_name = character.name;
                        let mut character_color = character
                            .color
                            .map(|value| format!("{value:06X}"))
                            .unwrap_or_else(|| "FFFFFF".to_owned());
                        ui.add_space(6.0);
                        ui.label(RichText::new("ID персонажа").small().color(MUTED));
                        let id_changed = ui.text_edit_singleline(&mut character_id).changed();
                        ui.label(RichText::new("Имя").small().color(MUTED));
                        let name_changed = ui.text_edit_singleline(&mut character_name).changed();
                        ui.label(RichText::new("Цвет RRGGBB").small().color(MUTED));
                        let color_changed = ui.text_edit_singleline(&mut character_color).changed();
                        if id_changed || name_changed || color_changed {
                            let new_id = character_id.trim().to_owned();
                            if !new_id.is_empty()
                                && (new_id == selected_character
                                    || !project.characters.contains_key(&new_id))
                            {
                                if new_id != selected_character {
                                    for scene in &mut project.scenes {
                                        for line in &mut scene.lines {
                                            if line.menu.is_none()
                                                && line.speaker == selected_character
                                            {
                                                line.speaker = new_id.clone();
                                            }
                                        }
                                    }
                                }
                                project.characters.remove(&selected_character);
                                project.characters.insert(
                                    new_id.clone(),
                                    Character {
                                        name: character_name,
                                        color: u32::from_str_radix(
                                            character_color.trim().trim_start_matches("0x"),
                                            16,
                                        )
                                        .ok(),
                                    },
                                );
                                project.selected_character = Some(new_id);
                                project.dirty = true;
                                project.status = "Изменён персонаж".to_owned();
                            }
                        }
                    }
                }
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("ФАЙЛЫ ПРОЕКТА").small().strong().color(MUTED));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(project.assets.len().to_string())
                                .small()
                                .color(ACCENT),
                        );
                    });
                });
                ui.add_space(8.0);
                if project.assets.is_empty() {
                    ui.label(
                        RichText::new("Перетащи файлы сюда или в preview")
                            .small()
                            .color(MUTED),
                    );
                } else {
                    for asset in &project.assets {
                        let icon = match asset.kind {
                            "IMAGE" => "▣",
                            "OPUS" => "♪",
                            "SOML" => "◇",
                            _ => "•",
                        };
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(icon).color(ACCENT));
                            ui.label(RichText::new(&asset.relative_path).small().color(TEXT));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new(asset.kind).small().color(MUTED));
                            });
                        });
                    }
                }
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.separator();
                    ui.label(RichText::new("SOML • oxide-core").small().color(MUTED));
                });
            });
    }

    fn draw_inspector(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("inspector")
            .resizable(true)
            .default_width(300.0)
            .min_width(270.0)
            .frame(
                egui::Frame::NONE
                    .fill(PANEL)
                    .inner_margin(egui::Margin::symmetric(16, 16)),
            )
            .show(ctx, |ui| {
                Self::section_title(ui, "Свойства", "Инспектор");
                ui.add_space(14.0);
                let Some(project) = self.project.as_ref() else {
                    return;
                };
                let Some(scene) = self.active_scene() else {
                    ui.label(RichText::new("Проект пуст").size(18.0).strong());
                    ui.label(
                        RichText::new("Создай первую сцену, чтобы начать работу.").color(MUTED),
                    );
                    return;
                };
                let mut scene_name = scene.name.clone();
                let mut background = scene.background.clone();
                let mut music = scene.music.clone();
                let mut next_scene = scene.next_scene.clone();
                let original_next_scene = scene.next_scene.clone();
                let scene_names = project
                    .scenes
                    .iter()
                    .map(|scene| scene.name.clone())
                    .collect::<Vec<_>>();
                let selected_line = project.selected_line;
                ui.label(RichText::new("СЦЕНА").small().strong().color(MUTED));
                ui.label(RichText::new("Название сцены").small().color(MUTED));
                if ui
                    .add(egui::TextEdit::singleline(&mut scene_name).hint_text("Например, forest"))
                    .changed()
                {
                    if let Some(scene) = self.active_scene_mut() {
                        scene.name = scene_name.clone();
                    }
                    if let Some(project) = self.project.as_mut() {
                        project.dirty = true;
                        project.status = "Изменено название сцены".to_owned();
                    }
                }
                ui.add_space(14.0);
                ui.label(
                    RichText::new(
                        "Изменения применяются сразу и попадут в project.soml при сохранении",
                    )
                    .small()
                    .color(MUTED),
                );
                ui.add_space(10.0);
                ui.label(RichText::new("Фоновое изображение").small().color(MUTED));
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut background)
                            .hint_text("assets/backgrounds/scene.png"),
                    )
                    .changed()
                {
                    if let Some(scene) = self.active_scene_mut() {
                        scene.background = background;
                    }
                    if let Some(project) = self.project.as_mut() {
                        project.dirty = true;
                        project.status = "Изменён фон сцены".to_owned();
                    }
                }
                ui.add_space(10.0);
                ui.label(RichText::new("Музыка • Ogg Opus").small().color(MUTED));
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut music).hint_text("assets/audio/theme.opus"),
                    )
                    .changed()
                {
                    if let Some(scene) = self.active_scene_mut() {
                        scene.music = music;
                    }
                    if let Some(project) = self.project.as_mut() {
                        project.dirty = true;
                        project.status = "Изменена музыка сцены".to_owned();
                    }
                }
                ui.add_space(10.0);
                ui.label(RichText::new("Переход после сцены").small().color(MUTED));
                egui::ComboBox::from_id_salt("scene-transition")
                    .selected_text(if next_scene.is_empty() {
                        "Нет перехода"
                    } else {
                        &next_scene
                    })
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_label(next_scene.is_empty(), "Нет перехода")
                            .clicked()
                        {
                            next_scene.clear();
                        }
                        for name in &scene_names {
                            if *name != scene_name
                                && ui.selectable_label(next_scene == *name, name).clicked()
                            {
                                next_scene = name.clone();
                            }
                        }
                    });
                if next_scene != original_next_scene {
                    if let Some(scene) = self.active_scene_mut() {
                        scene.next_scene = next_scene;
                    }
                    if let Some(project) = self.project.as_mut() {
                        project.dirty = true;
                        project.status = "Изменён переход сцены".to_owned();
                    }
                }
                ui.add_space(18.0);
                ui.separator();
                ui.add_space(12.0);
                if let Some(line_index) = selected_line {
                    let line_data = self
                        .active_scene()
                        .and_then(|scene| scene.lines.get(line_index))
                        .map(|line| (line.speaker.clone(), line.text.clone(), line.menu.clone()));
                    if let Some((mut speaker, mut text, mut menu)) = line_data {
                        ui.label(
                            RichText::new(format!("РЕПЛИКА  {:02}", line_index + 1))
                                .small()
                                .strong()
                                .color(MUTED),
                        );
                        if let Some(menu) = menu.as_mut() {
                            ui.label(RichText::new("Варианты выбора").small().color(MUTED));
                            let mut menu_changed = false;
                            let mut remove_choice = None;
                            for (choice_index, choice) in menu.iter_mut().enumerate() {
                                ui.horizontal(|ui| {
                                    ui.label(format!("{}.", choice_index + 1));
                                    if ui
                                        .add(
                                            egui::TextEdit::singleline(&mut choice.text)
                                                .hint_text("Текст варианта"),
                                        )
                                        .changed()
                                    {
                                        menu_changed = true;
                                    }
                                    if ui
                                        .add(
                                            egui::TextEdit::singleline(&mut choice.goto)
                                                .hint_text("Сцена назначения"),
                                        )
                                        .changed()
                                    {
                                        menu_changed = true;
                                    }
                                    if ui.small_button("Удалить").clicked() {
                                        remove_choice = Some(choice_index);
                                    }
                                });
                            }
                            if let Some(choice_index) = remove_choice {
                                menu.remove(choice_index);
                                menu_changed = true;
                            }
                            if ui.button("＋ Вариант").clicked() {
                                menu.push(MenuChoice {
                                    text: "Новый вариант".to_owned(),
                                    goto: String::new(),
                                });
                                menu_changed = true;
                            }
                            if menu_changed {
                                if let Some(scene) = self.active_scene_mut() {
                                    scene.lines[line_index].menu = Some(menu.clone());
                                }
                                if let Some(project) = self.project.as_mut() {
                                    project.dirty = true;
                                    project.status = "Изменено меню выбора".to_owned();
                                }
                            }
                        } else {
                            ui.add_space(8.0);
                            ui.label(RichText::new("Персонаж").small().color(MUTED));
                            if ui.text_edit_singleline(&mut speaker).changed() {
                                if let Some(scene) = self.active_scene_mut() {
                                    scene.lines[line_index].speaker = speaker;
                                }
                                if let Some(project) = self.project.as_mut() {
                                    project.dirty = true;
                                    project.status = "Изменён персонаж".to_owned();
                                }
                            }
                            ui.add_space(8.0);
                            ui.label(RichText::new("Текст реплики").small().color(MUTED));
                            if ui
                                .add(egui::TextEdit::multiline(&mut text).desired_rows(5))
                                .changed()
                            {
                                if let Some(scene) = self.active_scene_mut() {
                                    scene.lines[line_index].text = text;
                                }
                                if let Some(project) = self.project.as_mut() {
                                    project.dirty = true;
                                    project.status = "Изменён текст реплики".to_owned();
                                }
                            }
                        }
                    } else {
                        ui.label(
                            RichText::new("Реплика больше не существует")
                                .small()
                                .color(MUTED),
                        );
                    }
                } else {
                    ui.label(
                        RichText::new("Выбери карточку реплики в timeline — поля появятся здесь")
                            .small()
                            .color(MUTED),
                    );
                }
            });
    }

    fn draw_graph(&mut self, ctx: &egui::Context) {
        let (scenes, selected_scene, saved_positions) = match self.project.as_ref() {
            Some(project) => (
                project.scenes.clone(),
                project.selected_scene,
                project.scene_positions.clone(),
            ),
            None => return,
        };
        let mut updated_positions = saved_positions.clone();
        let mut positions_changed = false;
        let mut clicked_scene = None;
        let mut graph_zoom = self.graph_zoom;
        let mut graph_pan = self.graph_pan;
        let mut reset_view = false;

        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(BG)
                    .inner_margin(egui::Margin::symmetric(18, 16)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    Self::section_title(ui, "Визуальная схема", "Переходы сцен");
                    ui.label(
                        RichText::new(format!("{}%", (graph_zoom * 100.0).round() as i32))
                            .small()
                            .color(MUTED),
                    );
                    if ui.small_button("−").clicked() {
                        graph_zoom = (graph_zoom - 0.1).clamp(0.45, 2.5);
                    }
                    if ui.small_button("＋").clicked() {
                        graph_zoom = (graph_zoom + 0.1).clamp(0.45, 2.5);
                    }
                    if ui.small_button("Сбросить вид").clicked() {
                        graph_zoom = 1.0;
                        graph_pan = Vec2::ZERO;
                        reset_view = true;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(
                                "Колесо — масштаб • тащи пустое поле — панорама • тащи узел",
                            )
                            .small()
                            .color(MUTED),
                        );
                    });
                });
                ui.add_space(12.0);
                if scenes.is_empty() {
                    egui::Frame::NONE
                        .fill(PANEL)
                        .corner_radius(10.0)
                        .inner_margin(28.0)
                        .show(ui, |ui| {
                            ui.label(RichText::new("Граф пока пуст").size(20.0).strong());
                            ui.label(
                                RichText::new(
                                    "Создай сцены слева, чтобы построить блок-схему переходов.",
                                )
                                .color(MUTED),
                            );
                        });
                    return;
                }
                let available = ui.available_size();
                let (rect, canvas_response) =
                    ui.allocate_exact_size(available, egui::Sense::drag());
                if canvas_response.dragged() {
                    graph_pan += canvas_response.drag_delta();
                    ctx.request_repaint();
                }
                if canvas_response.hovered() {
                    let scroll = ctx.input(|input| input.smooth_scroll_delta.y);
                    if scroll.abs() > 0.0 {
                        let old_zoom = graph_zoom;
                        graph_zoom = (graph_zoom * (1.0 + scroll * 0.0015)).clamp(0.45, 2.5);
                        if let Some(pointer) = ctx.input(|input| input.pointer.hover_pos()) {
                            let pointer_local = pointer - rect.left_top();
                            let world = (pointer_local - graph_pan) / old_zoom;
                            graph_pan = pointer_local - world * graph_zoom;
                        }
                        ctx.request_repaint();
                    }
                }
                let painter = ui.painter_at(rect);
                let node_size = Vec2::new(220.0, 82.0) * graph_zoom;
                let origin = rect.left_top() + graph_pan + Vec2::new(28.0, 28.0);
                let positions = scenes
                    .iter()
                    .enumerate()
                    .map(|(index, scene)| {
                        let fallback = [(index % 3) as f32 * 270.0, (index / 3) as f32 * 135.0];
                        let offset = saved_positions
                            .get(&scene.name)
                            .copied()
                            .unwrap_or(fallback);
                        egui::Rect::from_min_size(
                            origin + Vec2::new(offset[0], offset[1]) * graph_zoom,
                            node_size,
                        )
                    })
                    .collect::<Vec<_>>();
                for (index, scene) in scenes.iter().enumerate() {
                    if let Some(target) = scenes
                        .iter()
                        .position(|candidate| candidate.name == scene.next_scene)
                    {
                        let from = positions[index];
                        let to = positions[target];
                        let start = egui::pos2(from.right(), from.center().y);
                        let end = egui::pos2(to.left(), to.center().y);
                        painter.line_segment(
                            [start, end],
                            Stroke::new((1.0_f32 * graph_zoom).max(1.0), MUTED),
                        );
                        painter.line_segment(
                            [end, end + Vec2::new(-10.0, -6.0) * graph_zoom],
                            Stroke::new((1.0_f32 * graph_zoom).max(1.0), MUTED),
                        );
                        painter.line_segment(
                            [end, end + Vec2::new(-10.0, 6.0) * graph_zoom],
                            Stroke::new((1.0_f32 * graph_zoom).max(1.0), MUTED),
                        );
                    }
                }
                for (index, scene) in scenes.iter().enumerate() {
                    let node = positions[index];
                    let selected = index == selected_scene;
                    painter.rect_filled(node, 6.0, if selected { TEXT } else { CARD });
                    painter.rect_stroke(
                        node,
                        6.0,
                        Stroke::new(1.0_f32, if selected { TEXT } else { BORDER }),
                        egui::StrokeKind::Inside,
                    );
                    let node_text = if selected { BG } else { TEXT };
                    let node_muted = if selected {
                        Color32::from_rgb(64, 64, 64)
                    } else {
                        MUTED
                    };
                    painter.text(
                        node.left_top() + Vec2::new(16.0, 15.0) * graph_zoom,
                        egui::Align2::LEFT_TOP,
                        "SCENE",
                        FontId::proportional(11.0 * graph_zoom),
                        node_muted,
                    );
                    painter.text(
                        node.left_top() + Vec2::new(16.0, 36.0) * graph_zoom,
                        egui::Align2::LEFT_TOP,
                        &scene.name,
                        FontId::proportional(16.0 * graph_zoom),
                        node_text,
                    );
                    painter.text(
                        node.left_bottom() + Vec2::new(16.0, -12.0) * graph_zoom,
                        egui::Align2::LEFT_BOTTOM,
                        if scene.next_scene.is_empty() {
                            "нет перехода"
                        } else {
                            "→ переход настроен"
                        },
                        FontId::proportional(11.0 * graph_zoom),
                        node_muted,
                    );
                    let response = ui.interact(
                        node,
                        ui.id().with(("scene-node", index)),
                        egui::Sense::click_and_drag(),
                    );
                    if response.dragged() {
                        let fallback = [(index % 3) as f32 * 270.0, (index / 3) as f32 * 135.0];
                        let current = updated_positions
                            .get(&scene.name)
                            .copied()
                            .unwrap_or(fallback);
                        let delta = response.drag_delta() / graph_zoom;
                        updated_positions.insert(
                            scene.name.clone(),
                            [current[0] + delta.x, current[1] + delta.y],
                        );
                        positions_changed = true;
                        ctx.request_repaint();
                    } else if response.clicked() {
                        clicked_scene = Some(index);
                    }
                }
            });

        if reset_view {
            self.graph_zoom = 1.0;
            self.graph_pan = Vec2::ZERO;
        } else {
            self.graph_zoom = graph_zoom;
            self.graph_pan = graph_pan;
        }
        if let Some(index) = clicked_scene {
            if let Some(project) = self.project.as_mut() {
                project.selected_scene = index;
                project.selected_line = None;
                project.status = format!("Выбрана сцена {}", scenes[index].name);
            }
        }
        if positions_changed {
            if let Some(project) = self.project.as_mut() {
                project.scene_positions = updated_positions;
                project.dirty = true;
                project.status = "Изменено расположение узла графа".to_owned();
            }
        }
    }

    fn draw_preview(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(BG)
                    .inner_margin(egui::Margin::symmetric(18, 16)),
            )
            .show(ctx, |ui| {
                let Some(project) = self.project.as_ref() else {
                    return;
                };
                let scenes_empty = project.scenes.is_empty();
                let selected_line = project.selected_line;
                let is_playing = project.playing;
                let playback_index = project.playback_index;
                let timeline_lines = self
                    .active_scene()
                    .map(|scene| scene.lines.clone())
                    .unwrap_or_default();
                let scene_name = self
                    .active_scene()
                    .map(|scene| scene.name.clone())
                    .unwrap_or_else(|| "нет сцены".to_owned());
                ui.horizontal(|ui| {
                    Self::section_title(ui, "Рабочая область", "Preview");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("Сцена / {scene_name}"))
                                .small()
                                .color(MUTED),
                        );
                    });
                });
                ui.add_space(12.0);
                let available = ui.available_size();
                let preview_height = (available.y - 205.0).max(250.0);
                let (rect, response) = ui.allocate_exact_size(
                    Vec2::new(available.x, preview_height),
                    egui::Sense::hover(),
                );
                let painter = ui.painter_at(rect);
                let drop_active = ctx.input(|input| !input.raw.hovered_files.is_empty());
                painter.rect_filled(rect, 10.0, Color32::from_rgb(25, 30, 42));
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    if scenes_empty {
                        "ПУСТОЙ ПРОЕКТ\nСоздай сцену слева"
                    } else {
                        "OXIDE PREVIEW"
                    },
                    FontId::proportional(22.0),
                    Color32::from_white_alpha(155),
                );
                if response.hovered() {
                    painter.rect_stroke(
                        rect,
                        10.0,
                        Stroke::new(1.0_f32, ACCENT),
                        egui::StrokeKind::Inside,
                    );
                }
                if drop_active {
                    painter.rect_filled(
                        rect,
                        10.0,
                        Color32::from_rgba_premultiplied(35, 87, 134, 110),
                    );
                    painter.rect_stroke(
                        rect,
                        10.0,
                        Stroke::new(2.0_f32, ACCENT),
                        egui::StrokeKind::Inside,
                    );
                    painter.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "ОТПУСТИ ФАЙЛ\nPNG / JPG / WEBP / OPUS",
                        FontId::proportional(20.0),
                        TEXT,
                    );
                }
                ui.add_space(14.0);
                let mut toggle_play = false;
                let mut restart_play = false;
                ui.horizontal(|ui| {
                    if ui
                        .button(if is_playing {
                            "⏸  Пауза"
                        } else {
                            "▶  Играть"
                        })
                        .clicked()
                    {
                        toggle_play = true;
                    }
                    if ui.button("↺  С начала").clicked() {
                        restart_play = true;
                    }
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(if is_playing {
                            format!(
                                "Реплика {:02} / {}",
                                playback_index + 1,
                                timeline_lines.len()
                            )
                        } else {
                            "Проигрыватель готов".to_owned()
                        })
                        .small()
                        .color(MUTED),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let progress = if timeline_lines.is_empty() {
                            0.0
                        } else {
                            (playback_index + 1) as f32 / timeline_lines.len() as f32
                        };
                        ui.add(
                            egui::ProgressBar::new(progress)
                                .desired_width(130.0)
                                .text(""),
                        );
                    });
                });
                if toggle_play {
                    if let Some(project) = self.project.as_mut() {
                        if !project.scenes.is_empty() {
                            let validation_errors = Self::scenario_from_project(project).validate();
                            if let Some(error) = validation_errors.first() {
                                project.playing = false;
                                project.status = format!("Нельзя запустить сценарий: {error}");
                            } else {
                                project.playing = !project.playing;
                                if project.playing {
                                    project.playback_index = project.selected_line.unwrap_or(0);
                                    project.playback_elapsed = 0.0;
                                    project.status = "Проигрывание сцены запущено".to_owned();
                                } else {
                                    project.status = "Проигрывание приостановлено".to_owned();
                                }
                            }
                        }
                    }
                }
                if restart_play {
                    if let Some(project) = self.project.as_mut() {
                        let validation_errors = Self::scenario_from_project(project).validate();
                        if let Some(error) = validation_errors.first() {
                            project.playing = false;
                            project.status = format!("Нельзя запустить сценарий: {error}");
                        } else {
                            project.playing = true;
                            project.playback_index = 0;
                            project.selected_line = Some(0);
                            project.playback_elapsed = 0.0;
                            project.status = "Проигрывание начато с первой реплики".to_owned();
                        }
                    }
                }
                ui.horizontal(|ui| {
                    ui.label(RichText::new("TIMELINE").small().strong().color(MUTED));
                    ui.separator();
                    if ui.button("＋ Реплика").clicked() {
                        if let Some(scene) = self.active_scene_mut() {
                            scene.lines.push(DialogueLine {
                                speaker: "Персонаж".to_owned(),
                                text: "Новая реплика".to_owned(),
                                menu: None,
                            });
                            let index = scene.lines.len() - 1;
                            if let Some(project) = self.project.as_mut() {
                                project.selected_line = Some(index);
                                project.dirty = true;
                                project.status = "Добавлена реплика".to_owned();
                            }
                        } else if let Some(project) = self.project.as_mut() {
                            project.status = "Сначала создай сцену".to_owned();
                        }
                    }
                    if ui.button("＋ Выбор").clicked() {
                        if let Some(scene) = self.active_scene_mut() {
                            if let Some(last_line) = scene.lines.last_mut() {
                                if let Some(menu) = last_line.menu.as_mut() {
                                    menu.push(MenuChoice {
                                        text: "Новый вариант".to_owned(),
                                        goto: String::new(),
                                    });
                                } else {
                                    scene.lines.push(DialogueLine {
                                        speaker: String::new(),
                                        text: String::new(),
                                        menu: Some(vec![MenuChoice {
                                            text: "Новый вариант".to_owned(),
                                            goto: String::new(),
                                        }]),
                                    });
                                }
                                let index = scene.lines.len() - 1;
                                if let Some(project) = self.project.as_mut() {
                                    project.selected_line = Some(index);
                                    project.dirty = true;
                                    project.status = "Добавлено меню выбора".to_owned();
                                }
                            }
                        }
                    }
                });
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (index, line) in timeline_lines.iter().enumerate() {
                            let selected = selected_line == Some(index);
                            let card = egui::Frame::NONE
                                .fill(if selected { ACCENT_DARK } else { CARD })
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    if selected { ACCENT } else { BORDER },
                                ))
                                .corner_radius(7.0)
                                .inner_margin(egui::Margin::symmetric(12, 8));
                            let response = card.show(ui, |ui| {
                                ui.set_min_width(150.0);
                                let (kind, title) = if line.menu.is_some() {
                                    ("ВЫБОР", "Меню выбора")
                                } else if line.speaker.is_empty() {
                                    ("ТЕКСТ", "Повествование")
                                } else {
                                    ("РЕПЛИКА", line.speaker.as_str())
                                };
                                ui.label(
                                    RichText::new(format!("{:02}  {kind}", index + 1))
                                        .small()
                                        .color(if selected { TEXT } else { ACCENT }),
                                );
                                ui.label(
                                    RichText::new(if line.menu.is_some() {
                                        title
                                    } else if line.text.is_empty() {
                                        "Пустой текст"
                                    } else {
                                        line.text.as_str()
                                    })
                                    .size(13.0),
                                );
                            });
                            if response.response.interact(egui::Sense::click()).clicked() {
                                if let Some(project) = self.project.as_mut() {
                                    project.selected_line = Some(index);
                                }
                            }
                        }
                    });
                });
            });
    }

    fn draw_console(&mut self, ctx: &egui::Context) {
        let diagnostics = self
            .project
            .as_ref()
            .map(|project| Self::scenario_from_project(project).validate())
            .unwrap_or_default();
        let console_height = if diagnostics.is_empty() { 32.0 } else { 154.0 };
        egui::TopBottomPanel::bottom("console")
            .exact_height(console_height)
            .frame(
                egui::Frame::NONE
                    .fill(PANEL)
                    .inner_margin(egui::Margin::symmetric(16, 6)),
            )
            .show(ctx, |ui| {
                if let Some(project) = self.project.as_ref() {
                    if diagnostics.is_empty() {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("●").color(GREEN));
                            ui.label(RichText::new("СИСТЕМА").small().strong().color(MUTED));
                            ui.separator();
                            ui.label(RichText::new(&project.status).small());
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new("Диагностика: ошибок нет")
                                        .small()
                                        .color(GREEN),
                                );
                            });
                        });
                    } else {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("⚠").color(ORANGE));
                            ui.label(
                                RichText::new(format!(
                                    "ДИАГНОСТИКА • {} ошибок",
                                    diagnostics.len()
                                ))
                                .small()
                                .strong()
                                .color(ORANGE),
                            );
                            ui.separator();
                            ui.label(RichText::new(&project.status).small().color(MUTED));
                        });
                        ui.add_space(4.0);
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                for (index, error) in diagnostics.iter().enumerate() {
                                    ui.label(
                                        RichText::new(format!("{}. {}", index + 1, error))
                                            .small()
                                            .color(Color32::from_rgb(255, 190, 120)),
                                    );
                                }
                            });
                    }
                }
            });
    }

    fn project_ui(&mut self, ctx: &egui::Context) {
        self.draw_toolbar(ctx);
        self.draw_scene_tree(ctx);
        self.draw_inspector(ctx);
        self.draw_console(ctx);
        if self.graph_mode {
            self.draw_graph(ctx);
        } else {
            self.draw_preview(ctx);
        }
    }
}

impl eframe::App for EditorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        Self::configure_theme(ctx);
        if self.project.is_some() {
            self.process_dropped_files(ctx);
            self.tick_player(ctx);
            self.project_ui(ctx);
        } else {
            self.setup_screen(ctx);
        }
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
        Box::new(|creation_context| {
            egui_extras::install_image_loaders(&creation_context.egui_ctx);
            Ok(Box::new(EditorApp::default()))
        }),
    )
}
