//! Модель игры: уровень и правила перемещения.
//! Не зависит от сущностей, компонентов и систем движка.

mod level;
mod rules;

pub use level::{Cell, Direction, Level};
pub use rules::{apply_move, plan_move};
