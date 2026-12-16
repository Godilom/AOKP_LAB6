//! Компонент бомбы.

use bevy::prelude::*;

use crate::config::BOMB_DELAY;

/// Бомба: взрывается, когда истекает таймер. Отдельного флага «бомба
/// установлена» нет — им служит наличие сущности с этим компонентом
/// (а в модели — `Level::bomb`).
#[derive(Component, Debug, Clone)]
pub struct Bomb {
    /// Время до взрыва.
    pub timer: Timer,
}

impl Default for Bomb {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(BOMB_DELAY, TimerMode::Once),
        }
    }
}

impl Bomb {
    pub fn seconds_left(&self) -> f32 {
        self.timer.remaining_secs()
    }
}
