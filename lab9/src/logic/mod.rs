//! Модель игры: уровень, правило хода игрока и правило хода монстра.
//! Не зависит от сущностей, компонентов и систем движка.

mod level;
mod rules;
mod wander;

pub use level::{Cell, Direction, Level};
pub use rules::{apply_move, plan_move};
pub use wander::{apply_monster_move, choose_direction};
