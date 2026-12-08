use serde::{Deserialize, Deserializer, Serialize};
use std::{collections::BTreeMap, fs, path::Path};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ScenarioError {
    #[error("failed to access scenario file: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to parse scenario: {0}")]
    Parse(#[from] soml::Error),
    #[error("failed to serialize scenario: {0}")]
    Serialize(soml::Error),
    #[error("scenario validation failed")]
    Validation(Vec<ValidationError>),
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ValidationError {
    #[error("start scene '{0}' does not exist")]
    MissingStart(String),
    #[error("scene '{scene}': transition to missing scene '{target}'")]
    MissingTarget { scene: String, target: String },
    #[error("scene '{scene}': unknown character '{who}'")]
    UnknownCharacter { scene: String, who: String },
    #[error("scene '{scene}': cannot define both next and a menu")]
    ConflictingTerminals { scene: String },
    #[error("scene '{scene}', line {line}: menu must be the last line")]
    MenuMustBeLast { scene: String, line: usize },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub title: String,
    pub start: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub characters: BTreeMap<String, Character>,
    pub scenes: BTreeMap<String, Scene>,
    #[serde(default)]
    pub editor: EditorData,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditorData {
    #[serde(default)]
    pub scene_positions: BTreeMap<String, [f32; 2]>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Character {
    pub name: String,
    #[serde(default)]
    pub color: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    #[serde(default)]
    pub background: Option<String>,
    #[serde(default)]
    pub music: Option<String>,
    #[serde(default)]
    pub next: Option<String>,
    pub lines: Vec<Line>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum Line {
    Dialogue { who: Option<String>, text: String },
    Menu { menu: Vec<MenuChoice> },
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLine {
    #[serde(default)]
    who: Option<String>,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    menu: Option<Vec<MenuChoice>>,
}

impl<'de> Deserialize<'de> for Line {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawLine::deserialize(deserializer)?;

        match (raw.menu, raw.text, raw.who) {
            (Some(menu), None, None) => Ok(Self::Menu { menu }),
            (None, Some(text), who) => Ok(Self::Dialogue { who, text }),
            (Some(_), _, _) => Err(serde::de::Error::custom(
                "a line cannot combine menu with who or text",
            )),
            (None, None, Some(_)) => Err(serde::de::Error::custom(
                "a dialogue line with who must also contain text",
            )),
            (None, None, None) => Err(serde::de::Error::custom(
                "a line must contain either text or menu",
            )),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MenuChoice {
    pub text: String,
    pub goto: String,
}

#[derive(Debug, Clone)]
pub struct ValidatedScenario(Scenario);

impl ValidatedScenario {
    pub fn as_scenario(&self) -> &Scenario {
        &self.0
    }

    pub fn into_scenario(self) -> Scenario {
        self.0
    }
}

impl AsRef<Scenario> for ValidatedScenario {
    fn as_ref(&self) -> &Scenario {
        self.as_scenario()
    }
}

impl Scenario {
    pub fn from_soml(source: &str) -> Result<Self, ScenarioError> {
        Ok(soml::from_str(source)?)
    }

    pub fn from_soml_validated(source: &str) -> Result<ValidatedScenario, ScenarioError> {
        Self::from_soml(source)?.validate_for_runtime()
    }

    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, ScenarioError> {
        let source = fs::read_to_string(path)?;
        Self::from_soml(&source)
    }

    pub fn from_path_validated(path: impl AsRef<Path>) -> Result<ValidatedScenario, ScenarioError> {
        Self::from_path(path)?.validate_for_runtime()
    }

    pub fn to_soml(&self) -> Result<String, ScenarioError> {
        soml::to_string(self).map_err(ScenarioError::Serialize)
    }

    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), ScenarioError> {
        fs::write(path, self.to_soml()?)?;
        Ok(())
    }

    pub fn validate(&self) -> Vec<ValidationError> {
        let mut errors = Vec::new();

        if !self.scenes.contains_key(&self.start) {
            errors.push(ValidationError::MissingStart(self.start.clone()));
        }

        for (scene_id, scene) in &self.scenes {
            let mut has_menu = false;

            for (index, line) in scene.lines.iter().enumerate() {
                match line {
                    Line::Menu { menu } => {
                        has_menu = true;
                        if index + 1 != scene.lines.len() {
                            errors.push(ValidationError::MenuMustBeLast {
                                scene: scene_id.clone(),
                                line: index + 1,
                            });
                        }
                        for choice in menu {
                            Self::check_target(&mut errors, scene_id, &choice.goto, self);
                        }
                    }
                    Line::Dialogue { who, .. } => {
                        if let Some(who) = who {
                            if !self.characters.contains_key(who) {
                                errors.push(ValidationError::UnknownCharacter {
                                    scene: scene_id.clone(),
                                    who: who.clone(),
                                });
                            }
                        }
                    }
                }
            }

            if let Some(target) = &scene.next {
                Self::check_target(&mut errors, scene_id, target, self);
            }
            if has_menu && scene.next.is_some() {
                errors.push(ValidationError::ConflictingTerminals {
                    scene: scene_id.clone(),
                });
            }
        }

        errors
    }

    pub fn validate_for_runtime(self) -> Result<ValidatedScenario, ScenarioError> {
        let errors = self.validate();
        if errors.is_empty() {
            Ok(ValidatedScenario(self))
        } else {
            Err(ScenarioError::Validation(errors))
        }
    }

    fn check_target(
        errors: &mut Vec<ValidationError>,
        scene: &str,
        target: &str,
        scenario: &Scenario,
    ) {
        if !scenario.scenes.contains_key(target) {
            errors.push(ValidationError::MissingTarget {
                scene: scene.to_owned(),
                target: target.to_owned(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scenario_source() -> &'static str {
        "title: 'First chapter'\nstart: 'forest'\ncharacters: {\n\tanna: {name: 'Anna', color: 0xFF8800}\n\tme: {name: 'Me', color: 0xFFFFFF}\n}\nscenes: {\n\tforest: {\n\t\tbackground: 'forest.png'\n\t\tlines: [\n\t\t\t{who: 'anna', text: 'You are late.'}\n\t\t\t{who: 'me', text: 'Traffic.'}\n\t\t\t{menu: [{text: 'Apologize', goto: 'apology'}]}\n\t\t]\n\t}\n\tapology: {lines: []}\n}\n"
    }

    #[test]
    fn loads_minimal_scenario() {
        let scenario = Scenario::from_soml(
            "title: 'First chapter'\nstart: 'forest'\nscenes: {\n\tforest: {\n\t\tlines: [\n\t\t\t{who: 'anna', text: 'You are late.'}\n\t\t]\n\t}\n}\n",
        )
        .expect("valid SOML scenario");

        assert_eq!(scenario.start, "forest");
        assert_eq!(scenario.scenes["forest"].lines.len(), 1);
    }

    #[test]
    fn validation_returns_all_semantic_errors() {
        let scenario = Scenario::from_soml(
            "title: 'Broken'\nstart: 'missing'\ncharacters: {anna: {name: 'Anna'}}\nscenes: {\n\tforest: {next: 'nowhere', lines: [{who: 'ghost', text: 'Hi'}, {menu: [{text: 'Go', goto: 'elsewhere'}]}]}\n}\n",
        )
        .expect("syntactically valid scenario");

        let errors = scenario.validate();
        assert!(errors.contains(&ValidationError::MissingStart("missing".to_owned())));
        assert!(errors.contains(&ValidationError::MissingTarget {
            scene: "forest".to_owned(),
            target: "nowhere".to_owned(),
        }));
        assert!(errors.contains(&ValidationError::MissingTarget {
            scene: "forest".to_owned(),
            target: "elsewhere".to_owned(),
        }));
        assert!(errors.contains(&ValidationError::UnknownCharacter {
            scene: "forest".to_owned(),
            who: "ghost".to_owned(),
        }));
        assert!(errors.contains(&ValidationError::ConflictingTerminals {
            scene: "forest".to_owned(),
        }));
    }

    #[test]
    fn narration_without_a_speaker_is_supported() {
        let scenario = Scenario::from_soml(
            "title: 'Narration'\nstart: 'start'\nscenes: {start: {lines: [{text: 'The sun sets.'}]}}\n",
        )
        .expect("narration is valid");

        assert!(matches!(
            &scenario.scenes["start"].lines[0],
            Line::Dialogue { who: None, text } if text == "The sun sets."
        ));
    }

    #[test]
    fn rejects_unknown_fields() {
        let error = Scenario::from_soml(
            "title: 'Broken'\nstart: 'start'\nscenes: {start: {lines: [], bakground: 'typo.png'}}\n",
        )
        .expect_err("unknown fields must be rejected");

        assert!(error.to_string().contains("bakground"));
    }

    #[test]
    fn rejects_malformed_line_with_a_specific_message() {
        let error = Scenario::from_soml(
            "title: 'Broken'\nstart: 'start'\nscenes: {start: {lines: [{who: 'anna'}]}}\n",
        )
        .expect_err("missing text must be rejected");

        assert!(error.to_string().contains("must also contain text"));
    }

    #[test]
    fn validates_readme_scenario_after_declaring_targets_and_characters() {
        let source = "title: 'First chapter'\nstart: 'forest'\ncharacters: {\n\tanna: {name: 'Анна', color: 0xFF8800}\n\tme: {name: 'Я', color: 0xFFFFFF}\n}\nscenes: {\n\tforest: {\n\t\tlines: [\n\t\t\t{who: 'anna', text: 'Ты опоздал.'}\n\t\t\t{who: 'me', text: 'Пробки.'}\n\t\t\t{menu: [\n\t\t\t\t{text: 'Извиниться', goto: 'apology'}\n\t\t\t\t{text: 'Промолчать', goto: 'silence'}\n\t\t\t]}\n\t\t]\n\t}\n\tapology: {lines: []}\n\tsilence: {lines: []}\n}\n";
        let scenario = Scenario::from_soml(source).expect("README scenario parses");
        assert!(scenario.validate().is_empty(), "scenario should be valid");
    }

    #[test]
    fn round_trip_preserves_menu_characters_and_editor_positions() {
        let mut scenario = Scenario::from_soml(scenario_source()).expect("valid scenario");
        scenario
            .editor
            .scene_positions
            .insert("forest".into(), [12.5, 30.0]);
        let loaded = Scenario::from_soml(&scenario.to_soml().expect("serialize")).expect("reload");

        assert_eq!(loaded.characters["anna"].color, Some(0xFF8800));
        assert!(matches!(
            loaded.scenes["forest"].lines[0],
            Line::Dialogue { .. }
        ));
        assert!(
            matches!(loaded.scenes["forest"].lines[2], Line::Menu { ref menu } if menu[0].goto == "apology")
        );
        assert_eq!(loaded.editor.scene_positions["forest"], [12.5, 30.0]);
    }

    #[test]
    fn serializes_and_loads_empty_project_without_validating_it() {
        let scenario = Scenario {
            title: "Новая игра".to_owned(),
            start: String::new(),
            icon: Some("assets/icon.png".to_owned()),
            characters: BTreeMap::new(),
            scenes: BTreeMap::new(),
            editor: EditorData::default(),
        };

        let source = scenario.to_soml().expect("serialize scenario");
        let loaded = Scenario::from_soml(&source).expect("load serialized scenario");

        assert_eq!(loaded.title, "Новая игра");
        assert_eq!(loaded.icon.as_deref(), Some("assets/icon.png"));
        assert!(loaded.scenes.is_empty());
        assert!(!loaded.validate().is_empty());
    }
}
