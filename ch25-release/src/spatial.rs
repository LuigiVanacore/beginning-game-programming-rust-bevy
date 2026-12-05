//! A spatial hash: points sorted into square buckets, to find the points
//! near a position without looking at all of them.
//!
//! Separation and target search used to compare every unit with every other
//! one: `n * n` checks, a million with a thousand units. With the hash, each
//! unit only looks at the few buckets around it.
//!
//! The hash is rebuilt from scratch every time it is needed. Updating it as
//! units move would be faster still, but rebuilding is simple and cheap: one
//! pass over the units.

use std::collections::HashMap;

use bevy::math::{IVec2, Vec2};

/// Points sorted into square buckets, to find the points near a position.
pub struct SpatialHash {
    bucket_size: f32,
    /// The indices of the points in each bucket.
    buckets: HashMap<IVec2, Vec<usize>>,
}

impl SpatialHash {
    /// Sorts `points` into buckets of `bucket_size` world units. Queries
    /// return indices into `points`.
    pub fn new(
        bucket_size: f32,
        points: impl IntoIterator<Item = Vec2>,
    ) -> SpatialHash {
        let mut buckets: HashMap<IVec2, Vec<usize>> = HashMap::new();
        for (index, point) in points.into_iter().enumerate() {
            let bucket = (point / bucket_size).floor().as_ivec2();
            buckets.entry(bucket).or_default().push(index);
        }
        SpatialHash {
            bucket_size,
            buckets,
        }
    }

    /// The points in the buckets that touch the square around `center`.
    /// Some may be farther than `radius`: callers check the real distance.
    pub fn near(
        &self,
        center: Vec2,
        radius: f32,
    ) -> impl Iterator<Item = usize> + '_ {
        let min = ((center - radius) / self.bucket_size).floor().as_ivec2();
        let max = ((center + radius) / self.bucket_size).floor().as_ivec2();
        (min.y..=max.y)
            .flat_map(move |y| (min.x..=max.x).map(move |x| IVec2::new(x, y)))
            .filter_map(|bucket| self.buckets.get(&bucket))
            .flatten()
            .copied()
    }
}
