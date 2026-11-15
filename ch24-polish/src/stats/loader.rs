//! Loading `game.stats.ron` through a custom asset loader.

use bevy::asset::{AssetLoader, LoadContext, io::Reader};
use bevy::prelude::*;

use super::Stats;

const STATS_PATH: &str = "data/game.stats.ron";

#[derive(Resource)]
pub(super) struct StatsHandle(Handle<Stats>);

pub(super) fn start_loading_stats(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    commands.insert_resource(StatsHandle(asset_server.load(STATS_PATH)));
}

/// Waits for the file, then makes its content a resource.
pub(super) fn insert_stats(
    mut commands: Commands,
    handle: Res<StatsHandle>,
    assets: Res<Assets<Stats>>,
) {
    if let Some(stats) = assets.get(&handle.0) {
        commands.insert_resource(stats.clone());
    }
}

#[derive(Default, TypePath)]
pub(super) struct StatsLoader;

impl AssetLoader for StatsLoader {
    type Asset = Stats;
    type Settings = ();
    type Error = StatsLoadError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Stats, StatsLoadError> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        let text =
            String::from_utf8(bytes).map_err(|_| StatsLoadError::NotUtf8)?;
        Ok(Stats::parse(&text)?)
    }

    fn extensions(&self) -> &[&str] {
        // A double extension, so this loader doesn't claim every RON file.
        &["stats.ron"]
    }
}

#[derive(Debug)]
pub(super) enum StatsLoadError {
    Io(std::io::Error),
    NotUtf8,
    Invalid(ron::error::SpannedError),
}

impl std::fmt::Display for StatsLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StatsLoadError::Io(error) => {
                write!(f, "cannot read the stats file: {error}")
            }
            StatsLoadError::NotUtf8 => {
                write!(f, "the stats file is not valid UTF-8 text")
            }
            StatsLoadError::Invalid(error) => {
                write!(f, "invalid stats: {error}")
            }
        }
    }
}

impl std::error::Error for StatsLoadError {}

impl From<std::io::Error> for StatsLoadError {
    fn from(error: std::io::Error) -> Self {
        StatsLoadError::Io(error)
    }
}

impl From<ron::error::SpannedError> for StatsLoadError {
    fn from(error: ron::error::SpannedError) -> Self {
        StatsLoadError::Invalid(error)
    }
}
