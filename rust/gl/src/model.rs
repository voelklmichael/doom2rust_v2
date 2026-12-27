//! Models that move: corners that follow joints. They stay in the memory of the graphics card, with the poses of all frames.
use crate::{Painter, Texture, image, set_filter, with_brightness};
use glow::HasContext;

/// What a model is made of.
pub struct ModelData<'a> {
    /// For each corner `f32` position (3), normal (3), texture coordinates (2); `u8` color (4), joints (4), weights (4) and
    /// how much it glows (4 times the same).
    pub corners: &'a [u8],
    /// `u32`, three for a triangle.
    pub indices: &'a [u8],
    pub joints: usize,
    /// For each frame and joint the three rows of its matrix, 12 `f32`.
    pub poses: &'a [u8],
}

const CORNER: usize = 48;
/// Bytes of a pose for each joint.
const JOINT: usize = 48;

pub struct Model {
    array: glow::VertexArray,
    poses: glow::Texture,
}

/// Triangles of a model with the same texture.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub texture: Texture,
    /// The first index and how many there are.
    pub first: usize,
    pub count: usize,
    /// Its triangles are seen from behind too.
    pub is_two_sided: bool,
    /// Lets things behind show through.
    pub is_clear: bool,
}

/// Where a model stands and how it looks.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// From the level to the window, column by column.
    pub matrix: [f32; 16],
    /// From the model to the level, column by column.
    pub place: [f32; 16],
    /// Two frames, and how far it is from the first to the second one.
    pub frames: (usize, usize, f32),
    /// The light where it is, from 0 to 1.
    pub light: f32,
    /// Makes it darker the farther away it is, as the original does.
    pub fades: bool,
    /// Where most of the light comes from.
    pub lit_from: [f32; 3],
    pub color: [f32; 4],
}

const VERTICES: &str = "#version 330 core
layout(location = 0) in vec3 pos;
layout(location = 1) in vec3 normal;
layout(location = 2) in vec2 uv;
layout(location = 3) in vec4 color;
layout(location = 4) in uvec4 joints;
layout(location = 5) in vec4 weights;
layout(location = 6) in vec4 glow;
uniform mat4 matrix;
uniform mat4 place;
uniform sampler2D poses;
uniform ivec2 frames;
uniform float part;
out vec2 v_uv;
out vec4 v_color;
out vec3 v_normal;
out float v_glow;
void main() {
    vec4 rows[3] = vec4[3](vec4(0.0), vec4(0.0), vec4(0.0));
    for (int i = 0; i < 4; i++) {
        if (weights[i] == 0.0) continue;
        for (int row = 0; row < 3; row++) {
            int column = int(joints[i]) * 3 + row;
            vec4 a = texelFetch(poses, ivec2(column, frames.x), 0);
            vec4 b = texelFetch(poses, ivec2(column, frames.y), 0);
            rows[row] += weights[i] * mix(a, b, part);
        }
    }
    vec4 p = vec4(pos, 1.0);
    vec3 at = vec3(dot(rows[0], p), dot(rows[1], p), dot(rows[2], p));
    vec3 n = vec3(dot(rows[0].xyz, normal), dot(rows[1].xyz, normal), dot(rows[2].xyz, normal));
    gl_Position = matrix * place * vec4(at, 1.0);
    v_normal = mat3(place) * n;
    v_uv = uv;
    v_color = color;
    v_glow = glow.x;
}";

const PIXELS: &str = "
in vec2 v_uv;
in vec4 v_color;
in vec3 v_normal;
in float v_glow;
uniform sampler2D tex;
uniform float light;
uniform bool fades;
uniform vec3 lit_from;
uniform vec4 color;
out vec4 frag;
void main() {
    vec4 c = texture(tex, v_uv) * v_color * color;
    if (c.a < 0.1) discard;
    float side = dot(normalize(v_normal + vec3(1e-6)), lit_from);
    float around = fades ? brightness(light, 1.0 / gl_FragCoord.w) : 0.25 + 0.85 * light;
    vec3 lit = (fades ? darkened(c.rgb, around) : c.rgb * around) * (0.8 + 0.45 * side);
    frag = seen(vec4(mix(lit, c.rgb, v_glow), c.a));
}";

