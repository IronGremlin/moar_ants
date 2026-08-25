pub mod scentmap;
pub mod spatial_helper;
mod spatial_tree;

pub use spatial_helper::DistanceAwareQuery;
pub use spatial_tree::SpatialTree;

pub use scentmap::ScentMapPlugin;

pub mod scent {
    pub use crate::nav::scentmap::{ScentMap, ScentSettings, ScentType, WeightType};
}
