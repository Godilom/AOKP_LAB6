//! Лабораторная работа №3 по компьютерной графике (Rust / Bevy 0.19):
//! размещение графических объектов в составе сцены. Весь код лабы — в модуле `lab3`.

use bevy::prelude::*;

// Модуль графического объекта из задания.
mod graphic_object;
mod lab3;
#[cfg(test)]
mod tests;

/// Состояние программы: плагин лабы создаёт сцену при входе в него.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lab {
    Lab3,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Лаба 3: четыре объекта носиками к центру | R: вращение".into(),
                resolution: (1000, 700).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_state(Lab::Lab3)
        .add_plugins(lab3::Lab03Plugin)
        .run();
}
