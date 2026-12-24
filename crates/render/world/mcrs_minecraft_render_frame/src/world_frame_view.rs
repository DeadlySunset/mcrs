use bevy::prelude::*;
use bevy::render::camera::ExtractedCamera;
use bevy::render::view::ExtractedView;

use mcrs_minecraft_render_format::FrameView;

use crate::camera_origin::{CameraOrigin, WorldScale};

#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct WorldFrameView(pub FrameView);

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorldFrameViewSystems;

pub(crate) fn write_frame_view(
    mut commands: Commands,
    origin: Option<Res<CameraOrigin>>,
    scale: Option<Res<WorldScale>>,
    frame_view: Option<ResMut<WorldFrameView>>,
    views: Populated<(&ExtractedView, &ExtractedCamera), With<Camera3d>>,
) {
    let (Some(origin), Some((view, _))) = (origin, views.iter().next()) else {
        return;
    };
    let next = WorldFrameView(FrameView::new(
        view.clip_from_view,
        Mat4::from_scale_rotation_translation(
            Vec3::splat(scale.map_or(1.0, |s| s.blocks_per_unit)),
            view.world_from_view.rotation(),
            origin.offset,
        )
        .inverse(),
        origin.section,
        origin.offset,
        view.viewport.zw().as_vec2(),
    ));
    match frame_view {
        Some(mut frame_view) => {
            frame_view.set_if_neq(next);
        }
        None => commands.insert_resource(next),
    }
}
