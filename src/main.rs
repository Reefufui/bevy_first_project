use bevy::{
    prelude::*,
    reflect::TypeUuid,
    asset::{AssetLoader, BoxedFuture, Error, LoadContext, LoadedAsset},
};
use bevy_asset_loader::{
    prelude::*,
    standard_dynamic_asset::StandardDynamicAssetCollection,
};
use bevy_tiled_camera::*;
use seldom_state::prelude::*;
use bevy_rapier2d::prelude::*;
use serde::{Serialize, Deserialize};

#[derive(TypeUuid, Deref, Serialize, Deserialize)]
#[uuid = "ae6a74db-f6fa-43c4-ac16-01d13b50e4c6"]
struct Animation(benimator::Animation);

#[derive(Default, Component, Deref, DerefMut)]
struct AnimationState(benimator::State);

#[derive(Clone, Eq, PartialEq, Debug, Hash)]
enum MyStates {
    AssetLoading,
    Next,
}

#[derive(Component, Default)]
struct Player {
    delta_movement: Vec2,
    y_velocity: f32,
}

#[derive(AssetCollection, Resource)]
struct ImageAssets {
    #[asset(key = "image.player")]
    male_adventurer: Handle<TextureAtlas>,
}

#[derive(Default)]
struct AnimationLoader;

impl AssetLoader for AnimationLoader {
    fn load<'a>(
        &'a self,
        bytes: &'a [u8],
        load_context: &'a mut LoadContext,
    ) -> BoxedFuture<'a, anyhow::Result<(), Error>> {
        Box::pin(async move {
            let animation: Animation = Animation(serde_yaml::from_slice(bytes)?);
            load_context.set_default_asset(LoadedAsset::new(animation));
            Ok(())
        })
    }

    fn extensions(&self) -> &[&str] {
        &["animation.yml"]
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins
            .set(ImagePlugin::default_nearest())
        )
        .add_asset::<Animation>()
        .init_asset_loader::<AnimationLoader>()
        .add_loading_state(
            LoadingState::new(MyStates::AssetLoading)
                .continue_to_state(MyStates::Next)
                .with_dynamic_collections::<StandardDynamicAssetCollection>(vec![
                    "player.assets",
                ])
                .with_collection::<ImageAssets>()
        )
        .add_state(MyStates::AssetLoading)
        .add_system_set(
            SystemSet::on_enter(MyStates::AssetLoading)
        )
        .add_plugin(TiledCameraPlugin)
        .add_plugin(RapierPhysicsPlugin::<NoUserData>::default())
        .add_plugin(StateMachinePlugin)
        .add_plugin(TriggerPlugin::<RunningTrigger>::default())
        .add_plugin(RapierDebugRenderPlugin::default())
        .add_startup_system(setup_physics)
        .add_system_set(
            SystemSet::on_enter(MyStates::Next)
            .with_system(setup)
        )
        .add_system_set(
            SystemSet::on_update(MyStates::Next)
            .with_system(animate_pack)
            .with_system(idle)
            .with_system(player_movement)
            .with_system(falling)
            .with_system(
                player_controller
                .after(falling)
                .after(player_movement)
            )
            .with_system(
                falling_detection
                .after(player_controller)
            )
        )
        .run();
}

#[derive(Component)]
struct AnimationPack {
    attack1: Handle<Animation>,
    attack2: Handle<Animation>,
    damage:  Handle<Animation>,
    death:   Handle<Animation>,
    fall:    Handle<Animation>,
    idle:    Handle<Animation>,
    jump:    Handle<Animation>,
    run:     Handle<Animation>,
}

impl AnimationPack {
    fn from_folder(
        folder: &str,
        server: Res<AssetServer>,
    ) -> Self {
        Self {
            attack1: server.load(format!("animations/{folder}/attack1.animation.yml")),
            attack2: server.load(format!("animations/{folder}/attack2.animation.yml")),
            damage:  server.load(format!("animations/{folder}/damage.animation.yml")),
            death:   server.load(format!("animations/{folder}/death.animation.yml")),
            fall:    server.load(format!("animations/{folder}/fall.animation.yml")),
            idle:    server.load(format!("animations/{folder}/idle.animation.yml")),
            jump:    server.load(format!("animations/{folder}/jump.animation.yml")),
            run:     server.load(format!("animations/{folder}/run.animation.yml")),
        }
    }
}

#[derive(Component)]
struct Action {
    animation: Handle<Animation>,
}

fn setup(
    mut commands: Commands,
    server: Res<AssetServer>,
    assets: Res<ImageAssets>,
) {
    let camera_bundle = TiledCameraBundle::new()
      .with_pixels_per_tile([8,8])
      .with_world_space(WorldSpace::Pixels);
    commands.spawn(camera_bundle);

    let animation_pack = AnimationPack::from_folder("player", server);

    let player = commands.spawn(
        SpriteSheetBundle {
            sprite: TextureAtlasSprite::new(0),
            texture_atlas: assets.male_adventurer.clone(),
            ..default()
        }
    )
        .insert(
            StateMachine::new(Idle)
            .trans::<Idle>(
                RunningTrigger,
                Running,
            )
            .trans::<Running>(
                NotTrigger(RunningTrigger),
                Idle,
            ),
        )
        .insert(Action{ animation: animation_pack.idle.clone() })
        .insert(animation_pack)
        .insert(Player::default())
        .insert(AnimationState::default())
        .insert(RigidBody::KinematicPositionBased)
        .insert(KinematicCharacterController::default())
        .insert(Collider::cuboid(12.0, 22.0))
        .insert(LockedAxes::ROTATION_LOCKED);


}

