//! Правила игры: проверка хода и его применение.

use bevy::math::IVec2;

use super::level::{Cell, Direction, Level};

/// Последствия допустимого хода.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    /// Направление хода.
    pub direction: Direction,
    /// Клетка игрока до хода.
    pub from: IVec2,
    /// Клетка игрока после хода.
    pub to: IVec2,
    /// Лёгкий объект, который игрок толкает: его клетка до хода
    /// (после хода объект окажется на клетку дальше).
    /// `None`, если игрок ничего не толкает.
    pub pushed: Option<IVec2>,
}

/// Проверяет ход по правилам и возвращает его описание или `None`,
/// если ход невозможен. Уровень не изменяется.
pub fn plan_move(level: &Level, direction: Direction) -> Option<Move> {
    if !level.player_alive() {
        return None;
    }
    let from = level.player();
    let to = from + direction.offset();
    let behind = to + direction.offset();

    // Клетки монстра и бомбы заняты, а толкать монстра и бомбу нельзя.
    if level.has_monster(to) || level.bomb() == Some(to) {
        return None;
    }
    // Все варианты перечислены без «_»: новый вид клетки не пропустится.
    // Лёгкий блок нельзя затолкать ни в блок, ни в клетку монстра.
    let pushed = match level.cell(to) {
        Cell::Empty => None,
        Cell::Light if level.is_free(behind) => Some(to),
        Cell::Light | Cell::Heavy | Cell::Border => return None,
    };

    Some(Move {
        direction,
        from,
        to,
        pushed,
    })
}

/// Применяет проверенный ход: переносит лёгкий объект и игрока.
pub fn apply_move(level: &mut Level, step: &Move) {
    if let Some(object) = step.pushed {
        level.move_cell(object, object + step.direction.offset());
    }
    level.move_player(step.to);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level(text: &str) -> Level {
        Level::parse(text).unwrap()
    }

    #[test]
    fn walk_into_empty_cell() {
        let mut level = level("#####\n#@..#\n#####");
        let step = plan_move(&level, Direction::Right).unwrap();
        assert_eq!(step.from, IVec2::new(1, 1));
        assert_eq!(step.to, IVec2::new(2, 1));
        assert_eq!(step.pushed, None);

        apply_move(&mut level, &step);
        assert_eq!(level.player(), IVec2::new(2, 1));
        assert_eq!(level.moves(), 1);
    }

    #[test]
    fn walls_and_heavy_objects_block() {
        let level = level("#####\n#@X.#\n#####");
        assert_eq!(plan_move(&level, Direction::Right), None);
        assert_eq!(plan_move(&level, Direction::Left), None);
        assert_eq!(plan_move(&level, Direction::Up), None);
        assert_eq!(plan_move(&level, Direction::Down), None);
    }

    #[test]
    fn push_light_object_into_free_cell() {
        let mut level = level("######\n#@o..#\n######");
        let step = plan_move(&level, Direction::Right).unwrap();
        assert_eq!(step.pushed, Some(IVec2::new(2, 1)));

        apply_move(&mut level, &step);
        assert_eq!(level.player(), IVec2::new(2, 1));
        assert_eq!(level.cell(IVec2::new(2, 1)), Cell::Empty);
        assert_eq!(level.cell(IVec2::new(3, 1)), Cell::Light);
        assert_eq!(level.moves(), 1);
    }

    #[test]
    fn light_object_cannot_be_pushed_into_obstacle() {
        assert_eq!(
            plan_move(&level("#####\n#@oX#\n#####"), Direction::Right),
            None
        );
        assert_eq!(
            plan_move(&level("#####\n#@oo#\n#####"), Direction::Right),
            None
        );
        assert_eq!(
            plan_move(&level("####\n#@o#\n####"), Direction::Right),
            None
        );
    }

    #[test]
    fn monster_cell_is_occupied() {
        // В клетку монстра нельзя войти и нельзя затолкать в неё блок.
        assert_eq!(
            plan_move(&level("#####\n#@M.#\n#####"), Direction::Right),
            None
        );
        assert_eq!(
            plan_move(&level("######\n#@oM.#\n######"), Direction::Right),
            None
        );
    }

    #[test]
    fn bomb_cell_is_occupied() {
        let mut level = level("######\n#.@o.#\n######");
        crate::logic::place_bomb(&mut level);
        // Бомба под игроком; отойти можно, вернуться на бомбу — нет.
        let step = plan_move(&level, Direction::Left).unwrap();
        apply_move(&mut level, &step);
        assert_eq!(plan_move(&level, Direction::Right), None);
        // Лёгкий блок нельзя затолкать на бомбу.
        let mut level = super::Level::parse("######\n#@o..#\n######").unwrap();
        level.set_bomb(Some(IVec2::new(3, 1)));
        assert_eq!(plan_move(&level, Direction::Right), None);
    }

    #[test]
    fn dead_player_cannot_move() {
        let mut level = level("#####\n#@.M#\n#####");
        crate::logic::apply_monster_move(&mut level, 0, Direction::Left);
        crate::logic::apply_monster_move(&mut level, 0, Direction::Left);
        assert!(!level.player_alive());
        assert_eq!(plan_move(&level, Direction::Right), None);
    }

    #[test]
    fn rejected_move_changes_nothing() {
        let level = level("#####\n#@oX#\n#####");
        assert_eq!(plan_move(&level, Direction::Right), None);
        assert_eq!(level.player(), IVec2::new(1, 1));
        assert_eq!(level.cell(IVec2::new(2, 1)), Cell::Light);
        assert_eq!(level.moves(), 0);
    }
}
