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
            // `Animation` implements `serde::Deserialize`,
            // so you may use any serde-compatible deserialization library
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
        .add_plugin(TiledCameraPlugin)
        .add_system_set(
            SystemSet::on_enter(MyStates::Next)
            .with_system(setup)
        )
        .add_system_set(
            SystemSet::on_update(MyStates::Next)
            .with_system(animate)
            .with_system(player_movement)
        )
        .run();
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    assets: Res<ImageAssets>,
) {
    let camera_bundle = TiledCameraBundle::new()
      .with_pixels_per_tile([4,4])
      .with_world_space(WorldSpace::Pixels);
    commands.spawn(camera_bundle);

    let animation_handle: Handle<Animation> = asset_server.load("run.animation.yml");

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
        .insert(animation_handle)
        .insert(Player)
        .insert(AnimationState::default());
}

fn animate(
    time: Res<Time>,
    animations: Res<Assets<Animation>>,
    mut query: Query<
    (
        &mut AnimationState,
        &mut TextureAtlasSprite,
        &Handle<Animation>,
    )
    >,
) {
    for (mut player, mut texture, handle) in query.iter_mut() {
        let animation = match animations.get(handle) {
            Some(animation) => animation,
            None => continue,
        };
        player.update(animation, time.delta());
        texture.index = player.frame_index();
    }
}

fn player_movement(
    mut transforms: Query<&mut Transform, With<Player>>,
    keys: Res<Input<KeyCode>>,
) {
    for mut transform in transforms.iter_mut() {
        if keys.just_pressed(KeyCode::N) {
            info!("next animation");
        }
        if keys.just_pressed(KeyCode::P) {
            info!("prev animation");
        }
    }
}

