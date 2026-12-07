use serde::Deserialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ScenarioError {
    #[error("failed to parse scenario: {0}")]
    Parse(#[from] soml::Error),
}

#[derive(Debug, Clone, Deserialize)]
pub struct Scenario {
    pub title: String,
    pub start: String,
    #[serde(default)]
    pub characters: std::collections::BTreeMap<String, Character>,
    pub scenes: std::collections::BTreeMap<String, Scene>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Character {
    pub name: String,
    #[serde(default)]
    pub color: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Scene {
    #[serde(default)]
    pub background: Option<String>,
    #[serde(default)]
    pub music: Option<String>,
    pub lines: Vec<Line>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Line {
    Dialogue { who: String, text: String },
    Menu { menu: Vec<MenuChoice> },
}

#[derive(Debug, Clone, Deserialize)]
pub struct MenuChoice {
    pub text: String,
    pub goto: String,
}

impl Scenario {
    pub fn from_soml(source: &str) -> Result<Self, ScenarioError> {
        Ok(soml::from_str(source)?)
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
}
