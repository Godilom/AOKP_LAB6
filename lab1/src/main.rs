//! Лабораторная работа №1 по компьютерной графике (Rust / Bevy 0.19):
//! инициализация Bevy и ECS, цвет и вращение тора. Весь код лабы — в модуле `lab1`.

use bevy::prelude::*;

mod lab1;
#[cfg(test)]
mod tests;

/// Состояние программы: плагин лабы создаёт сцену при входе в него.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lab {
    Lab1,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Лаба 1: цвет и вращение тора | Пробел, 1-5, A: авто".into(),
                resolution: (1000, 700).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_state(Lab::Lab1)
        .add_plugins(lab1::Lab01Plugin)
        .run();
}
