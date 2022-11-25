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
use benimator::FrameRate;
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

#[derive(Component)]
struct Player;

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
        .add_system_set(
            SystemSet::on_enter(MyStates::Next)
            .with_system(setup)
        )
        .add_system_set(
            SystemSet::on_update(MyStates::Next)
            .with_system(animate_pack)
            .with_system(animations_preview)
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
      .with_pixels_per_tile([4,4])
      .with_world_space(WorldSpace::Pixels);
    commands.spawn(camera_bundle);

    let animation_pack = AnimationPack::from_folder("player", server);

    commands.spawn(
        SpriteSheetBundle {
            transform: Transform {
                //scale: Vec3::splat(10.0),
                ..Default::default()
            },
            sprite: TextureAtlasSprite::new(0),
            texture_atlas: assets.male_adventurer.clone(),
            ..default()
        }
    )
        .insert(Action{ animation: animation_pack.idle.clone() })
        .insert(animation_pack)
        .insert(Player)
        .insert(AnimationState::default());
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

fn animations_preview(
    mut actions: Query<(&mut Action, &AnimationPack), With<Player>>,
    keys: Res<Input<KeyCode>>,
) {
    for (mut action, pack) in actions.iter_mut() {
        if keys.just_pressed(KeyCode::R) {
            action.animation = pack.run.clone();
        }
        if keys.just_pressed(KeyCode::I) {
            action.animation = pack.idle.clone();
        }
        if keys.just_pressed(KeyCode::A) {
            action.animation = pack.attack1.clone();
        }
        if keys.just_pressed(KeyCode::Z) {
            action.animation = pack.attack2.clone();
        }
        if keys.just_pressed(KeyCode::D) {
            action.animation = pack.damage.clone();
        }
        if keys.just_pressed(KeyCode::X) {
            action.animation = pack.death.clone();
        }
        if keys.just_pressed(KeyCode::F) {
            action.animation = pack.fall.clone();
        }
        if keys.just_pressed(KeyCode::Space) {
            action.animation = pack.jump.clone();
        }
    }
}