pub unsafe fn program(gl: &glow::Context) -> Result<glow::Program, String> {
    unsafe {
        let program = crate::program(gl, VERTICES, &with_brightness(PIXELS))?;
        gl.use_program(Some(program));
        gl.uniform_1_i32(gl.get_uniform_location(program, "poses").as_ref(), 1);
        Ok(program)
    }
}

// SAFETY: as in the rest of the painter; the sizes of the data are checked before it is used.
impl Painter {
    pub fn upload_model(&self, data: &ModelData) -> Model {
        assert_eq!(data.corners.len() % CORNER, 0);
        let row = data.joints * JOINT;
        assert!(row > 0 && data.poses.len().is_multiple_of(row));
        let corners = (data.corners.len() / CORNER) as u32;
        let indices = data.indices.as_chunks::<4>().0;
        assert!(indices.iter().all(|&i| u32::from_le_bytes(i) < corners));
        let gl = &self.gl;
        unsafe {
            let array = gl.create_vertex_array().expect("an array");
            gl.bind_vertex_array(Some(array));
            for (kind, bytes) in [
                (glow::ARRAY_BUFFER, data.corners),
                (glow::ELEMENT_ARRAY_BUFFER, data.indices),
            ] {
                let buffer = gl.create_buffer().expect("a buffer");
                gl.bind_buffer(kind, Some(buffer));
                gl.buffer_data_u8_slice(kind, bytes, glow::STATIC_DRAW);
            }
            let stride = CORNER as i32;
            for (i, (size, offset)) in [(3, 0), (3, 12), (2, 24)].into_iter().enumerate() {
                gl.enable_vertex_attrib_array(i as u32);
                gl.vertex_attrib_pointer_f32(i as u32, size, glow::FLOAT, false, stride, offset);
            }
            for (i, offset) in [(3, 32), (5, 40), (6, 44)] {
                gl.enable_vertex_attrib_array(i);
                gl.vertex_attrib_pointer_f32(i, 4, glow::UNSIGNED_BYTE, true, stride, offset);
            }
            gl.enable_vertex_attrib_array(4);
            gl.vertex_attrib_pointer_i32(4, 4, glow::UNSIGNED_BYTE, stride, 36);
            gl.bind_vertex_array(Some(self.array));
            let poses = gl.create_texture().expect("a texture");
            gl.bind_texture(glow::TEXTURE_2D, Some(poses));
            set_filter(gl, glow::NEAREST, glow::NEAREST);
            image(
                gl,
                (data.joints * 3, data.poses.len() / row),
                glow::RGBA32F,
                glow::RGBA,
                glow::FLOAT,
                data.poses,
            );
            Model { array, poses }
        }
    }

    /// Draws these parts of a model.
    pub fn draw_model(&self, model: &Model, parts: &[Part], pose: &Pose) {
        let gl = &self.gl;
        unsafe {
            gl.use_program(Some(self.model));
            let at = |name| gl.get_uniform_location(self.model, name);
            gl.uniform_matrix_4_f32_slice(at("matrix").as_ref(), false, &pose.matrix);
            gl.uniform_matrix_4_f32_slice(at("place").as_ref(), false, &pose.place);
            let (first, second, part) = pose.frames;
            gl.uniform_2_i32(at("frames").as_ref(), first as i32, second as i32);
            gl.uniform_1_f32(at("part").as_ref(), part);
            gl.uniform_1_f32(at("light").as_ref(), pose.light);
            gl.uniform_1_i32(at("fades").as_ref(), pose.fades as i32);
            gl.uniform_3_f32_slice(at("lit_from").as_ref(), &pose.lit_from);
            gl.uniform_4_f32_slice(at("color").as_ref(), &pose.color);
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, Some(model.poses));
            gl.active_texture(glow::TEXTURE0);
            gl.bind_vertex_array(Some(model.array));
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
            for part in parts {
                self.switch(
                    true,
                    !part.is_two_sided,
                    part.is_clear || pose.color[3] < 1.0,
                );
                gl.bind_texture(glow::TEXTURE_2D, Some(part.texture.id));
                let (count, first) = (part.count as i32, part.first as i32 * 4);
                gl.draw_elements(glow::TRIANGLES, count, glow::UNSIGNED_INT, first);
            }
            gl.bind_vertex_array(Some(self.array));
        }
    }
}
