use std::ffi::CStr;

use anyhow::anyhow;
use gl::{
    COMPILE_STATUS, FRAGMENT_SHADER, INFO_LOG_LENGTH, LINK_STATUS, TRUE, VERTEX_SHADER, types::*,
};

use crate::math::{M4, V3};

struct Shader {
    id: GLuint,
}

pub struct ShaderProgram {
    pub id: GLuint,
    vertex_shader: Shader,
    fragment_shader: Shader,
}

impl ShaderProgram {
    pub fn new(vertex_source: &CStr, fragment_source: &CStr) -> anyhow::Result<Self> {
        let vertex_shader = compile_shader(vertex_source, VERTEX_SHADER)?;
        let fragment_shader = compile_shader(fragment_source, FRAGMENT_SHADER)?;

        unsafe {
            let id = gl::CreateProgram();
            gl::AttachShader(id, vertex_shader.id);
            gl::AttachShader(id, fragment_shader.id);
            gl::LinkProgram(id);
            let shader = Self {
                id,
                vertex_shader,
                fragment_shader,
            };

            let mut success = 0;
            gl::GetProgramiv(id, LINK_STATUS, &mut success);
            if success != 0 {
                Ok(shader)
            } else {
                Err(anyhow!(
                    "failed to link shader program: {}",
                    get_info_log(id, gl::GetProgramiv, gl::GetProgramInfoLog)
                ))
            }
        }
    }

    pub fn run(&self) {
        unsafe {
            gl::UseProgram(self.id);
        }
    }

    pub fn set_f(&self, name: &CStr, f: GLfloat) {
        unsafe {
            gl::Uniform1f(gl::GetUniformLocation(self.id, name.as_ptr()), f);
        }
    }

    pub fn set_v3(&self, name: &CStr, v3: &V3) {
        unsafe {
            gl::Uniform3fv(
                gl::GetUniformLocation(self.id, name.as_ptr()),
                1,
                v3.as_ptr(),
            );
        }
    }

    pub fn set_m4(&self, name: &CStr, m4: &M4) {
        unsafe {
            gl::UniformMatrix4fv(
                gl::GetUniformLocation(self.id, name.as_ptr()),
                1,
                TRUE,
                m4.as_ptr(),
            );
        }
    }
}

fn compile_shader(source: &CStr, shader_type: GLenum) -> anyhow::Result<Shader> {
    unsafe {
        let shader = Shader {
            id: gl::CreateShader(shader_type),
        };
        gl::ShaderSource(shader.id, 1, &source.as_ptr(), std::ptr::null());
        gl::CompileShader(shader.id);

        let mut success = 0;
        gl::GetShaderiv(shader.id, COMPILE_STATUS, &mut success);
        if success != 0 {
            Ok(shader)
        } else {
            Err(anyhow!(
                "failed to compile shader: {}",
                get_info_log(shader.id, gl::GetShaderiv, gl::GetShaderInfoLog)
            ))
        }
    }
}

fn get_info_log(
    id: GLuint,
    get_iv: unsafe fn(GLuint, GLenum, *mut GLint),
    get_log: unsafe fn(GLuint, GLsizei, *mut GLsizei, *mut GLchar),
) -> String {
    unsafe {
        let mut len = 0;
        get_iv(id, INFO_LOG_LENGTH, &mut len);
        let mut buf = vec![0u8; len.max(1) as usize];
        let mut written = 0;
        get_log(id, len, &mut written, buf.as_mut_ptr().cast());
        buf.truncate(written.max(0) as usize);
        String::from_utf8_lossy(&buf).into_owned()
    }
}

impl Drop for Shader {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteShader(self.id);
        }
    }
}

impl Drop for ShaderProgram {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteProgram(self.id);
        }
    }
}
