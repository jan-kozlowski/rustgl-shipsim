use gl::{
    LINEAR, REPEAT, RGBA, TEXTURE_2D, TEXTURE_MAG_FILTER, TEXTURE_MIN_FILTER, TEXTURE_WRAP_S,
    TEXTURE_WRAP_T, UNSIGNED_BYTE,
    types::{GLenum, GLuint},
};
use image::ImageReader;

pub struct Texture {
    pub id: GLuint,
}

impl Texture {
    pub fn new(path: &str) -> anyhow::Result<Self> {
        let image = ImageReader::open(path)?.decode()?.flipv().into_rgba8();
        let (width, height) = image.dimensions();
        let data = image.as_raw().as_ptr().cast();

        unsafe {
            let mut texture = 0;
            gl::GenTextures(1, &mut texture);
            gl::BindTexture(TEXTURE_2D, texture);
            gl::TexParameteri(TEXTURE_2D, TEXTURE_WRAP_S, REPEAT as i32);
            gl::TexParameteri(TEXTURE_2D, TEXTURE_WRAP_T, REPEAT as i32);
            gl::TexParameteri(TEXTURE_2D, TEXTURE_MIN_FILTER, LINEAR as i32);
            gl::TexParameteri(TEXTURE_2D, TEXTURE_MAG_FILTER, LINEAR as i32);

            gl::TexImage2D(
                TEXTURE_2D,
                0,
                RGBA as i32,
                width as i32,
                height as i32,
                0,
                RGBA,
                UNSIGNED_BYTE,
                data,
            );
            gl::GenerateMipmap(TEXTURE_2D);

            Ok(Self { id: texture })
        }
    }

    pub fn bind(&self, texture: GLenum) {
        unsafe {
            gl::ActiveTexture(texture);
            gl::BindTexture(TEXTURE_2D, self.id);
        }
    }
}

impl Drop for Texture {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteTextures(1, &self.id);
        }
    }
}
