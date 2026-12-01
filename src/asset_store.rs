use crate::{material::Material, model::Model, shader::ShaderProgram, texture::Texture};
use std::{ffi::CString, rc::Rc};

pub enum AssetType {
    SmallShip,
    LargeShip,
    Water,
    DebugSphere,
}

struct Asset {
    mesh: Rc<Model>,
    material: Rc<Material>,
}

pub struct AssetStore {
    large_ship: Asset,
    small_ship: Asset,
    water: Asset,
    debug_sphere: Asset,
}

impl AssetStore {
    pub fn new() -> anyhow::Result<Self> {
        let mesh = Rc::new(Model::from_path("./assets/large_ship.fbx")?);
        let vertex_source = CString::new(include_str!("shaders/ship.vert.glsl"))?;
        let fragment_source = CString::new(include_str!("shaders/ship.frag.glsl"))?;
        let shader = Rc::new(ShaderProgram::new(
            vertex_source.as_c_str(),
            fragment_source.as_c_str(),
        )?);
        let texture = Rc::new(Texture::new("./assets/color_atlas.png")?);
        let material = Rc::new(Material::new(Rc::clone(&shader), Some(texture)));
        let large_ship = Asset {
            mesh,
            material: Rc::clone(&material),
        };

        let mesh = Rc::new(Model::from_path("./assets/small_ship.fbx")?);
        let small_ship = Asset { mesh, material };

        let mesh = Rc::new(Model::from_path("./assets/plane.fbx")?);
        let vertex_source = CString::new(include_str!("shaders/water.vert.glsl"))?;
        let fragment_source = CString::new(include_str!("shaders/water.frag.glsl"))?;
        let shader = Rc::new(ShaderProgram::new(
            vertex_source.as_c_str(),
            fragment_source.as_c_str(),
        )?);
        let material = Rc::new(Material::new(shader, None));
        let water = Asset { mesh, material };

        let mesh = Rc::new(Model::from_path("./assets/debug_sphere.fbx")?);
        let vertex_source = CString::new(include_str!("shaders/debug.vert.glsl"))?;
        let fragment_source = CString::new(include_str!("shaders/debug.frag.glsl"))?;
        let shader = Rc::new(ShaderProgram::new(
            vertex_source.as_c_str(),
            fragment_source.as_c_str(),
        )?);
        let material = Rc::new(Material::new(shader, None));
        let debug_sphere = Asset { mesh, material };

        Ok(Self {
            large_ship,
            small_ship,
            water,
            debug_sphere,
        })
    }

    pub fn load(&self, asset_type: AssetType) -> (Rc<Model>, Rc<Material>) {
        let asset = match asset_type {
            AssetType::SmallShip => &self.small_ship,
            AssetType::LargeShip => &self.large_ship,
            AssetType::Water => &self.water,
            AssetType::DebugSphere => &self.debug_sphere,
        };
        (Rc::clone(&asset.mesh), Rc::clone(&asset.material))
    }
}
