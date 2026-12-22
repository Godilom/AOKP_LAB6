//! Лабораторная работа №2 по компьютерной графике (Rust / Bevy 0.19):
//! glam, контейнер Vec и автоматическая смена цвета. Весь код лабы — в модуле `lab2`.

use bevy::prelude::*;

mod lab2;
#[cfg(test)]
mod tests;

/// Состояние программы: плагин лабы создаёт сцену при входе в него.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lab {
    Lab2,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Лаба 2: авто-смена цвета, glam и Vec | Пробел, 1-5, L: плавно".into(),
                resolution: (1000, 700).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_state(Lab::Lab2)
        .add_plugins(lab2::Lab02Plugin)
        .run();
}
