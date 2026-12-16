//! Фича «монстры»: компонент `Monster`, системы перемещения монстров
//! и гибели игрока, плагин. Правило выбора хода — в `logic::wander`.

mod components;
mod systems;

use bevy::prelude::*;

use crate::scene::setup_scene;
use crate::schedule::GameSet;
use systems::spawn_monsters;

pub use components::Monster;
pub use systems::{catch_player, move_monsters};

pub struct MonstersPlugin;

impl Plugin for MonstersPlugin {
    fn build(&self, app: &mut App) {
        // Фабрику создаёт setup_scene, поэтому монстры создаются после неё.
        app.add_systems(Startup, spawn_monsters.after(setup_scene))
            // Монстры ходят после игрока (его ход выполняет обсервер сразу
            // после этапа Input); гибель проверяется после всех ходов кадра.
            .add_systems(
                Update,
                (move_monsters, catch_player).chain().in_set(GameSet::Logic),
            );
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::game::{CurrentLevel, MoveRequest, apply_game_rules};
    use crate::logic::{Cell, Direction, Level};
    use crate::scene::{
        CellEntities, GameObject, GraphicObject, Player, TestLayout as BoardLayout,
    };

    /// Мир с уровнем, игроком и монстрами из описания уровня.
    fn world_with_level(text: &str) -> World {
        let level = Level::parse(text).unwrap();
        let layout = BoardLayout::new(level.width(), level.height());
        let object = |cell: IVec2| {
            let graphic = GraphicObject::new(Vec3::ZERO, 0.0, Handle::default(), Handle::default());
            GameObject::new(graphic, cell, layout)
        };
        let mut world = World::new();
        world.spawn((object(level.player()), Player));
        for (index, &cell) in level.monsters().iter().flatten().enumerate() {
            let monster = Monster {
                index,
                last_move: None,
            };
            world.spawn((object(cell), monster));
        }
        world.insert_resource(CurrentLevel(level));
        world.init_resource::<CellEntities>();
        world
    }

    /// Один кадр логики монстров. Наблюдателя StartMove в тесте нет,
    /// поэтому объекты не анимируются и ходят каждый вызов.
    fn monsters_step(world: &mut World) {
        world.run_system_once(move_monsters).unwrap();
        // Без игрока система гибели пропускается движком: это не ошибка.
        let _ = world.run_system_once(catch_player);
    }

    fn monsters(world: &World) -> Vec<IVec2> {
        world
            .resource::<CurrentLevel>()
            .0
            .monsters()
            .iter()
            .flatten()
            .copied()
            .collect()
    }

    fn player_alive(world: &mut World) -> bool {
        world
            .query_filtered::<(), With<Player>>()
            .iter(world)
            .count()
            == 1
    }

    #[test]
    fn monster_eats_player_and_game_goes_on() {
        // Из коридора монстр может пойти только к игроку.
        let mut world = world_with_level("######\n#@..M#\n######");
        world.add_observer(apply_game_rules);
        for _ in 0..3 {
            assert!(player_alive(&mut world));
            monsters_step(&mut world);
        }
        assert!(!player_alive(&mut world), "монстр вошёл в клетку игрока");
        assert!(!world.resource::<CurrentLevel>().0.player_alive());

        // Игрока нет: команда игнорируется, а монстр продолжает ходить.
        world.trigger(MoveRequest(Direction::Right));
        world.flush();
        assert_eq!(world.resource::<CurrentLevel>().0.moves(), 0);
        let mut visited = Vec::new();
        for _ in 0..6 {
            monsters_step(&mut world);
            visited.extend(monsters(&world));
        }
        visited.dedup();
        assert!(visited.len() > 1, "монстр продолжает ходить");
    }

    #[test]
    fn monsters_do_not_share_a_cell() {
        // Оба монстра могут пойти только в среднюю клетку.
        let mut world = world_with_level("#####\n#M.M#\n##@##\n#####");
        monsters_step(&mut world);
        let cells = monsters(&world);
        assert_ne!(cells[0], cells[1]);
        assert!(cells.contains(&IVec2::new(2, 1)));
    }

    #[test]
    fn locked_monster_stays_and_pushes_nothing() {
        let mut world = world_with_level("#####\n#Mo@#\n#####");
        monsters_step(&mut world);
        assert_eq!(monsters(&world), vec![IVec2::new(1, 1)]);
        let level = &world.resource::<CurrentLevel>().0;
        assert_eq!(level.cell(IVec2::new(2, 1)), Cell::Light);
        assert!(level.player_alive());
    }
}
