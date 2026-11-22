use std::ffi::{CStr, CString};

use gl::{COMPILE_STATUS, INFO_LOG_LENGTH, types::*};

pub fn compile_shader(source: &CStr, shader_type: GLenum) -> Result<GLuint, String> {
    unsafe {
        let shader = gl::CreateShader(shader_type);
        gl::ShaderSource(shader, 1, &source.as_ptr(), std::ptr::null());
        gl::CompileShader(shader);

        let mut success = 1;
        gl::GetShaderiv(shader, COMPILE_STATUS, &mut success);
        if success == 0 {
            Ok(shader)
        } else {
            let mut capacity = 0;
            gl::GetShaderiv(shader, INFO_LOG_LENGTH, &mut capacity);
            let mut buffer = Vec::with_capacity(capacity as usize + 1);
            buffer.extend(b" ".iter().cycle().take(capacity as usize));
            let error: CString = CString::from_vec_unchecked(buffer);
            gl::GetShaderInfoLog(
                shader,
                capacity,
                std::ptr::null_mut(),
                error.as_ptr() as *mut gl::types::GLchar,
            );

            Err(error.to_string_lossy().into_owned())
        }
    }
}
