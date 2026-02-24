use bevy::diagnostic::{FrameTimeDiagnosticsPlugin, LogDiagnosticsPlugin};
use bevy::prelude::*;
use bevy::ui::{Node, PositionType, Val};

const ARENA_W: f32 = 900.0;
const ARENA_H: f32 = 600.0;

const PADDLE_SIZE: Vec2 = Vec2::new(140.0, 22.0);
const PADDLE_SPEED: f32 = 700.0;

const BALL_RADIUS: f32 = 10.0;
const BALL_SPEED: f32 = 520.0;

const BRICK_SIZE: Vec2 = Vec2::new(80.0, 30.0);
const BRICK_GAP: f32 = 10.0;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Bevy Breakout (0.18)".into(),
                    resolution: (ARENA_W as u32, ARENA_H as u32).into(),
                    ..default()
                }),
                ..default()
            }),
            FrameTimeDiagnosticsPlugin::default(),
            LogDiagnosticsPlugin::default(),
        ))
        .insert_resource(ClearColor(Color::srgb(0.06, 0.06, 0.08)))
        .insert_resource(Score(0))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                paddle_input,
                ball_movement,
                ball_wall_collisions,
                ball_paddle_collision,
                ball_brick_collisions,
                update_ui,
                reset_if_fallen,
            ),
        )
        .run();
}

#[derive(Component)]
struct Paddle;

#[derive(Component)]
struct Ball;

#[derive(Component)]
struct Brick;

#[derive(Component)]
struct Velocity(Vec2);

#[derive(Component)]
struct Collider {
    half_extents: Vec2,
}

#[derive(Resource)]
struct Score(u32);

#[derive(Component)]
struct ScoreText;

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn(Camera2d);

    // Score UI (Bevy 0.18 style: Text + TextFont + Node)
    commands.spawn((
        Text::new("Score: 0"),
        TextFont {
            font: asset_server.load("fonts/FiraSans-Bold.ttf"),
            font_size: 28.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(14.0),
            top: Val::Px(10.0),
            ..default()
        },
        ScoreText,
    ));

    // Paddle: spawn Sprite + Transform (no SpriteBundle)
    commands.spawn((
        Sprite {
            color: Color::srgb(0.3, 0.8, 1.0),
            custom_size: Some(PADDLE_SIZE),
            ..default()
        },
        Transform::from_xyz(0.0, -ARENA_H * 0.35, 0.0),
        Paddle,
        Collider {
            half_extents: PADDLE_SIZE * 0.5,
        },
    ));

    // Ball
    commands.spawn((
        Sprite {
            color: Color::srgb(1.0, 0.9, 0.3),
            custom_size: Some(Vec2::splat(BALL_RADIUS * 2.0)),
            ..default()
        },
        Transform::from_xyz(0.0, -ARENA_H * 0.2, 0.0),
        Ball,
        Velocity(Vec2::new(0.4, 1.0).normalize() * BALL_SPEED),
        Collider {
            half_extents: Vec2::splat(BALL_RADIUS),
        },
    ));

    spawn_bricks(&mut commands);
}

fn spawn_bricks(commands: &mut Commands) {
    let rows = 6;
    let cols = 9;

    let total_w = cols as f32 * BRICK_SIZE.x + (cols as f32 - 1.0) * BRICK_GAP;
    let start_x = -total_w * 0.5 + BRICK_SIZE.x * 0.5;
    let start_y = BRICK_SIZE.y * 0.5;

    for r in 0..rows {
        for c in 0..cols {
            let x = start_x + c as f32 * (BRICK_SIZE.x + BRICK_GAP);
            let y = start_y + r as f32 * (BRICK_SIZE.y + BRICK_GAP);

            let tint = 0.25 + 0.10 * r as f32;

            commands.spawn((
                Sprite {
                    color: Color::srgb(1.0 - tint, 0.35 + tint, 0.55),
                    custom_size: Some(BRICK_SIZE),
                    ..default()
                },
                Transform::from_xyz(x, y, 0.0),
                Brick,
                Collider {
                    half_extents: BRICK_SIZE * 0.5,
                },
            ));
        }
    }
}

fn paddle_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut q: Query<&mut Transform, With<Paddle>>,
) {
    let Ok(mut t) = q.single_mut() else {
        return;
    };

    let mut dir = 0.0;
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        dir -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        dir += 1.0;
    }

    t.translation.x += dir * PADDLE_SPEED * time.delta_secs();

    let half_w = ARENA_W * 0.5;
    let pad_half = PADDLE_SIZE.x * 0.5;
    t.translation.x = t.translation.x.clamp(-half_w + pad_half, half_w - pad_half);
}

