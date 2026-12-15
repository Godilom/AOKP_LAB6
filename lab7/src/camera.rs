//! Направленная камера из ЛР №4 и её плагин.

use bevy::prelude::*;

use crate::config::CAMERA_POSITION;
use crate::schedule::GameSet;

/// Минимальный и максимальный угол возвышения камеры.
const MIN_ANGLE_Y_DEG: f32 = 5.0;
const MAX_ANGLE_Y_DEG: f32 = 85.0;

/// Минимальное и максимальное расстояние до точки наблюдения.
const MIN_RADIUS: f32 = 5.0;
const MAX_RADIUS: f32 = 100.0;

#[derive(Resource)]
pub struct CameraRig {
    /// Расстояние от камеры до точки наблюдения.
    radius: f32,

    /// Горизонтальный угол поворота камеры вокруг оси Oy, в градусах.
    angle_x_deg: f32,

    /// Угол возвышения камеры над горизонтальной плоскостью, в градусах.
    angle_y_deg: f32,

    /// Текущая позиция камеры в глобальной системе координат.
    position: Vec3,
}

impl CameraRig {
    pub fn new(position: Vec3) -> Self {
        let mut camera = Self {
            radius: 0.0,
            angle_x_deg: 0.0,
            angle_y_deg: 0.0,
            position: Vec3::ZERO,
        };

        camera.set_position(position);
        camera
    }

    /// Устанавливает позицию камеры по декартовым координатам,
    /// пересчитывая внутренние сферические параметры.
    fn set_position(&mut self, position: Vec3) {
        let length = position.length();

        // Защита от нулевой или почти нулевой позиции.
        if length <= f32::EPSILON {
            self.radius = MIN_RADIUS;
            self.angle_x_deg = 0.0;
            self.angle_y_deg = MIN_ANGLE_Y_DEG;
            self.recalculate_position();
            return;
        }

        // Расстояние до точки наблюдения ограничивается допустимым диапазоном.
        self.radius = length.clamp(MIN_RADIUS, MAX_RADIUS);

        // Вертикальный угол определяется через отношение высоты к расстоянию.
        let vertical_ratio = (position.y / length).clamp(-1.0, 1.0);
        self.angle_y_deg = vertical_ratio
            .asin()
            .to_degrees()
            .clamp(MIN_ANGLE_Y_DEG, MAX_ANGLE_Y_DEG);

        // Горизонтальный угол определяется через проекцию позиции
        // на горизонтальную плоскость.
        let horizontal_length = Vec3::new(position.x, 0.0, position.z).length();

        self.angle_x_deg = if horizontal_length <= f32::EPSILON {
            // Камера строго над центром сцены — угол считается нулевым.
            0.0
        } else {
            position.z.atan2(position.x).to_degrees().rem_euclid(360.0)
        };

        // Пересчитываем позицию, чтобы убрать возможные ошибки округления.
        self.recalculate_position();
    }

    pub fn rotate_left_right(&mut self, degrees: f32) {
        self.angle_x_deg = (self.angle_x_deg + degrees).rem_euclid(360.0);
        self.recalculate_position();
    }

    pub fn rotate_up_down(&mut self, degrees: f32) {
        self.angle_y_deg = (self.angle_y_deg + degrees).clamp(MIN_ANGLE_Y_DEG, MAX_ANGLE_Y_DEG);
        self.recalculate_position();
    }

    pub fn zoom_in_out(&mut self, distance: f32) {
        self.radius = (self.radius + distance).clamp(MIN_RADIUS, MAX_RADIUS);
        self.recalculate_position();
    }

    /// Transform для сущности камеры: камера стоит в своей позиции и смотрит
    /// в центр сцены (аналог gluLookAt).
    pub fn transform(&self) -> Transform {
        Transform::from_translation(self.position).looking_at(Vec3::ZERO, Vec3::Y)
    }

    fn recalculate_position(&mut self) {
        let angle_x_rad = self.angle_x_deg.to_radians();
        let angle_y_rad = self.angle_y_deg.to_radians();

        let horizontal_radius = self.radius * angle_y_rad.cos();

        self.position = Vec3::new(
            horizontal_radius * angle_x_rad.cos(),
            self.radius * angle_y_rad.sin(),
            horizontal_radius * angle_x_rad.sin(),
        );
    }
}

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(CameraRig::new(CAMERA_POSITION))
            .add_systems(Startup, spawn_camera)
            .add_systems(Update, simulate_camera.in_set(GameSet::Input))
            .add_systems(Update, apply_camera_transform.in_set(GameSet::Render));
    }
}

fn spawn_camera(mut commands: Commands, camera: Res<CameraRig>) {
    commands.spawn((Camera3d::default(), camera.transform()));
}

/// Скорость вращения камеры, градусы в секунду.
const ROTATION_SPEED_DEG_PER_SEC: f32 = 90.0;

/// Скорость приближения/удаления камеры, условных единиц в секунду.
const ZOOM_SPEED_UNITS_PER_SEC: f32 = 25.0;

/// Управление камерой. pressed, а не just_pressed: камера движется всё время,
/// пока клавиша удерживается. Сдвиг = скорость × время кадра.
fn simulate_camera(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut camera: ResMut<CameraRig>,
) {
    let delta_time = time.delta().as_secs_f32();

    // Защита от нулевого или отрицательного времени кадра.
    if delta_time <= 0.0 {
        return;
    }

    // Поворот влево/вправо.
    if keyboard.pressed(KeyCode::ArrowLeft) {
        camera.rotate_left_right(ROTATION_SPEED_DEG_PER_SEC * delta_time);
    }
    if keyboard.pressed(KeyCode::ArrowRight) {
        camera.rotate_left_right(-ROTATION_SPEED_DEG_PER_SEC * delta_time);
    }

    // Поворот вверх/вниз.
    if keyboard.pressed(KeyCode::ArrowUp) {
        camera.rotate_up_down(ROTATION_SPEED_DEG_PER_SEC * delta_time);
    }
    if keyboard.pressed(KeyCode::ArrowDown) {
        camera.rotate_up_down(-ROTATION_SPEED_DEG_PER_SEC * delta_time);
    }

    // Приближение/удаление: цифровой блок и основной ряд клавиатуры.
    let zoom_in = keyboard.pressed(KeyCode::NumpadAdd) || keyboard.pressed(KeyCode::Equal);
    let zoom_out = keyboard.pressed(KeyCode::NumpadSubtract) || keyboard.pressed(KeyCode::Minus);

    if zoom_in {
        // Приближение уменьшает радиус.
        camera.zoom_in_out(-ZOOM_SPEED_UNITS_PER_SEC * delta_time);
    }
    if zoom_out {
        // Удаление увеличивает радиус.
        camera.zoom_in_out(ZOOM_SPEED_UNITS_PER_SEC * delta_time);
    }
}

fn apply_camera_transform(
    camera: Res<CameraRig>,
    mut query: Query<&mut Transform, With<Camera3d>>,
) {
    for mut transform in &mut query {
        *transform = camera.transform();
    }
}
