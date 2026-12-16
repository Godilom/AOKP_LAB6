# Как работает программа на Bevy: ECS, расписание, триггеры и обсерверы (ЛР №7–10)

## 1. ECS — из чего состоит программа

Bevy построен по схеме **ECS (Entity — Component — System)**.

| Понятие | Что это | В нашей программе |
|---|---|---|
| **Сущность (Entity)** | Просто номер, «пустой объект» | Каждый куб, игрок, плоскость, камера, источник света |
| **Компонент (Component)** | Данные, прикреплённые к сущности | `GameObject`, `Player`, `Transform`, `Mesh3d`, `MeshMaterial3d`, `PointLight` |
| **Ресурс (Resource)** | Данные в одном экземпляре на всю программу | `CurrentLevel`, `CellEntities`, `CameraRig`, `SceneLight`, `GameObjectFactory` |
| **Система (System)** | Обычная функция, которую движок вызывает сам | `read_player_input`, `animate_game_objects`, `sync_game_objects` … |

Своих циклов «для каждого объекта нарисовать» в программе нет: мы только создаём сущности с компонентами,
а движок сам рисует всё, у чего есть `Mesh3d` + `MeshMaterial3d` + `Transform`.

Система получает данные через **параметры**, движок подставляет их сам:

| Параметр | Значение |
|---|---|
| `Res<T>` / `ResMut<T>` | Чтение / изменение ресурса |
| `Query<&mut GameObject, Without<Player>>` | Все сущности с `GameObject`, но без `Player` |
| `Single<(Entity, &GameObject), With<Player>>` | Ровно одна сущность — игрок |
| `Changed<GameObject>` | Только сущности, у которых компонент изменился |
| `Commands` | Отложенные команды: создать сущность, добавить компонент, **запустить событие** |
| `Time`, `ButtonInput<KeyCode>` | Встроенные ресурсы: время кадра, клавиатура |

## 2. App, плагины, расписание

```rust
App::new()
    .add_plugins(DefaultPlugins...)            // окно, ввод, рендер, ассеты
    .add_plugins((SchedulePlugin, GamePlugin, ScenePlugin, CameraPlugin, HudPlugin))
    .run();                                    // бесконечный цикл кадров
```

Плагин — это `impl Plugin` с методом `build`, в котором он регистрирует свои ресурсы, системы и обсерверы.

Расписания:

- **Startup** — один раз при запуске: `setup_scene` (фабрика + все объекты), `spawn_scene_light`, `spawn_camera`;
- **Update** — каждый кадр, по этапам `GameSet` (задаёт `SchedulePlugin`):

```
Input      read_player_input, simulate_camera, read_ground_keys, read_bomb_key, read_pbr_key
   │       ← здесь применяются команды: срабатывают обсерверы apply_game_rules, on_start_move
Logic      place_bomb_system → move_monsters → catch_player → explode_bombs   (ЛР №9–10)
Animation  animate_game_objects
Render     sync_game_objects, apply_light, apply_camera_transform,
           apply_ground_texture, show_new_bombs, apply_pbr_view, update_window_title
   │
движок рисует кадр
```

Системы одного этапа движок может выполнять параллельно, если они не трогают одни и те же данные.

`Commands` не выполняются сразу: они копятся и применяются в **точке синхронизации** между этапами
(Bevy вставляет её сам, когда одна система с `Commands` стоит перед другой).

## 3. Триггеры и обсерверы

**Событие (Event)** — структура с `#[derive(Event)]` (или `#[derive(EntityEvent)]`, если у события есть целевая сущность).

**Триггер** — запуск события: `commands.trigger(MoveRequest(direction))`.

**Обсервер (observer)** — функция, первый параметр которой `On<Событие>`. Она **не стоит в расписании** и не вызывается
каждый кадр: движок вызывает её **сразу, когда событие запущено**. Регистрируется `app.add_observer(функция)`.

| | Система | Обсервер |
|---|---|---|
| Когда работает | Каждый кадр, по расписанию | Только когда пришло его событие |
| Как подключается | `add_systems(Update, f)` | `add_observer(f)` или `.observe(f)` у сущности |
| Первый параметр | любой | `On<Событие>` |

### Какие триггеры и обсерверы есть в ЛР7

| Событие | Кто триггерит | Обсервер | Что делает обсервер |
|---|---|---|---|
| `MoveRequest(Direction)` — `Event` | `read_player_input`, когда нажата W/A/S/D | `apply_game_rules` (game.rs) | Проверяет ход `plan_move`, применяет `apply_move`, триггерит `StartMove` |
| `StartMove { entity, direction, speed }` — `EntityEvent` | `apply_game_rules` для игрока и для сдвинутого куба | `on_start_move` (scene) | Вызывает `start_move` у **этой** сущности |
| `MoveFinished { entity }` — `EntityEvent` | `animate_game_objects`, когда объект доехал | `on_player_arrived` — повешен **только на игрока** через `.observe(...)` | Пишет в консоль клетку игрока |
| `Add` для `Player` — встроенное событие | движок, когда игроку добавлен компонент `Player` | `on_player_added` | Пишет, где появился игрок |

Цепочка при нажатии W, когда перед игроком жёлтый куб:

```
read_player_input ──trigger──► MoveRequest(Up)
                                   │
                         apply_game_rules (observer)
                         plan_move → можно, pushed = куб
                         apply_move → модель изменена, ходов +1
                         ├─trigger──► StartMove { куб }   ──► on_start_move → куб.start_move
                         └─trigger──► StartMove { игрок } ──► on_start_move → игрок.start_move
кадры…  animate_game_objects → simulate … progress = 1
                         └─trigger──► MoveFinished { игрок } ──► on_player_arrived → «Игрок в клетке …»
```

Зачем так:

- клавиатура ничего не знает о правилах, правила — о том, как объект двигается на экране;
- логика выполняется **только когда есть команда**, а не проверяется каждый кадр;
- `EntityEvent` адресован конкретной сущности, на неё можно повесить свой обсервер (`.observe`);
- цепочку можно проверить тестом без окна: тест `scene::tests::move_request_runs_observers`
  делает `world.trigger(MoveRequest(Right))` и проверяет, что уровень изменился и игрок с кубом поехали.

## 4. Что происходит за один кадр (кратко)

1. Bevy обновляет время и клавиатуру.
2. **Input**: камера крутится стрелками; при нажатой клавише триггерится `MoveRequest`.
3. Применяются команды → срабатывают обсерверы: правила, запуск движения.
4. **Animation**: движущиеся объекты продвигаются на `скорость × время кадра`.
5. **Render**: новые координаты → `Transform` (только у изменившихся), свет, камера, заголовок.
6. Движок рисует кадр и начинает следующий.