fn ball_movement(time: Res<Time>, mut q: Query<(&mut Transform, &Velocity), With<Ball>>) {
    let Ok((mut t, v)) = q.single_mut() else {
        return;
    };
    t.translation += (v.0 * time.delta_secs()).extend(0.0);
}

fn ball_wall_collisions(mut q: Query<(&mut Transform, &mut Velocity), With<Ball>>) {
    let Ok((mut t, mut v)) = q.single_mut() else {
        return;
    };

    let half_w = ARENA_W * 0.5;
    let half_h = ARENA_H * 0.5;

    if t.translation.x - BALL_RADIUS <= -half_w {
        t.translation.x = -half_w + BALL_RADIUS;
        v.0.x = v.0.x.abs();
    }
    if t.translation.x + BALL_RADIUS >= half_w {
        t.translation.x = half_w - BALL_RADIUS;
        v.0.x = -v.0.x.abs();
    }

    if t.translation.y + BALL_RADIUS >= half_h {
        t.translation.y = half_h - BALL_RADIUS;
        v.0.y = -v.0.y.abs();
    }
}

fn ball_paddle_collision(
    mut ball_q: Query<(&Transform, &mut Velocity, &Collider), With<Ball>>,
    paddle_q: Query<(&Transform, &Collider), With<Paddle>>,
) {
    let Ok((ball_t, mut ball_v, ball_c)) = ball_q.single_mut() else {
        return;
    };
    let Ok((pad_t, pad_c)) = paddle_q.single() else {
        return;
    };

    if aabb_intersects(
        ball_t.translation.truncate(),
        ball_c.half_extents,
        pad_t.translation.truncate(),
        pad_c.half_extents,
    ) {
        if ball_v.0.y < 0.0 {
            let hit_x =
                (ball_t.translation.x - pad_t.translation.x) / pad_c.half_extents.x.max(1.0);
            let new_dir = Vec2::new(hit_x * 0.9, 1.0).normalize();
            ball_v.0 = new_dir * BALL_SPEED;
        }
    }
}

fn ball_brick_collisions(
    mut commands: Commands,
    mut score: ResMut<Score>,
    mut ball_q: Query<(&Transform, &mut Velocity, &Collider), With<Ball>>,
    brick_q: Query<(Entity, &Transform, &Collider), With<Brick>>,
) {
    let Ok((ball_t, mut ball_v, ball_c)) = ball_q.single_mut() else {
        return;
    };
    let ball_pos = ball_t.translation.truncate();

    for (e, bt, bc) in &brick_q {
        let brick_pos = bt.translation.truncate();
        if aabb_intersects(ball_pos, ball_c.half_extents, brick_pos, bc.half_extents) {
            let delta = ball_pos - brick_pos;
            let px = (ball_c.half_extents.x + bc.half_extents.x) - delta.x.abs();
            let py = (ball_c.half_extents.y + bc.half_extents.y) - delta.y.abs();

            if px < py {
                ball_v.0.x *= -1.0;
            } else {
                ball_v.0.y *= -1.0;
            }

            commands.entity(e).despawn();
            score.0 += 10;
            break;
        }
    }
}

fn reset_if_fallen(
    mut commands: Commands,
    mut score: ResMut<Score>,
    mut ball_q: Query<(&mut Transform, &mut Velocity), With<Ball>>,
    bricks_q: Query<Entity, With<Brick>>,
) {
    let Ok((mut t, mut v)) = ball_q.single_mut() else {
        return;
    };

    let bottom = -ARENA_H * 0.5;
    if t.translation.y < bottom - 60.0 {
        t.translation = Vec3::new(0.0, -ARENA_H * 0.2, 0.0);
        v.0 = Vec2::new(0.4, 1.0).normalize() * BALL_SPEED;

        score.0 = 0;

        for e in &bricks_q {
            commands.entity(e).despawn();
        }
        spawn_bricks(&mut commands);
    }
}

fn update_ui(score: Res<Score>, mut q: Query<&mut Text, With<ScoreText>>) {
    if !score.is_changed() {
        return;
    }
    let Ok(mut text) = q.single_mut() else {
        return;
    };
    // In 0.18, Text is a component; simplest is replace the whole value:
    *text = Text::new(format!("Score: {}", score.0));
}

fn aabb_intersects(a_pos: Vec2, a_half: Vec2, b_pos: Vec2, b_half: Vec2) -> bool {
    let dx = (a_pos.x - b_pos.x).abs();
    let dy = (a_pos.y - b_pos.y).abs();
    dx <= (a_half.x + b_half.x) && dy <= (a_half.y + b_half.y)
}
