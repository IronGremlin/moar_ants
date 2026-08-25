use std::{marker::PhantomData, time::Duration};

use bevy::{prelude::*, time::common_conditions::on_timer};
use kd_tree::*;

use crate::{AntSpatialMarker, SpatialMarker};

pub struct SpatialTree;
impl Plugin for SpatialTree {
    fn build(&self, app: &mut App) {
        app.init_resource::<KdTreeRes<SpatialMarker>>();
        app.init_resource::<KdTreeRes<AntSpatialMarker>>();
        app.add_systems(
            PreUpdate,
            (
                marker_update::<SpatialMarker>.run_if(on_timer(Duration::from_millis(500))),
                marker_update::<AntSpatialMarker>.run_if(on_timer(Duration::from_millis(50))),
            ),
        );
    }
}
type EntityLoc = (Entity, [f32; 2]);

#[derive(Resource)]
pub struct KdTreeRes<T>
where
    T: Component,
{
    pub tree: KdTree2<EntityLoc>,
    mark: PhantomData<T>,
}
impl<T: Component> Default for KdTreeRes<T> {
    fn default() -> Self {
        Self {
            // Dunno why man.
            tree: KdTree2::build_by_key(vec![], |x, k| ordered_float::OrderedFloat(x.1[k])),
            mark: Default::default(),
        }
    }
}
impl<T: Component> KdTreeRes<T> {
    fn from_points(points: Vec<EntityLoc>) -> KdTreeRes<T> {
        KdTreeRes {
            // TODO - investigate possible parallelization wins in kd_tree 6+
            tree: KdTree2::build_by_key(points, |x, k| ordered_float::OrderedFloat(x.1[k])),
            mark: PhantomData,
        }
    }
}

fn marker_update<Marker: Component>(
    transforms: Query<(Entity, &Transform), With<Marker>>,
    mut res: ResMut<KdTreeRes<Marker>>,
) {
    let points = transforms
        .iter()
        .map(|(e, t)| (e, [t.translation.x, t.translation.y]))
        .collect::<Vec<EntityLoc>>();
    *res = KdTreeRes::from_points(points);
}
