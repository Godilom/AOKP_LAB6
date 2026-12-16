//! Правило перемещения монстра. Не обращается ни к миру ECS,
//! ни к генератору случайных чисел: оба передаются функциями.

use bevy::math::IVec2;

use super::level::{Direction, Level};

/// Выбирает направление хода монстра из клетки `from`.
///
/// - рассматриваются направления в свободные соседние клетки;
/// - если таких направлений больше одного, направление, обратное
///   последнему ходу, исключается: монстр не топчется на месте, а идёт
///   дальше по коридору и разворачивается только в тупике;
/// - из оставшихся направлений одно выбирает функция `pick`: она получает
///   количество вариантов и возвращает номер выбранного;
/// - если свободных клеток нет, монстр заперт и остаётся на месте (`None`).
pub fn choose_direction(
    from: IVec2,
    last_move: Option<Direction>,
    is_free: impl Fn(IVec2) -> bool,
    pick: impl FnOnce(usize) -> usize,
) -> Option<Direction> {
    let mut options: Vec<Direction> = Direction::ALL
        .into_iter()
        .filter(|direction| is_free(from + direction.offset()))
        .collect();
    if options.len() > 1
        && let Some(back) = last_move.map(Direction::opposite)
    {
        options.retain(|&direction| direction != back);
    }
    if options.is_empty() {
        return None;
    }
    options.get(pick(options.len())).copied()
}

/// Переносит монстра с номером `index` на клетку в направлении `direction`.
/// Направление должно быть выбрано функцией `choose_direction`.
pub fn apply_monster_move(level: &mut Level, index: usize, direction: Direction) {
    if let Some(from) = level.monster(index) {
        level.move_monster(index, from + direction.offset());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Функция «клетка свободна» по карте из строк: '.' — свободно.
    fn map(rows: &'static [&'static str]) -> impl Fn(IVec2) -> bool {
        move |cell: IVec2| {
            rows.get(cell.y as usize)
                .and_then(|row| row.as_bytes().get(cell.x as usize))
                .is_some_and(|&symbol| symbol == b'.')
        }
    }

    #[test]
    fn keeps_going_along_corridor() {
        let free = map(&["#####", "#...#", "#####"]);
        // Шёл вправо: позади свободно, но обратное направление исключено.
        let only_one = |n| {
            assert_eq!(n, 1);
            0
        };
        assert_eq!(
            choose_direction(IVec2::new(2, 1), Some(Direction::Right), free, only_one),
            Some(Direction::Right)
        );
    }

    #[test]
    fn turns_back_only_in_dead_end() {
        let free = map(&["####", "#..#", "####"]);
        // Шёл вправо и упёрся: единственный вариант — развернуться.
        assert_eq!(
            choose_direction(IVec2::new(2, 1), Some(Direction::Right), free, |_| 0),
            Some(Direction::Left)
        );
    }

    #[test]
    fn random_choice_at_crossroads() {
        let free = map(&["#####", "##.##", "#...#", "##.##", "#####"]);
        // Пришёл сверху (шёл вниз): варианты — влево, вправо, вниз.
        let options = |n| {
            assert_eq!(n, 3, "обратное направление исключено");
            n - 1
        };
        assert_eq!(
            choose_direction(IVec2::new(2, 2), Some(Direction::Down), free, options),
            Some(Direction::Down)
        );
    }

    #[test]
    fn locked_monster_stays() {
        let free = map(&["###", "#.#", "###"]);
        assert_eq!(choose_direction(IVec2::new(1, 1), None, free, |_| 0), None);
    }
}
