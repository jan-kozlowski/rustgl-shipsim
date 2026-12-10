use crate::{
    app::Tick,
    asset_store::AssetStore,
    material::Material,
    math::{M4, Transform, V3},
    model::Model,
    physics_body::{GRAVITY, PhysicsBody, WATER_DENSITY},
    renderer::{Render, RenderRequest, Renderer},
    water::{buoyancy_force, wave_offset},
};
use std::{f32, rc::Rc};

pub struct Ship {
    mesh: Rc<Model>,
    material: Rc<Material>,
    buoyancy_force_points: Vec<V3>,
    force_point_radius: f32,
    pub physics_body: PhysicsBody,
}

impl Ship {
    pub fn large(transform: Transform, asset_store: &AssetStore) -> Self {
        let buoyancy_force_points = vec![
            V3::new(2.15473, 0., 1.13055),
            V3::new(2.15473, 0., -1.13055),
            V3::new(-3.49735, 0., 0.230779),
            V3::new(-3.49735, 0., -0.230779),
            V3::new(-0.245519, 0., 1.13055),
            V3::new(0.245519, 0., -1.13055),
            // extra
            V3::new(-5.62309, 1.67688, 0.245493),
            V3::new(-5.62309, 1.67688, -0.245493),
            V3::new(2.9918, 1.64146, 1.87762),
            V3::new(2.9918, 1.64146, -1.87762),
            V3::new(5.59163, 2.02363, 0.961698),
            V3::new(5.59163, 2.02363, -0.961698),
        ];
        let dimensions = V3::new(11.8, 3.5, 3.);

        let physics_body =
            PhysicsBody::new(transform, V3::default(), V3::default(), dimensions, 2500.);
        let (mesh, material) = asset_store.load(crate::asset_store::AssetType::LargeShip);

        Self {
            mesh,
            material,
            buoyancy_force_points,
            force_point_radius: 0.5,
            physics_body,
        }
    }

    pub fn small(transform: Transform, asset_store: &AssetStore) -> Self {
        let buoyancy_force_points = vec![
            V3::new(1.08856, 0.03421, 0.270441),
            V3::new(1.08856, 0.03421, -0.270441),
            V3::new(0.175855, 0.172361, 0.690614),
            V3::new(0.175855, 0.172361, -0.690614),
            V3::new(-1.70572, 0.172361, 0.144969),
            V3::new(-1.70572, 0.172361, -0.144969),
        ];
        let dimensions = V3::new(4.4, 1.14, 2.);
        let physics_body =
            PhysicsBody::new(transform, V3::default(), V3::default(), dimensions, 300.);
        let (mesh, material) = asset_store.load(crate::asset_store::AssetType::SmallShip);

        Self {
            mesh,
            material,
            buoyancy_force_points,
            force_point_radius: 0.35,
            physics_body,
        }
    }
}

impl Render for Ship {
    fn render(&self, renderer: &mut Renderer, uptime_seconds: f32) {
        let model = M4::model(&self.physics_body.transform);

        for position in &self.buoyancy_force_points {
            let world_position = position.local_to_world(&model);
            let offset = wave_offset(&world_position.xz(), uptime_seconds);
            let color = if world_position.y <= offset.y {
                V3::new(0., 1., 0.)
            } else {
                V3::new(1., 0., 0.)
            };
            renderer.draw_debug_sphere(world_position, color);
        }

        renderer.draw(RenderRequest {
            vao: self.mesh.vao,
            index_count: self.mesh.index_count,
            model,
            material: self.material.clone(),
        });
    }
}

impl Tick for Ship {
    fn update(&mut self, delta_time_seconds: f32, uptime_seconds: f32) {
        const DAMPING_RATIO: f32 = 0.4;
        let points = self.buoyancy_force_points.len() as f32;
        let stiffness = WATER_DENSITY * GRAVITY;
        let damping = 2. * DAMPING_RATIO * (stiffness * self.physics_body.mass / points).sqrt();

        let model = &M4::model(&self.physics_body.transform);
        for point in &self.buoyancy_force_points {
            let world_position = point.local_to_world(model);
            let buoyancy = buoyancy_force(&world_position, uptime_seconds, self.force_point_radius);
            if buoyancy.y <= 0. {
                continue;
            }
            let drag = -damping * self.physics_body.point_velocity(&world_position).y;
            let force = buoyancy + V3::new(0., drag, 0.);
            self.physics_body.add_force_at_point(&world_position, force);
        }
        self.physics_body
            .solve_physics(delta_time_seconds.min(1. / 30.));
    }
}
