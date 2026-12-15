//! Уровень: клетки карты, положение игрока, разбор файла уровня.

use std::fs;

use bevy::math::IVec2;

/// Содержимое клетки карты.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    /// Свободная клетка.
    Empty,
    /// Лёгкий объект: игрок может его толкать.
    Light,
    /// Тяжёлый объект: сдвинуть нельзя.
    Heavy,
    /// Граничный объект (внешняя стена): сдвинуть нельзя.
    Border,
}

impl Cell {
    /// Можно ли переместиться в клетку.
    pub fn is_free(self) -> bool {
        self == Cell::Empty
    }
}

/// Направление хода.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    /// Смещение на одну клетку: y растёт вниз по строкам карты.
    pub fn offset(self) -> IVec2 {
        match self {
            Direction::Left => IVec2::new(-1, 0),
            Direction::Right => IVec2::new(1, 0),
            Direction::Up => IVec2::new(0, -1),
            Direction::Down => IVec2::new(0, 1),
        }
    }
}

/// Уровень: размеры карты, клетки, положение игрока и счётчик ходов.
#[derive(Debug, Clone)]
pub struct Level {
    width: i32,
    height: i32,
    /// Клетки построчно: клетка (x, y) хранится по индексу `y * width + x`.
    cells: Vec<Cell>,
    player: IVec2,
    moves: u32,
}

impl Level {
    /// Разбор текстового описания уровня: строка файла — строка карты.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut rows: Vec<&str> = text.lines().collect();
        // Пустые строки в конце файла не считаются строками карты.
        while rows.last().is_some_and(|row| row.trim().is_empty()) {
            rows.pop();
        }
        if rows.is_empty() {
            return Err("уровень пуст".to_string());
        }

        let width = rows[0].chars().count();
        let mut cells = Vec::with_capacity(width * rows.len());
        let mut player = None;

        for (y, row) in rows.iter().enumerate() {
            let length = row.chars().count();
            if length != width {
                return Err(format!(
                    "строка {}: длина {length}, а должна быть {width}",
                    y + 1
                ));
            }

            for (x, symbol) in row.chars().enumerate() {
                let cell = match symbol {
                    '.' => Cell::Empty,
                    'o' => Cell::Light,
                    'X' => Cell::Heavy,
                    '#' => Cell::Border,
                    '@' => {
                        if player.is_some() {
                            return Err(format!("строка {}: второй игрок", y + 1));
                        }
                        player = Some(IVec2::new(x as i32, y as i32));
                        Cell::Empty
                    }
                    other => {
                        return Err(format!(
                            "строка {}, столбец {}: неизвестный символ '{other}'",
                            y + 1,
                            x + 1
                        ));
                    }
                };
                cells.push(cell);
            }
        }

        let player = player.ok_or_else(|| "на карте нет игрока '@'".to_string())?;

        Ok(Self {
            width: width as i32,
            height: rows.len() as i32,
            cells,
            player,
            moves: 0,
        })
    }

    /// Чтение файла уровня и разбор его методом `parse`.
    pub fn load(path: &str) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
        Self::parse(&text).map_err(|error| format!("{path}: {error}"))
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    /// Содержимое клетки. Клетки за пределами карты — граничные объекты,
    /// поэтому правилам не нужно отдельно проверять выход за край.
    pub fn cell(&self, position: IVec2) -> Cell {
        self.index(position)
            .map_or(Cell::Border, |index| self.cells[index])
    }

    pub fn player(&self) -> IVec2 {
        self.player
    }

    pub fn moves(&self) -> u32 {
        self.moves
    }

    /// Все непустые клетки: координаты и содержимое.
    pub fn objects(&self) -> impl Iterator<Item = (IVec2, Cell)> + '_ {
        self.cells
            .iter()
            .enumerate()
            .filter(|(_, cell)| !cell.is_free())
            .map(|(index, &cell)| {
                let index = index as i32;
                (IVec2::new(index % self.width, index / self.width), cell)
            })
    }

    /// Переносит содержимое клетки `from` в клетку `to`.
    pub(super) fn move_cell(&mut self, from: IVec2, to: IVec2) {
        if let (Some(from), Some(to)) = (self.index(from), self.index(to)) {
            self.cells[to] = self.cells[from];
            self.cells[from] = Cell::Empty;
        }
    }

    /// Переносит игрока в клетку `to` и увеличивает счётчик ходов.
    pub(super) fn move_player(&mut self, to: IVec2) {
        self.player = to;
        self.moves += 1;
    }

    fn index(&self, position: IVec2) -> Option<usize> {
        let inside =
            (0..self.width).contains(&position.x) && (0..self.height).contains(&position.y);
        inside.then(|| (position.y * self.width + position.x) as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_reads_cells_and_player() {
        let level = Level::parse("####\n#@o#\n#X.#\n####\n").unwrap();
        assert_eq!((level.width(), level.height()), (4, 4));
        assert_eq!(level.player(), IVec2::new(1, 1));
        assert_eq!(level.cell(IVec2::new(1, 1)), Cell::Empty);
        assert_eq!(level.cell(IVec2::new(2, 1)), Cell::Light);
        assert_eq!(level.cell(IVec2::new(1, 2)), Cell::Heavy);
        assert_eq!(level.cell(IVec2::new(0, 0)), Cell::Border);
        assert_eq!(level.moves(), 0);
        assert_eq!(level.objects().count(), 14);
    }

    #[test]
    fn parse_rejects_bad_input() {
        assert!(Level::parse("").is_err(), "пустой файл");
        assert!(Level::parse("###\n#.#\n###").is_err(), "нет игрока");
        assert!(Level::parse("####\n#@@#\n####").is_err(), "два игрока");
        assert!(
            Level::parse("####\n#@#\n####").is_err(),
            "строки разной длины"
        );

        let error = Level::parse("###\n#@#\n#?#\n###").unwrap_err();
        assert!(error.contains("строка 3, столбец 2"), "{error}");
    }

    #[test]
    fn outside_of_map_is_border() {
        let level = Level::parse("@.").unwrap();
        assert_eq!(level.cell(IVec2::new(-1, 0)), Cell::Border);
        assert_eq!(level.cell(IVec2::new(2, 0)), Cell::Border);
        assert_eq!(level.cell(IVec2::new(0, 1)), Cell::Border);
    }

    #[test]
    fn real_level_file_is_valid() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/levels/level01.txt");
        let level = Level::load(path).unwrap();
        assert_eq!((level.width(), level.height()), (21, 21));
        assert_eq!(level.player(), IVec2::new(1, 19));
    }
}