fn setup_physics(
    mut commands: Commands
) {
    commands
        .spawn(
            Collider::cuboid(500.0, 10.0),
        )
        .insert(
            TransformBundle::from(Transform::from_xyz(0.0, -100.0, 0.0))
        );
}

fn animate_pack(
    time: Res<Time>,
    animations: Res<Assets<Animation>>,
    mut query: Query<
    (
        &mut AnimationState,
        &mut TextureAtlasSprite,
        &Action,
    )
    >,
) {
    for (mut player, mut texture, action) in query.iter_mut() {
        let animation = match animations.get(&action.animation) {
            Some(animation) => animation,
            None => continue,
        };
        player.update(animation, time.delta());
        texture.index = player.frame_index();
    }
}

fn idle(
    mut actions: Query<
    (
        &mut Action,
        &mut AnimationState,
        &AnimationPack
    ),
    With<Player>
    >,
) {
    for (mut action, mut state, pack) in actions.iter_mut() {
        if state.is_ended() {
            state.reset();
            action.animation = pack.idle.clone();
        }
    }
}

#[derive(Component, Default)]
#[component(storage = "SparseSet")]
struct NotGrounded;

#[derive(Clone, Component, Reflect)]
#[component(storage = "SparseSet")]
struct Idle;

#[derive(Clone, Component, Reflect)]
#[component(storage = "SparseSet")]
struct Running;

#[derive(Clone, Copy, FromReflect, Reflect)]
struct RunningTrigger;

impl Trigger for RunningTrigger {
    type Param<'w, 's> = (Query<'w, 's, &'static Player>, Res<'w, Time>);

    fn trigger(&self, player_id: Entity, (players, _): &Self::Param<'_, '_>) -> bool {
        if let Ok(player) = players.get(player_id) {
            player.delta_movement.x != 0.0
        } else {
            false
        }
    }
}

fn falling_detection(
    mut query: Query<
    (
        Entity,
        &KinematicCharacterControllerOutput,
    ),
    Without<NotGrounded>
    >,
    mut commands: Commands,
) {
    for (e, output) in query.iter_mut() {
        if !output.grounded {
            info!("TAKE OFF!");
            commands.entity(e)
                .insert(NotGrounded::default());
        }
    }
}

fn falling(
    mut query: Query<
    (
        Entity,
        &mut Player,
        &mut Action, &AnimationPack,
        &KinematicCharacterControllerOutput,
    ),
    With<NotGrounded>,
    >,
    time: Res<Time>,
    mut commands: Commands,
) {
    const G : f32 = 9.811 * 180.0;
    for (e, mut player, mut action, pack, output) in query.iter_mut() {
        let dt = time.delta_seconds();
        let vi = player.y_velocity;
        info!("player Y velocity: {}", player.y_velocity);
        player.delta_movement += Vec2::new(0.0, vi * dt) - Vec2::new(0.0, - G * dt * dt) / 2.0;
        action.animation = if vi > 0.0 { pack.jump.clone() } else { pack.fall.clone() };
        player.y_velocity -= G * dt;

        if output.grounded && player.y_velocity <= 0.0 {
            info!("LANDED!");
            action.animation = pack.idle.clone();
            player.y_velocity = 0.0;
            commands.entity(e)
                .remove::<NotGrounded>();
        }
    }
}

fn player_movement(
    mut controllers: Query<
    (
        Entity,
        &mut Player,
        &mut TextureAtlasSprite,
        &mut Action,
        &AnimationPack,
    ),
    >,
    in_air: Query<(), With<NotGrounded>>,
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<Input<KeyCode>>,
) {
    const RUNNING_SPEED : f32 = 400.0;
    for (e, mut player, mut sprite, mut action, pack) in controllers.iter_mut() {
        if keys.pressed(KeyCode::D) {
            sprite.flip_x = false;
            player.delta_movement += Vec2::new(RUNNING_SPEED * time.delta_seconds(), 0.0);
            action.animation = pack.run.clone();
        }
        if keys.pressed(KeyCode::A) {
            sprite.flip_x = true;
            player.delta_movement -= Vec2::new(RUNNING_SPEED * time.delta_seconds(), 0.0);
            action.animation = pack.run.clone();
        }
        if keys.just_pressed(KeyCode::Space) && !in_air.contains(e) {
            player.y_velocity = 300.0;
            commands.entity(e)
                .insert(NotGrounded::default());
        }
        if keys.just_released(KeyCode::D) {
            action.animation = pack.idle.clone();
        }
        if keys.just_released(KeyCode::A) {
            action.animation = pack.idle.clone();
        }
    }
}

fn player_controller(
    mut controllers: Query<
    (
        &mut Player,
        &mut KinematicCharacterController,
    ),
    >,
) {
    for (mut player, mut controller) in controllers.iter_mut() {
        controller.translation = Some(player.delta_movement);
        player.delta_movement = Vec2::ZERO;
    }
}

