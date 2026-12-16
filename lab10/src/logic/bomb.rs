//! Правила бомбы: установка и взрыв. Правило взрыва `blast` не обращается
//! ни к миру ECS, ни к уровню: содержимое клеток передаётся функцией.

use bevy::math::IVec2;

use super::level::{Cell, Direction, Level};

/// Объект в клетке с точки зрения взрыва.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// Разрушается взрывом: лёгкий блок, игрок, монстр.
    Fragile,
    /// Не разрушается и задерживает взрыв: тяжёлый и граничный блоки.
    Solid,
}

/// Клетки, объекты в которых уничтожает бомба в клетке `center`.
///
/// - объект в клетке самой бомбы (игрок, не успевший отойти) поражается;
/// - в каждом из четырёх направлений взрыв проходит не дальше `radius`
///   клеток и останавливается на первом объекте: разрушаемый объект
///   уничтожается, неразрушаемый закрывает клетки за собой;
/// - по диагонали взрыв не распространяется.
pub fn blast(
    center: IVec2,
    radius: i32,
    target_at: impl Fn(IVec2) -> Option<Target>,
) -> Vec<IVec2> {
    let mut hits = Vec::new();
    if target_at(center) == Some(Target::Fragile) {
        hits.push(center);
    }
    for direction in Direction::ALL {
        for step in 1..=radius {
            let cell = center + direction.offset() * step;
            match target_at(cell) {
                None => continue,
                Some(Target::Fragile) => hits.push(cell),
                Some(Target::Solid) => {}
            }
            // Первый объект на луче останавливает взрыв.
            break;
        }
    }
    hits
}

/// Ставит бомбу в клетку игрока. `None` — нельзя: игрок погиб
/// или на поле уже есть бомба.
pub fn place_bomb(level: &mut Level) -> Option<IVec2> {
    if !level.player_alive() || level.bomb().is_some() {
        return None;
    }
    let cell = level.player();
    level.set_bomb(Some(cell));
    Some(cell)
}

/// Взрывает бомбу: уничтожает объекты в поражённых клетках и освобождает
/// клетку бомбы. Возвращает поражённые клетки.
pub fn explode(level: &mut Level, radius: i32) -> Vec<IVec2> {
    let Some(center) = level.bomb() else {
        return Vec::new();
    };
    let target_at = |cell: IVec2| match level.cell(cell) {
        Cell::Heavy | Cell::Border => Some(Target::Solid),
        Cell::Light => Some(Target::Fragile),
        Cell::Empty
            if level.has_monster(cell) || (level.player_alive() && level.player() == cell) =>
        {
            Some(Target::Fragile)
        }
        Cell::Empty => None,
    };
    let hits = blast(center, radius, target_at);
    for &cell in &hits {
        level.destroy(cell);
    }
    level.set_bomb(None);
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Содержимое клеток по карте из строк: o — разрушаемый, X — нет.
    fn targets(rows: &'static [&'static str]) -> impl Fn(IVec2) -> Option<Target> {
        move |cell: IVec2| match rows
            .get(cell.y as usize)
            .and_then(|row| row.as_bytes().get(cell.x as usize))
        {
            Some(b'o') => Some(Target::Fragile),
            Some(b'X') | None => Some(Target::Solid),
            Some(_) => None,
        }
    }

    #[test]
    fn first_object_on_each_ray_is_hit() {
        // Бомба в центре (3, 3); вправо: o, o — поражён только первый.
        let rows = &[
            "XXXXXXX", "X..o..X", "X.....X", "X..*ooX", "X.....X", "X..X..X", "XXXXXXX",
        ];
        let mut hits = blast(IVec2::new(3, 3), 2, targets(rows));
        hits.sort_by_key(|cell| (cell.x, cell.y));
        // Вверх: (3, 1) на расстоянии 2; вправо: (4, 3); вниз: X — ничего;
        // влево: пусто до радиуса.
        assert_eq!(hits, vec![IVec2::new(3, 1), IVec2::new(4, 3)]);
    }

    #[test]
    fn radius_and_diagonal_are_respected() {
        let rows = &["o...o", ".....", "..*..", ".....", "o...o"];
        // Объекты только по диагонали и за радиусом — ничего не поражено.
        assert!(blast(IVec2::new(2, 2), 1, targets(rows)).is_empty());
        let rows = &["...", "o*.", "..."];
        assert_eq!(
            blast(IVec2::new(1, 1), 2, targets(rows)),
            vec![IVec2::new(0, 1)]
        );
    }

    #[test]
    fn explosion_destroys_blocks_monsters_and_careless_player() {
        // Игрок стоит на бомбе, справа — лёгкий блок, слева через клетку —
        // монстр, за лёгким блоком ещё один лёгкий блок (уцелеет).
        let mut level = Level::parse("########\n#M.@oo.#\n###X####\n########").unwrap();
        assert_eq!(place_bomb(&mut level), Some(IVec2::new(3, 1)));
        assert_eq!(
            place_bomb(&mut level),
            None,
            "вторую бомбу поставить нельзя"
        );
        let hits = explode(&mut level, 2);
        assert_eq!(hits.len(), 3, "игрок в клетке бомбы, первый блок и монстр");
        assert!(!level.player_alive());
        assert_eq!(level.cell(IVec2::new(4, 1)), Cell::Empty);
        assert_eq!(level.cell(IVec2::new(5, 1)), Cell::Light);
        assert_eq!(
            level.cell(IVec2::new(3, 2)),
            Cell::Heavy,
            "тяжёлый не разрушается"
        );
        assert_eq!(level.monster(0), None, "монстр в 2 клетках уничтожен");
        assert_eq!(level.bomb(), None);
    }

    #[test]
    fn first_object_shields_the_rest() {
        let mut level = Level::parse("#######\n#@.M..#\n#######").unwrap();
        level.set_bomb(Some(IVec2::new(1, 1)));
        // Игрок отошёл на клетку: он первый на луче и закрывает монстра.
        level.move_player(IVec2::new(2, 1));
        let hits = explode(&mut level, 2);
        // Вправо первый на луче — игрок (2, 1): монстр за ним уцелел.
        assert_eq!(hits, vec![IVec2::new(2, 1)]);
        assert_eq!(level.monster(0), Some(IVec2::new(3, 1)));
    }
}
