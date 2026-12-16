//! Модель игры: уровень, правило хода игрока, правило хода монстра
//! и правила бомбы. Не зависит от сущностей, компонентов и систем движка.

mod bomb;
mod level;
mod rules;
mod wander;

pub use bomb::{explode, place_bomb};
pub use level::{Cell, Direction, Level};
pub use rules::{apply_move, plan_move};
pub use wander::{apply_monster_move, choose_direction};
