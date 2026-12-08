use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ScenarioError {
    #[error("failed to access scenario file: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to parse scenario: {0}")]
    Parse(#[from] soml::Error),
    #[error("failed to serialize scenario: {0}")]
    Serialize(soml::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scenario {
    pub title: String,
    pub start: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub characters: std::collections::BTreeMap<String, Character>,
    pub scenes: std::collections::BTreeMap<String, Scene>,
    #[serde(default)]
    pub editor: EditorData,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EditorData {
    #[serde(default)]
    pub scene_positions: std::collections::BTreeMap<String, [f32; 2]>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Character {
    pub name: String,
    #[serde(default)]
    pub color: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scene {
    #[serde(default)]
    pub background: Option<String>,
    #[serde(default)]
    pub music: Option<String>,
    #[serde(default)]
    pub next: Option<String>,
    pub lines: Vec<Line>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Line {
    Dialogue { who: String, text: String },
    Menu { menu: Vec<MenuChoice> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuChoice {
    pub text: String,
    pub goto: String,
}

impl Scenario {
    pub fn from_soml(source: &str) -> Result<Self, ScenarioError> {
        Ok(soml::from_str(source)?)
    }

    pub fn to_soml(&self) -> Result<String, ScenarioError> {
        soml::to_string(self).map_err(ScenarioError::Serialize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn serializes_and_loads_empty_project() {
        let scenario = Scenario {
            title: "Новая игра".to_owned(),
            start: String::new(),
            icon: Some("assets/icon.png".to_owned()),
            characters: std::collections::BTreeMap::new(),
            scenes: std::collections::BTreeMap::new(),
            editor: EditorData::default(),
        };

        let source = scenario.to_soml().expect("serialize scenario");
        let loaded = Scenario::from_soml(&source).expect("load serialized scenario");

        assert_eq!(loaded.title, "Новая игра");
        assert_eq!(loaded.icon.as_deref(), Some("assets/icon.png"));
        assert!(loaded.scenes.is_empty());
    }
}
