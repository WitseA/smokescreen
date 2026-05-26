use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameType {
    SecretHitler,
    Wavelength,
    Impostor,
}

impl GameType {
    pub fn as_str(self) -> &'static str {
        match self {
            GameType::SecretHitler => "secret_hitler",
            GameType::Wavelength => "wavelength",
            GameType::Impostor => "impostor",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "secret_hitler" => Some(GameType::SecretHitler),
            "wavelength" => Some(GameType::Wavelength),
            "impostor" => Some(GameType::Impostor),
            _ => None,
        }
    }

    pub fn min_players(self) -> u8 {
        match self {
            GameType::SecretHitler => 5,
            GameType::Wavelength => 3,
            GameType::Impostor => 4,
        }
    }

    pub fn max_players(self) -> u8 {
        10
    }
}
