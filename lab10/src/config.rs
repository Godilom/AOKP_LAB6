//! Настройки программы: пути к файлам, скорости, камера и источник света.

use bevy::math::Vec3;

pub const WINDOW_TITLE: &str = "Lab10";
pub const WINDOW_WIDTH: u32 = 1000;
pub const WINDOW_HEIGHT: u32 = 700;

/// Файл карты уровня.
pub const LEVEL_PATH: &str = "assets/levels/level01.txt";
/// Описание внешнего вида игровых объектов.
pub const GAME_OBJECTS_PATH: &str = "assets/GameObjectsDescription.json";
/// Меш и материал основания сцены.
pub const PLANE_MESH_PATH: &str = "assets/meshes/SimplePlane.obj";
pub const PLANE_MATERIAL_PATH: &str = "assets/materials/PlaneMaterial.txt";

/// Размер клетки карты в единицах сцены.
pub const CELL_SIZE: f32 = 1.0;
/// Высота центров объектов: меши 1 × 1 × 1 с центром в начале координат.
pub const OBJECT_HEIGHT: f32 = 0.5;

/// Скорость перемещения игрока, клеток в секунду.
pub const PLAYER_SPEED: f32 = 3.0;
/// Скорость перемещения игрока, толкающего лёгкий объект, клеток в секунду.
pub const PUSH_SPEED: f32 = 2.0;
/// Скорость перемещения монстров, клеток в секунду.
pub const MONSTER_SPEED: f32 = 2.0;

/// Текстуры основания: песок 1024 × 1024 и цветовой шум 256 × 256.
pub const GROUND_TEXTURE_FILE: &str = "assets/textures/plane.jpg";
pub const NOISE_TEXTURE_FILE: &str = "assets/textures/noise.png";
/// Размер наглядной текстуры «уровни мип-карт» (строится в программе).
pub const MIP_LEVELS_TEXTURE_SIZE: u32 = 256;
/// Сколько раз текстура повторяется вдоль каждой стороны основания.
pub const GROUND_TEXTURE_REPEAT: f32 = 4.0;
/// Время от установки бомбы до взрыва, секунд.
pub const BOMB_DELAY: f32 = 3.0;
/// Зона поражения: клеток по горизонтали и вертикали от бомбы.
pub const BLAST_RADIUS: i32 = 2;

/// Наибольшая степень анизотропной фильтрации.
pub const MAX_ANISOTROPY: u16 = 8;

/// Начальная позиция камеры.
pub const CAMERA_POSITION: Vec3 = Vec3::new(14.0, 26.0, 24.0);

/// Позиция точечного источника света.
pub const LIGHT_POSITION: Vec3 = Vec3::new(8.0, 10.0, 6.0);
/// Световой поток источника, люмены.
pub const LIGHT_INTENSITY: f32 = 6_000_000.0;
/// Радиус действия источника.
pub const LIGHT_RANGE: f32 = 50.0;
/// Яркость фонового освещения, кд/м².
pub const AMBIENT_BRIGHTNESS: f32 = 80.0;
