//! Общие помощники автотестов лаб 1–3 и проверка переключения лаб.
//! Файл восстановлен при переносе в общий репозиторий: в отчётах его листинга нет.

use std::time::Duration;

use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use bevy::{asset::AssetPlugin, prelude::*};

use super::{Lab, LabsPlugin};

/// Приложение без окна и рендера: время идёт ровно на `step_ms` за кадр.
pub fn test_app(start: Lab, step_ms: u64) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin, AssetPlugin::default()))
        // Клавиатура без InputPlugin: тест сам нажимает и отпускает клавиши.
        .init_resource::<ButtonInput<KeyCode>>()
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            step_ms,
        )))
        .add_plugins(LabsPlugin { start });
    // Первый кадр применяет начальное состояние и создаёт сцену.
    app.update();
    app
}

/// Нажимает клавиши на один кадр и отпускает их.
pub fn press(app: &mut App, keys: &[KeyCode]) {
    {
        let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        for key in keys {
            input.press(*key);
        }
    }
    app.update();
    let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    for key in keys {
        input.release(*key);
    }
    input.clear();
}

fn current(app: &App) -> Lab {
    *app.world().resource::<State<Lab>>().get()
}

#[test]
fn f_keys_and_tab_switch_labs() {
    let mut app = test_app(Lab::Lab1, 16);
    assert_eq!(current(&app), Lab::Lab1);
    press(&mut app, &[KeyCode::F2]);
    app.update();
    assert_eq!(current(&app), Lab::Lab2);
    press(&mut app, &[KeyCode::Tab]);
    app.update();
    assert_eq!(current(&app), Lab::Lab3);
    press(&mut app, &[KeyCode::Tab]);
    app.update();
    assert_eq!(current(&app), Lab::Lab1);
}

#[test]
fn lab_from_arg() {
    assert_eq!(Lab::from_arg("1"), Some(Lab::Lab1));
    assert_eq!(Lab::from_arg(" 3 "), Some(Lab::Lab3));
    assert_eq!(Lab::from_arg("9"), None);
}
