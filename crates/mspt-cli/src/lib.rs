#![forbid(unsafe_code)]

pub use mspt_accel as compute;
pub use mspt_config as config;
pub use mspt_core::error;
pub use mspt_core::types;
pub use mspt_core::version;
pub use mspt_io as io;
pub use mspt_meshgen as meshgen;
pub use mspt_pipeline as pipeline;
pub use mspt_transfer as transfer;

#[cfg(feature = "gpu")]
pub use mspt_accel::gpu;

pub mod geometry {
    pub use mspt_geom::{
        approximate_s2, bbox, bbox_distance, bbox_overlaps, box_mesh, build_render_camera,
        build_scene, calculate_s2, calculate_s2_seeded, check_boundary_constraints_mode,
        clip_mesh_by_bbox, closest, collision, cut_face_names, forging, generate_periodic_ghosts,
        icosphere_mesh, l2_norm, local_cisamr, merge_meshes, mesh_bbox, mesh_centroid,
        mesh_closedness, mesh_closer_than_prepared, mesh_collision_exact,
        mesh_collision_exact_prepared, mesh_distance_exact, mesh_distance_exact_prepared,
        mesh_is_closed, mesh_metrics, mesh_ops, mesh_query, mesh_signed_volume,
        mesh_solids_nested_prepared, mesh_surface_area, mesh_surfaces_intersect_prepared,
        mesh_volume, mesh_volume_centroid, mesh_volume_in_bbox_exact, metrics,
        move_mesh_to_target_center, named_view, orient_components_to_positive_volume,
        parse_render_projection, parse_render_vec3, particle_volume_in_bbox, point_inside_mesh,
        quaternion, render, render_mesh_cpu, render_scene, render_scene_cpu,
        rotate_mesh_around_center, sample_uniform_quaternion, scale_mesh,
        scale_mesh_to_equivalent_diameter, scene_render, shell_offsets_for_distance,
        shell_signed_volumes, simulate_forging_ffd, simulate_forging_ffd_with_tracking, spatial,
        split_mesh_into_granules, tet_local, tet_repair, tet_smooth, to_parry_trimesh,
        transform_shell, translate_mesh, trimesh_contains_point, vec_norm, void_index, volume,
        volume_fraction_in_bbox, volume_fraction_of_meshes_in_bbox, wrap_mesh_centroid_to_box,
        ColorMode, MeshMetrics, MeshQueryScratch, PreparedMeshQuery, RenderCamera,
        RenderCameraSpec, RenderProjection, RenderScene, RenderSettings, SceneFilter, SceneMarker,
        SceneRenderSettings, SceneSegment, SceneSpec, SceneTri, SetKind, UnitQuat, VoidIndex,
        VoidVolumeMethod, DOMAIN_FACE_NAMES,
    };

    #[cfg(feature = "gpu")]
    pub use mspt_accel::s2_bridge::{calculate_s2_gpu_exact, calculate_s2_with_gpu};

    pub mod s2 {
        pub use mspt_geom::s2::*;

        #[cfg(feature = "gpu")]
        pub use mspt_accel::s2_bridge::{
            calculate_s2_gpu_exact, calculate_s2_with_gpu, try_calculate_s2_gpu_exact,
        };
    }
}

pub use mspt_core::error::{Result, RustMsptError};
