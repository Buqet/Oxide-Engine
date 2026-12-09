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
                        draw_bg.color: #0d0d0f

                        start_screen := View{
                            width: Fill
                            height: Fill
                            flow: Right
                            draw_bg.color: #0d0d0f

                            start_brand := View{
                                width: Fill
                                height: Fill
                                flow: Down
                                padding: Inset{left: 78 right: 64 top: 150 bottom: 40}
                                spacing: 18
                                draw_bg.color: #0d0d0f

                                brand_icon := Image{
                                    width: 86
                                    height: 86
                                    fit: ImageFit.CropToFill
                                    src: crate_resource("self:resources/icon.png")
                                }
                                brand_title := Label{
                                    text: "O X I D E"
                                    draw_text.text_style.font_size: 38
                                    draw_text.color: #f4f4f4
                                }
                                brand_subtitle := Label{
                                    text: "V I S U A L   N O V E L   S T U D I O"
                                    draw_text.text_style.font_size: 10
                                    draw_text.color: #9a9a9f
                                }
                                View{width: Fill height: 8}
                                Label{
                                    text: "Собирайте визуальные новеллы из сцен, реплик и\nвыборов. Весь сюжет виден на одном графе."
                                    draw_text.text_style.font_size: 14
                                    draw_text.color: #b5b5ba
                                }
                                View{width: Fill height: 12}
                                action_row := View{
                                    width: Fill
                                    height: 48
                                    flow: Right
                                    spacing: 12
                                    new_project_button := Button{text: "+   Новый проект"}
                                    open_project_button := Button{text: "Открыть проект…"}
                                }
                                View{width: Fill height: Fill}
                                Label{
                                    text: "SOML  •  oxide-core"
                                    draw_text.text_style.font_size: 10
                                    draw_text.color: #77777d
                                }
                            }

                            start_divider := View{
                                width: 1
                                height: Fill
                                draw_bg.color: #242428
                            }

                            start_library := View{
                                width: 520
                                height: Fill
                                flow: Down
                                padding: Inset{left: 48 right: 54 top: 58 bottom: 52}
                                spacing: 14
                                draw_bg.color: #111113

                                Label{
                                    text: "НЕДАВНИЕ ПРОЕКТЫ"
                                    draw_text.text_style.font_size: 10
                                    draw_text.color: #77777d
                                }
                                recent_1 := Button{text: "◉   Лес без названия\n      ~/novels/forest/project.soml                         сегодня"}
                                recent_2 := Button{text: "◉   Письма к Анне\n      ~/novels/letters/project.soml                         вчера"}
                                recent_3 := Button{text: "◉   Тихий причал\n      ~/novels/pier/project.soml                         3 дня назад"}
                                View{width: Fill height: 22}
                                Label{
                                    text: "ШАБЛОНЫ"
                                    draw_text.text_style.font_size: 10
                                    draw_text.color: #77777d
                                }
                                template_row := View{
                                    width: Fill
                                    height: 108
                                    flow: Right
                                    spacing: 12
                                    empty_template := Button{text: "Пустой проект\n\nОдна сцена и один персонаж."}
                                    choice_template := Button{text: "Новелла с выбором\n\nТри сцены и ветвление на два."}
                                }
                                View{width: Fill height: Fill}
                            }
                        }

                        editor_screen := View{
                            visible: false
                            width: Fill
                            height: Fill
                            flow: Down
                            draw_bg.color: #0d0d0f

                            editor_toolbar := View{
                                width: Fill
                                height: 62
                                flow: Right
                                spacing: 14
                                padding: Inset{left: 16 right: 20 top: 10 bottom: 10}
                                align: VCenter
                                draw_bg.color: #111113

                                toolbar_icon := Image{
                                    width: 30
                                    height: 30
                                    fit: ImageFit.CropToFill
                                    src: crate_resource("self:resources/icon.png")
                                }
                                Label{
                                    text: "OXIDE"
                                    draw_text.text_style.font_size: 14
                                    draw_text.color: #f1f1f3
                                }
                                View{width: 1 height: 26 draw_bg.color: #2b2b30}
                                Label{
                                    text: "Лес без названия"
                                    draw_text.text_style.font_size: 13
                                    draw_text.color: #efeff1
                                }
                                Label{
                                    text: "project.soml"
                                    draw_text.text_style.font_size: 10
                                    draw_text.color: #77777d
                                }
                                editor_tab := Button{text: "Редактор"}
                                Label{text: "⌘  Граф" draw_text.color: #85858c}
                                Label{text: "Ресурсы" draw_text.color: #85858c}
                                View{width: Fill height: 1}
                                save_button := Button{text: "Сохранить"}
                                play_button := Button{text: "▶  Играть"}
                            }

                            editor_body := View{
                                width: Fill
                                height: Fill
                                flow: Right

                                scene_sidebar := View{
                                    width: 266
                                    height: Fill
                                    flow: Down
                                    spacing: 10
                                    padding: Inset{left: 14 right: 14 top: 18 bottom: 14}
                                    draw_bg.color: #101012

                                    Label{text: "СЦЕНЫ  5" draw_text.text_style.font_size: 10 draw_text.color: #77777d}
                                    scene_intro := Button{text: "◇   intro                 3 реплики"}
                                    scene_forest := Button{text: "◇   forest                3 реплики"}
                                    scene_cabin := Button{text: "◇   cabin                 2 реплики"}
                                    scene_river := Button{text: "◇   river                 2 реплики"}
                                    scene_ending := Button{text: "◇   ending                1 реплика"}
                                    new_scene_button := Button{text: "+   Новая сцена"}
                                    View{width: Fill height: 12}
                                    Label{text: "ФАЙЛЫ ПРОЕКТА" draw_text.text_style.font_size: 10 draw_text.color: #77777d}
                                    Label{text: "project.soml                         2 КБ" draw_text.color: #d7d7da}
                                    Label{text: "assets/background.png          840 КБ" draw_text.color: #8b8b92}
                                    Label{text: "assets/theme.opus                 3,1 МБ" draw_text.color: #8b8b92}
                                    View{width: Fill height: Fill}
                                    Label{text: "SOML  •  oxide-core" draw_text.text_style.font_size: 10 draw_text.color: #77777d}
                                }

                                scene_editor := View{
                                    width: Fill
                                    height: Fill
                                    flow: Down
                                    spacing: 12
                                    padding: Inset{left: 28 right: 28 top: 18 bottom: 20}
                                    draw_bg.color: #0d0d0f

                                    breadcrumb := Label{
                                        text: "Сцены / forest"
                                        draw_text.text_style.font_size: 10
                                        draw_text.color: #77777d
                                    }
                                    scene_heading := View{
                                        width: Fill
                                        height: 34
                                        flow: Right
                                        align: VCenter
                                        Label{text: "forest" draw_text.text_style.font_size: 24 draw_text.color: #f0f0f2}
                                        View{width: Fill height: 1}
                                        Label{text: "3 реплики" draw_text.color: #8a8a91}
                                        Label{text: "выбор из 2 вариантов" draw_text.color: #8a8a91}
                                    }
                                    preview := View{
                                        width: Fill
                                        height: 360
                                        flow: Down
                                        spacing: 0
                                        padding: Inset{left: 20 right: 20 top: 20 bottom: 18}
                                        draw_bg.color: #171719

                                        preview_stage := View{
                                            width: Fill
                                            height: Fill
                                            draw_bg.color: #202023
                                            Label{text: "│     │        │           │      │        │" draw_text.text_style.font_size: 72 draw_text.color: #303035}
                                            Label{text: "                         ●" draw_text.text_style.font_size: 58 draw_text.color: #dddddf}
                                            Label{text: "                       ███" draw_text.text_style.font_size: 66 draw_text.color: #dddddf}
                                        }
                                        dialogue_preview := View{
                                            width: Fill
                                            height: 72
                                            flow: Down
                                            padding: Inset{left: 14 right: 14 top: 8 bottom: 8}
                                            draw_bg.color: #09090a
                                            Label{text: "anna" draw_text.text_style.font_size: 10 draw_text.color: #8f8f96}
                                            Label{text: "Ты опоздал." draw_text.text_style.font_size: 15 draw_text.color: #f2f2f4}
                                        }
                                    }
                                    View{width: Fill height: 4}
                                    lines_header := View{
                                        width: Fill
                                        height: 36
                                        flow: Right
                                        align: VCenter
                                        Label{text: "РЕПЛИКИ" draw_text.text_style.font_size: 10 draw_text.color: #77777d}
                                        View{width: Fill height: 1}
                                        add_line_button := Button{text: "+   Добавить реплику"}
                                    }
                                    line_1 := Button{text: "⁝⁝   01       anna       Ты опоздал."}
                                    line_2 := Button{text: "⁝⁝   02       рассказчик  Туман стелился между стволами, и в нём тонули голоса."}
                                    line_3 := Button{text: "⁝⁝   03       anna       Я ждала тебя у старого дуба. Ты хоть понимаешь, что уже стемнело?"}
                                    View{width: Fill height: Fill}
                                }

                                inspector := View{
                                    width: 330
                                    height: Fill
                                    flow: Down
                                    spacing: 12
                                    padding: Inset{left: 18 right: 20 top: 18 bottom: 18}
                                    draw_bg.color: #101012

                                    Label{text: "СВОЙСТВА" draw_text.text_style.font_size: 10 draw_text.color: #77777d}
                                    Label{text: "Инспектор" draw_text.text_style.font_size: 18 draw_text.color: #f0f0f2}
                                    Label{text: "Название сцены" draw_text.text_style.font_size: 10 draw_text.color: #919198}
                                    TextInput{text: "forest"}
                                    Label{text: "Фоновое изображение" draw_text.text_style.font_size: 10 draw_text.color: #919198}
                                    TextInput{text: "assets/background.png"}
                                    Label{text: "Музыка · Opus" draw_text.text_style.font_size: 10 draw_text.color: #919198}
                                    TextInput{text: "assets/theme.opus"}
                                    Label{text: "Переход после сцены" draw_text.text_style.font_size: 10 draw_text.color: #919198}
                                    Button{text: "выбор игрока                         ˅"}
                                    View{width: Fill height: 12}
                                    Label{text: "ПЕРСОНАЖ НА СЦЕНЕ" draw_text.text_style.font_size: 10 draw_text.color: #77777d}
                                    View{
                                        width: Fill
                                        height: 42
                                        flow: Right
                                        spacing: 10
                                        align: VCenter
                                        Label{text: "A" draw_text.text_style.font_size: 18 draw_text.color: #111113}
                                        Label{text: "Анна\nanna" draw_text.color: #ededf0}
                                    }
                                    Label{text: "Позиция" draw_text.text_style.font_size: 10 draw_text.color: #919198}
                                    View{
                                        width: Fill
                                        height: 34
                                        flow: Right
                                        Button{text: "Слева"}
                                        Button{text: "Центр"}
                                        Button{text: "Справа"}
                                    }
                                    View{width: Fill height: Fill}
                                    Label{text: "project.soml  •  oxide-core" draw_text.text_style.font_size: 10 draw_text.color: #77777d}
                                }
                            }

                            status_bar := View{
                                width: Fill
                                height: 30
                                flow: Right
                                spacing: 8
                                padding: Inset{left: 14 right: 14 top: 6 bottom: 6}
                                align: VCenter
                                draw_bg.color: #111113
                                Label{text: "●" draw_text.color: #63d29d}
                                status_label := Label{text: "Готово" draw_text.color: #a6a6ad}
                                View{width: Fill height: 1}
                                Label{text: "project.soml  •  oxide-core" draw_text.color: #77777d}
                            }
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
        if self
            .ui
            .button(
                cx,
                ids!(start_screen.start_brand.action_row.new_project_button),
            )
            .clicked(actions)
            || self
                .ui
                .button(
                    cx,
                    ids!(start_screen.start_brand.action_row.open_project_button),
                )
                .clicked(actions)
        {
            self.ui.view(cx, ids!(start_screen)).set_visible(cx, false);
            self.ui.view(cx, ids!(editor_screen)).set_visible(cx, true);
        }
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
