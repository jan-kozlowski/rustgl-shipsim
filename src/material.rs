use crate::shader::ShaderProgram;
use crate::texture::Texture;
use std::rc::Rc;

#[derive(Clone)]
pub struct Material {
    pub shader: Rc<ShaderProgram>,
    pub texture: Option<Rc<Texture>>,
}

impl Material {
    pub fn new(shader: Rc<ShaderProgram>, texture: Option<Rc<Texture>>) -> Self {
        Self { shader, texture }
    }
}
