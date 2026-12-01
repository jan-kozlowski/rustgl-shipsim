use crate::{material::Material, model::Model, shader::ShaderProgram, texture::Texture};
use std::{ffi::CString, rc::Rc};

pub struct Asset {
    pub mesh: Rc<Model>,
    pub material: Rc<Material>,
}

pub struct AssetStore {
    pub ship: Asset,
    pub water: Asset,
}

impl AssetStore {
    pub fn new() -> anyhow::Result<Self> {
        let mesh = Rc::new(Model::from_path("./assets/ship.fbx")?);
        let vertex_source = CString::new(include_str!("shaders/ship.vert.glsl"))?;
        let fragment_source = CString::new(include_str!("shaders/ship.frag.glsl"))?;
        let shader = Rc::new(ShaderProgram::new(
            vertex_source.as_c_str(),
            fragment_source.as_c_str(),
        )?);
        let texture = Rc::new(Texture::new("./assets/color_atlas.png")?);
        let material = Rc::new(Material::new(shader, Some(texture)));
        let ship = Asset { mesh, material };

        let mesh = Rc::new(Model::from_path("./assets/plane.fbx")?);
        let vertex_source = CString::new(include_str!("shaders/water.vert.glsl"))?;
        let fragment_source = CString::new(include_str!("shaders/water.frag.glsl"))?;
        let shader = Rc::new(ShaderProgram::new(
            vertex_source.as_c_str(),
            fragment_source.as_c_str(),
        )?);
        let material = Rc::new(Material::new(shader, None));
        let water = Asset { mesh, material };

        Ok(Self { ship, water })
    }
}
