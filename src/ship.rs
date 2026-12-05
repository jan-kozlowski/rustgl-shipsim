use crate::{
    app::Tick,
    asset_store::AssetStore,
    material::Material,
    math::{M4, Transform, V3},
    model::Model,
    physics_body::PhysicsBody,
    renderer::{Render, RenderRequest, Renderer},
    water::buoyancy_force,
};
use std::{f32, rc::Rc};

pub struct Ship {
    mesh: Rc<Model>,
    material: Rc<Material>,
    buoyancy_force_points: Vec<V3>,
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
            PhysicsBody::new(transform, V3::default(), V3::default(), dimensions, 5000.);
        let (mesh, material) = asset_store.load(crate::asset_store::AssetType::LargeShip);

        Self {
            mesh,
            material,
            buoyancy_force_points,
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
            PhysicsBody::new(transform, V3::default(), V3::default(), dimensions, 1000.);
        let (mesh, material) = asset_store.load(crate::asset_store::AssetType::SmallShip);

        Self {
            mesh,
            material,
            buoyancy_force_points,
            physics_body,
        }
    }
}

impl Render for Ship {
    fn render(&self, renderer: &mut Renderer) {
        let model = M4::model(&self.physics_body.transform);

        for position in &self.buoyancy_force_points {
            let world_position = position.local_to_world(&model);
            renderer.draw_debug_sphere(world_position);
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
        let model = &M4::model(&self.physics_body.transform);
        for point in &self.buoyancy_force_points {
            let world_position = point.local_to_world(model);
            let force = buoyancy_force(&world_position, uptime_seconds);
            self.physics_body.add_force_at_point(&world_position, force);
        }
        self.physics_body.solve_physics(delta_time_seconds);
    }
}
