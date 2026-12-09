pub use makepad_widgets;

use makepad_widgets::*;

app_main!(App);

script_mod! {
    use mod.prelude.widgets.*

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.inner_size: vec2(1440, 900)
                body +: {
                    root_view := View{
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 0
                        draw_bg.color: #10141d

                        toolbar := View{
                            width: Fill
                            height: 64
                            flow: Right
                            spacing: 18
                            padding: Inset{left: 20 right: 20 top: 10 bottom: 10}
                            align: VCenter
                            draw_bg.color: #171d29

                            oxide_icon := Image{
                                width: 36
                                height: 36
                                fit: ImageFit.CropToFill
                                src: crate_resource("self:resources/icon.png")
                            }
                            oxide_title := Label{
                                text: "OXIDE"
                                draw_text.text_style.font_size: 18
                                draw_text.color: #e5ebf6
                            }
                            project_title := Label{
                                text: "Visual Novel Studio"
                                draw_text.text_style.font_size: 12
                                draw_text.color: #929db2
                            }
                            spacer := View{width: Fill height: 1}
                            graph_button := Button{text: "⌘  Граф"}
                            save_button := Button{text: "Сохранить"}
                            play_button := Button{text: "▶  Играть"}
                        }

                        content := View{
                            width: Fill
                            height: Fill
                            flow: Right

                            project_panel := View{
                                width: 250
                                height: Fill
                                flow: Down
                                spacing: 12
                                padding: 18
                                draw_bg.color: #171d29

                                Label{
                                    text: "ПРОЕКТ"
                                    draw_text.text_style.font_size: 11
                                    draw_text.color: #5cb1ff
                                }
                                Label{
                                    text: "Содержание"
                                    draw_text.text_style.font_size: 17
                                    draw_text.color: #e5ebf6
                                }
                                Label{
                                    text: "СЦЕНЫ  3"
                                    draw_text.text_style.font_size: 11
                                    draw_text.color: #929db2
                                }
                                scene_intro := Button{text: "◇   intro"}
                                scene_forest := Button{text: "◇   forest"}
                                scene_ending := Button{text: "◇   ending"}
                                new_scene_button := Button{text: "+  Новая сцена"}
                                View{width: Fill height: 18}
                                Label{
                                    text: "ФАЙЛЫ ПРОЕКТА"
                                    draw_text.text_style.font_size: 11
                                    draw_text.color: #929db2
                                }
                                Label{
                                    text: "◇  assets/icon.png"
                                    draw_text.color: #e5ebf6
                                }
                                Label{
                                    text: "◇  project.soml"
                                    draw_text.color: #e5ebf6
                                }
                                Label{
                                    text: "▣  assets/background.png"
                                    draw_text.color: #929db2
                                }
                                Label{
                                    text: "♪  assets/theme.opus"
                                    draw_text.color: #929db2
                                }
                                View{width: Fill height: Fill}
                                Label{
                                    text: "SOML  •  oxide-core"
                                    draw_text.text_style.font_size: 11
                                    draw_text.color: #929db2
                                }
                            }

                            graph_panel := View{
                                width: Fill
                                height: Fill
                                flow: Down
                                spacing: 12
                                padding: 18
                                draw_bg.color: #10141d

                                graph_header := View{
                                    width: Fill
                                    height: 36
                                    flow: Right
                                    align: VCenter
                                    Label{
                                        text: "ВИЗУАЛЬНАЯ СХЕМА   Переходы сцен"
                                        draw_text.text_style.font_size: 16
                                        draw_text.color: #e5ebf6
                                    }
                                    View{width: Fill height: 1}
                                    Label{
                                        text: "100%"
                                        draw_text.color: #929db2
                                    }
                                    Button{text: "−"}
                                    Button{text: "+"}
                                }
                                graph_canvas := View{
                                    width: Fill
                                    height: Fill
                                    padding: 28
                                    flow: Down
                                    spacing: 42
                                    draw_bg.color: #191f2b

                                    intro_node := View{
                                        width: 300
                                        height: 100
                                        padding: 16
                                        flow: Down
                                        spacing: 8
                                        draw_bg.color: #235786
                                        Label{text: "SCENE" draw_text.color: #5cb1ff}
                                        Label{text: "intro" draw_text.text_style.font_size: 18 draw_text.color: #ffffff}
                                        Label{text: "→ переход: forest" draw_text.color: #b7c4d8}
                                    }
                                    forest_node := View{
                                        width: 300
                                        height: 100
                                        padding: 16
                                        flow: Down
                                        spacing: 8
                                        draw_bg.color: #1e2431
                                        Label{text: "SCENE" draw_text.color: #5cb1ff}
                                        Label{text: "forest" draw_text.text_style.font_size: 18 draw_text.color: #ffffff}
                                        Label{text: "→ переход: ending" draw_text.color: #b7c4d8}
                                    }
                                    ending_node := View{
                                        width: 300
                                        height: 100
                                        padding: 16
                                        flow: Down
                                        spacing: 8
                                        draw_bg.color: #1e2431
                                        Label{text: "SCENE" draw_text.color: #5cb1ff}
                                        Label{text: "ending" draw_text.text_style.font_size: 18 draw_text.color: #ffffff}
                                        Label{text: "нет перехода" draw_text.color: #929db2}
                                    }
                                }
                            }

                            inspector_panel := View{
                                width: 310
                                height: Fill
                                flow: Down
                                spacing: 12
                                padding: 18
                                draw_bg.color: #171d29

                                Label{
                                    text: "СВОЙСТВА"
                                    draw_text.text_style.font_size: 11
                                    draw_text.color: #5cb1ff
                                }
                                Label{
                                    text: "Инспектор"
                                    draw_text.text_style.font_size: 17
                                    draw_text.color: #e5ebf6
                                }
                                Label{text: "СЦЕНА" draw_text.color: #929db2}
                                TextInput{text: "forest"}
                                Label{text: "Фоновое изображение" draw_text.color: #929db2}
                                TextInput{text: "assets/background.png"}
                                Label{text: "Музыка • Ogg Opus" draw_text.color: #929db2}
                                TextInput{text: "assets/theme.opus"}
                                Label{text: "Переход после сцены" draw_text.color: #929db2}
                                Button{text: "ending   ▾"}
                                View{width: Fill height: 1}
                                Label{text: "РЕПЛИКА  01" draw_text.color: #929db2}
                                TextInput{text: "anna"}
                                TextInput{text: "Ты опоздал."}
                            }
                        }

                        console := View{
                            width: Fill
                            height: 34
                            flow: Right
                            spacing: 8
                            padding: 16
                            align: VCenter
                            draw_bg.color: #171d29
                            Label{text: "●" draw_text.color: #63d29d}
                            Label{text: "СИСТЕМА" draw_text.color: #929db2}
                            status_label := Label{text: "Готово" draw_text.color: #e5ebf6}
                            View{width: Fill height: 1}
                            Label{text: "project.soml  •  oxide-core" draw_text.color: #929db2}
                        }
                    }
                }
            }
        }
    }
}

#[derive(Script, ScriptHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
}

impl MatchEvent for App {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.ui.button(cx, ids!(save_button)).clicked(actions) {
            self.ui
                .label(cx, ids!(status_label))
                .set_text(cx, "Сохранено");
        }
        if self.ui.button(cx, ids!(play_button)).clicked(actions) {
            self.ui
                .label(cx, ids!(status_label))
                .set_text(cx, "Проигрывание сцены запущено");
        }
        if self.ui.button(cx, ids!(graph_button)).clicked(actions) {
            self.ui
                .label(cx, ids!(status_label))
                .set_text(cx, "Режим графа активен");
        }
        if self.ui.button(cx, ids!(new_scene_button)).clicked(actions) {
            self.ui
                .label(cx, ids!(status_label))
                .set_text(cx, "Новая сцена создана");
        }
    }
}

impl AppMain for App {
    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
        crate::makepad_widgets::script_mod(vm);
        self::script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        self.match_event(cx, event);
        self.ui.handle_event(cx, event, &mut Scope::empty());
    }
}
