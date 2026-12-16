//! Фича «основание»: плоскость с текстурой, выбор текстуры
//! и режима фильтрации.

mod components;
mod systems;

use bevy::prelude::*;

use crate::schedule::GameSet;
use systems::{apply_ground_texture, read_ground_keys, spawn_ground};

pub use components::{Ground, GroundTexture, TextureFilter, UseMipmaps};

pub struct GroundPlugin;

impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_ground)
            .add_systems(Update, read_ground_keys.in_set(GameSet::Input))
            .add_systems(Update, apply_ground_texture.in_set(GameSet::Render));
    }
}
