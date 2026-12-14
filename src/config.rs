use std::collections::HashMap;
use std::time::Duration;

use jiff::fmt::serde::unsigned_duration::friendly::compact::required as jiff_duration_serde_with;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Remap {
    Seq(Vec<enigo::Key>),
    Sync(Vec<enigo::Key>),
    Repeat(enigo::Key),
    Mouse(enigo::Button),
    Command(String),
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct Config {
    #[serde(with = "jiff_duration_serde_with")]
    pub key_repeat_initial_delay: Duration,
    #[serde(with = "jiff_duration_serde_with")]
    pub key_repeat_sub_delay: Duration,

    #[serde(with = "jiff_duration_serde_with")]
    pub left_stick_poll_interval: Duration,
    pub left_stick_dead_zone: f32,

    pub mouse_initial_speed: f32,
    pub mouse_max_speed: f32,
    pub mouse_ticks_to_reach_max_speed: f32,

    #[serde(with = "jiff_duration_serde_with")]
    pub right_stick_poll_interval: Duration,
    pub right_stick_trigger_zone: f32,
    pub right_stick_dead_zone: f32,

    pub alternative_activator: Option<String>,

    pub main: HashMap<String, Remap>,
    pub alt: HashMap<String, Remap>,
}

impl Config {
    pub fn new() -> anyhow::Result<Self> {
        let config_path = std::env::current_exe()?.with_extension("toml");
        let config_str = std::fs::read_to_string(&config_path).unwrap_or_default();
        let config_obj = toml::de::from_str::<Config>(&config_str).map_err(|error| anyhow::anyhow!("Unable to parse the config file: {error}"))?;

        if config_obj.left_stick_dead_zone <= 0.0 || config_obj.right_stick_trigger_zone <= 0.0 || config_obj.right_stick_dead_zone <= 0.0 {
            anyhow::bail!("Dead zone and trigger zone sizes must be positive");
        }

        if config_obj.right_stick_trigger_zone < config_obj.right_stick_dead_zone {
            anyhow::bail!("Trigger zone must not be smaller than dead zone");
        }

        if config_obj.mouse_initial_speed > config_obj.mouse_max_speed {
            anyhow::bail!("Mouse initial speed must not be higher than the max speed");
        }

        if let Some(activator) = &config_obj.alternative_activator
            && config_obj.main.contains_key(activator)
        {
            anyhow::bail!("Activator for alternative set is remapped");
        }

        Ok(config_obj)
    }

    pub fn get_remap(&self, input: &str, is_alternative: bool) -> Option<&Remap> {
        if is_alternative { &self.alt } else { &self.main }.get(input)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            key_repeat_initial_delay: Duration::from_millis(250),
            key_repeat_sub_delay: Duration::from_millis(40),

            left_stick_poll_interval: Duration::from_millis(10),
            left_stick_dead_zone: 0.05,

            mouse_initial_speed: 10.0,
            mouse_max_speed: 20.0,
            mouse_ticks_to_reach_max_speed: 30.0,

            right_stick_poll_interval: Duration::from_millis(50),
            right_stick_trigger_zone: 0.3,
            right_stick_dead_zone: 0.1,

            alternative_activator: None,

            main: HashMap::default(),
            alt: HashMap::default(),
        }
    }
}
