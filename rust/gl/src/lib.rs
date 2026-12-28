//! Drawing with OpenGL 3.3, as far as the game needs it: triangles with textures, and flat pictures that fill a part of the
//! window. All of the unsafe code is in here.
mod model;

pub use model::{Model, ModelData, Part, Pose};

use glow::HasContext;
use std::cell::Cell;
#[cfg(not(target_arch = "wasm32"))]
use std::ffi::c_void;

/// A corner of a triangle: position, texture coordinates, colour.
pub type Vertex = [f32; 9];

pub fn vertex(p: [f32; 3], uv: [f32; 2], c: [f32; 4]) -> Vertex {
    [p[0], p[1], p[2], uv[0], uv[1], c[0], c[1], c[2], c[3]]
}

/// A part of the window in pixels: left, bottom, width, height.
pub type Area = [f32; 4];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Texture {
    id: glow::Texture,
    has_relief: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Filter {
    /// Shows the pixels as they are.
    Sharp,
    /// For fine pictures, which are mostly made smaller.
    Smooth,
    /// The same, for surfaces: what is darker in the picture lies deeper. It shows if the [`Style`] has a lamp.
    Relief,
}

/// How triangles are drawn.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// Column by column.
    pub matrix: [f32; 16],
    /// Leaves out what is behind something else.
    pub depth: bool,
    /// Leaves out triangles that are seen from behind, that is with their corners clockwise.
    pub cull: bool,
    /// Lets things behind show through where colours are not opaque.
    pub blend: bool,
    /// Sees through whatever is nearer than this: position in the window, depth and radius.
    pub hole: Option<[f32; 4]>,
    /// Darkens what cannot be seen from this spot on the ground; see [`Painter::set_sight`].
    pub sight_from: Option<[f32; 2]>,
    /// Makes it darker the farther away it is, as the original does.
    pub fades: bool,
    /// Shows the texture as the sky.
    pub sky: Option<Sky>,
    /// Where the light comes from that shows the relief of surfaces.
    pub lamp: Option<[f32; 3]>,
}

/// A texture that moves only as the eye turns, like the original sky.
#[derive(Clone, Copy, Debug)]
pub struct Sky {
    pub eye: [f32; 3],
    /// The size of the picture on a screen of 320 by 200 pixels.
    pub size: [f32; 2],
}

impl Style {
    /// Flat shapes on top of everything.
    pub fn flat(matrix: [f32; 16]) -> Self {
        Self {
            matrix,
            depth: false,
            cull: false,
            blend: true,
            hole: None,
            sight_from: None,
            fades: false,
            sky: None,
            lamp: None,
        }
    }
}

const SCENE_VERTICES: &str = "
layout(location = 0) in vec3 pos;
layout(location = 1) in vec2 uv;
layout(location = 2) in vec4 color;
uniform mat4 mvp;
out vec2 v_uv;
out vec4 v_color;
out vec3 v_world;
void main() {
    gl_Position = mvp * vec4(pos, 1.0);
    v_uv = uv;
    v_color = color;
    v_world = pos;
}";

const SCENE_PIXELS: &str = "in vec2 v_uv;
in vec4 v_color;
in vec3 v_world;
uniform sampler2D tex;
// distance to the nearest wall in every direction from the player
uniform sampler2D sight;
// player position on the ground; z: dim what is out of sight
uniform vec3 fog;
// hole around the player: window position, depth and radius (0 = off)
uniform vec4 hole;
uniform bool fades;
// the eye, and the size of the picture of the sky (0 = no sky)
uniform vec3 eye;
uniform vec2 sky;
uniform bool has_relief;
uniform vec3 lamp;
out vec4 frag;
float height(vec2 at) {
    return dot(texture(tex, at).rgb, vec3(0.3, 0.59, 0.11));
}
// how much brighter or darker the relief makes a spot of a surface
float relief() {
    // the ways along the surface in which the picture goes to the right and down
    vec3 dx = dFdx(v_world), dy = dFdy(v_world);
    vec2 du = dFdx(v_uv), dv = dFdy(v_uv);
    vec3 n = normalize(cross(dx, dy));
    vec3 right = normalize(cross(dy, n) * du.x + cross(n, dx) * dv.x);
    vec3 down = normalize(cross(dy, n) * du.y + cross(n, dx) * dv.y);
    // from pixel to pixel of the picture or of the window, whichever is larger
    vec2 wide = max(1.5 / vec2(textureSize(tex, 0)), 0.5 * (abs(du) + abs(dv)));
    float across = height(v_uv + vec2(wide.x, 0.0)) - height(v_uv - vec2(wide.x, 0.0));
    float along = height(v_uv + vec2(0.0, wide.y)) - height(v_uv - vec2(0.0, wide.y));
    vec3 to_lamp = normalize(lamp - v_world);
    if (dot(n, to_lamp) < 0.0) n = -n;
    vec3 bumpy = normalize(n - 1.6 * (right * across + down * along));
    float flat_side = dot(n, to_lamp), side = max(dot(bumpy, to_lamp), 0.0);
    return clamp(1.0 + 0.9 * (side - flat_side) + 0.5 * (pow(side, 24.0) - pow(flat_side, 24.0)), 0.3, 1.8);
}
void main() {
    float ahead = 1.0 / gl_FragCoord.w;
    if (sky.x > 0.0) {
        vec3 d = v_world - eye;
        // it goes four times around, and has row 100 at the height of the eye
        vec2 at = vec2(atan(d.y, d.x) / 6.28318530718 * 1024.0, 100.0 - 160.0 * d.z / ahead);
        frag = vec4(textureLod(tex, at / sky, 0.0).rgb, 1.0);
        return;
    }
    vec4 c = texture(tex, v_uv);
    if (has_relief) c.rgb *= relief();
    if (fades) {
        // the brightest part of the color stands for the light, see `gray`
        float most = max(max(v_color.r, v_color.g), max(v_color.b, 0.01));
        c = vec4(darkened(c.rgb * v_color.rgb / most, brightness((most - 0.25) / 0.85, ahead)), c.a * v_color.a);
    } else {
        c *= v_color;
    }
    if (c.a < 0.1) discard;
    if (hole.w > 0.0 && gl_FragCoord.z < hole.z && distance(gl_FragCoord.xy, hole.xy) < hole.w) {
        ivec2 p = ivec2(gl_FragCoord.xy);
        if ((p.x + 2 * p.y) % 4 != 0) discard;
    }
    if (fog.z > 0.0) {
        vec2 d = v_world.xy - fog.xy;
        float turn = atan(d.y, d.x) / 6.28318530718;
        float wall = texture(sight, vec2(turn, 0.5)).r;
        // the margin keeps the walls themselves and their tops lit
        c.rgb *= mix(1.0, 0.35, smoothstep(wall + 28.0, wall + 52.0, length(d)));
    }
    frag = seen(c);
}";

/// How bright the original makes something in this light (0 to 1) and at this distance, and how a color is seen.
const BRIGHTNESS: &str = "
uniform bool inverted;
vec4 seen(vec4 c) {
    return inverted ? vec4(vec3(1.0 - dot(c.rgb, vec3(0.299, 0.587, 0.114))), c.a) : c;
}
float brightness(float light, float ahead) {
    float darker = (15.0 - light * 255.0 / 16.0) * 4.0 - min(1280.0 / (ahead + 16.0), 24.0);
    return 1.0 - clamp(darker, 0.0, 31.0) / 32.0;
}
// The original has no dark pink and no very dark red in its palette: they become brown.
vec3 darkened(vec3 c, float bright) {
    float red = max(c.r - max(c.g, c.b), 0.0) * clamp(1.0 - 1.5 * max(c.g - c.b, 0.0) / max(c.r - c.g, 0.001), 0.0, 1.0);
    float sooner = 0.14 * smoothstep(0.1, 0.3, min(c.g, c.b) / max(c.r, 0.001));
    c += red * (1.0 - smoothstep(0.11, 0.24, c.r * bright - sooner)) * vec3(-0.25, 0.42, 0.06);
    return c * bright;
}
";

fn with_brightness(pixels: &str) -> String {
    format!("{BRIGHTNESS}{pixels}")
}

/// How every shader begins.
#[cfg(not(target_arch = "wasm32"))]
const VERSION: &str = "#version 330 core\n";
#[cfg(target_arch = "wasm32")]
const VERSION: &str = "#version 300 es\n\
    precision highp float;\nprecision highp int;\nprecision highp sampler2D;\n";

/// Two triangles that fill the viewport.
const PICTURE_VERTICES: &str = "
out vec2 at;
void main() {
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1);
    at = vec2(corner.x, 1.0 - corner.y);
    gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}";

const PICTURE_PIXELS: &str = "
in vec2 at;
uniform sampler2D tex;
// how often each pixel is repeated in both directions before the picture is smoothly made smaller
uniform vec2 repeat;
uniform bool opaque;
out vec4 frag;
vec4 pixel(vec2 p) {
    ivec2 size = textureSize(tex, 0);
    return texelFetch(tex, clamp(ivec2(floor(p / repeat)), ivec2(0), size - 1), 0);
}
void main() {
    vec2 p = at * vec2(textureSize(tex, 0)) * repeat - 0.5;
    vec2 corner = floor(p);
    vec2 part = p - corner;
    frag = mix(
        mix(pixel(corner), pixel(corner + vec2(1.0, 0.0)), part.x),
        mix(pixel(corner + vec2(0.0, 1.0)), pixel(corner + vec2(1.0, 1.0)), part.x),
        part.y);
    if (opaque) frag.a = 1.0;
}";

pub struct Painter {
    gl: glow::Context,
    scene: glow::Program,
    picture: glow::Program,
    model: glow::Program,
    array: glow::VertexArray,
    buffer: glow::Buffer,
    sight: glow::Texture,
    screen: glow::Texture,
    /// Textures stay sharp along floors that are seen at a flat angle.
    can_be_seen_flat: bool,
    /// The last style has a lamp.
    has_lamp: Cell<bool>,
}

// SAFETY (all `unsafe` blocks below): plain OpenGL calls on the context that `new` was promised, with objects that this
// painter created and slices that outlive the call.
impl Painter {
    /// # Safety
    /// An OpenGL context of version 3.3 or later has to be current as long as the painter is used, and `load` has to
    /// return the addresses of its functions.
    #[cfg(not(target_arch = "wasm32"))]
    pub unsafe fn new(load: impl FnMut(&str) -> *const c_void) -> Result<Self, String> {
        // SAFETY: what the caller promised
        unsafe { Self::with(glow::Context::from_loader_function(load)) }
    }

    /// The painter for a canvas in the browser.
    #[cfg(target_arch = "wasm32")]
    pub fn from_webgl2(context: web_sys::WebGl2RenderingContext) -> Result<Self, String> {
        // SAFETY: a WebGL context stays usable as long as something holds it, which the painter does
        unsafe { Self::with(glow::Context::from_webgl2_context(context)) }
    }

    unsafe fn with(gl: glow::Context) -> Result<Self, String> {
        unsafe {
            let scene = program(&gl, SCENE_VERTICES, &with_brightness(SCENE_PIXELS))?;
            let picture = program(&gl, PICTURE_VERTICES, PICTURE_PIXELS)?;
            let model = model::program(&gl)?;
            let array = gl.create_vertex_array()?;
            gl.bind_vertex_array(Some(array));
            let buffer = gl.create_buffer()?;
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            let stride = size_of::<Vertex>() as i32;
            for (i, (size, offset)) in [(3, 0), (2, 12), (4, 20)].into_iter().enumerate() {
                gl.enable_vertex_attrib_array(i as u32);
                gl.vertex_attrib_pointer_f32(i as u32, size, glow::FLOAT, false, stride, offset);
            }
            let screen = gl.create_texture()?;
            let sight = gl.create_texture()?;
            for texture in [screen, sight] {
                gl.bind_texture(glow::TEXTURE_2D, Some(texture));
                set_filter(&gl, glow::NEAREST, glow::NEAREST);
            }
            // of the directions, the last is next to the first
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::REPEAT as i32);
            gl.use_program(Some(scene));
            gl.uniform_1_i32(gl.get_uniform_location(scene, "sight").as_ref(), 1);
            gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
            gl.front_face(glow::CCW);
            gl.enable(glow::SCISSOR_TEST);
            let extensions = gl.supported_extensions();
            let can_be_seen_flat = extensions.contains("GL_EXT_texture_filter_anisotropic");
            Ok(Self {
                can_be_seen_flat,
                has_lamp: Cell::new(false),
                gl,
                scene,
                picture,
                model,
                array,
                buffer,
                sight,
                screen,
            })
        }
    }

    /// A texture that repeats in both directions. `rgba` has four bytes for each pixel, the top row first.
    pub fn upload(&self, (width, height): (usize, usize), rgba: &[u8], filter: Filter) -> Texture {
        assert_eq!(rgba.len(), width * height * 4);
        let gl = &self.gl;
        unsafe {
            let texture = gl.create_texture().expect("a texture");
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            image(
                gl,
                (width, height),
                glow::RGBA8,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                rgba,
            );
            match filter {
                Filter::Sharp => set_filter(gl, glow::NEAREST, glow::NEAREST),
                Filter::Smooth | Filter::Relief => {
                    // fine detail shimmers without mipmaps
                    gl.generate_mipmap(glow::TEXTURE_2D);
                    set_filter(gl, glow::LINEAR_MIPMAP_LINEAR, glow::LINEAR);
                    if self.can_be_seen_flat {
                        let most = glow::TEXTURE_MAX_ANISOTROPY_EXT;
                        gl.tex_parameter_f32(glow::TEXTURE_2D, most, 8.0);
                    }
                }
            }
            Texture {
                id: texture,
                has_relief: filter == Filter::Relief,
            }
        }
    }

    /// Limits drawing to a part of the window.
    pub fn set_area(&self, area: Area) {
        let [x, y, width, height] = area.map(|v| v.round() as i32);
        unsafe {
            self.gl.viewport(x, y, width, height);
            self.gl.scissor(x, y, width, height);
        }
    }

    /// Fills the area with a colour, and forgets what was in front.
    pub fn clear(&self, [r, g, b]: [f32; 3]) {
        unsafe {
            self.gl.clear_color(r, g, b, 1.0);
            self.gl
                .clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        }
    }

    /// Sets how far one can see in each direction, counterclockwise from east.
    pub fn set_sight(&self, distances: &[f32]) {
        let bytes: Vec<u8> = distances.iter().flat_map(|d| d.to_ne_bytes()).collect();
        unsafe {
            self.gl.bind_texture(glow::TEXTURE_2D, Some(self.sight));
            image(
                &self.gl,
                (distances.len(), 1),
                glow::R32F,
                glow::RED,
                glow::FLOAT,
                &bytes,
            );
        }
    }

    unsafe fn switch(&self, depth: bool, cull: bool, blend: bool) {
        let gl = &self.gl;
        unsafe {
            for (what, is_on) in [
                (glow::DEPTH_TEST, depth),
                (glow::CULL_FACE, cull),
                (glow::BLEND, blend),
            ] {
                if is_on {
                    gl.enable(what);
                } else {
                    gl.disable(what);
                }
            }
        }
    }

    /// Sets how the next triangles are drawn.
    pub fn set_style(&self, style: &Style) {
        let gl = &self.gl;
        unsafe {
            self.switch(style.depth, style.cull, style.blend);
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
            gl.use_program(Some(self.scene));
            let at = |name| gl.get_uniform_location(self.scene, name);
            gl.uniform_matrix_4_f32_slice(at("mvp").as_ref(), false, &style.matrix);
            gl.uniform_4_f32_slice(at("hole").as_ref(), &style.hole.unwrap_or([0.0; 4]));
            let fog = style.sight_from.map_or([0.0; 3], |[x, y]| [x, y, 1.0]);
            gl.uniform_3_f32_slice(at("fog").as_ref(), &fog);
            gl.uniform_1_i32(at("fades").as_ref(), style.fades as i32);
            let sky = style.sky.map_or([0.0; 2], |sky| sky.size);
            gl.uniform_2_f32_slice(at("sky").as_ref(), &sky);
            let eye = style.sky.map_or([0.0; 3], |sky| sky.eye);
            gl.uniform_3_f32_slice(at("eye").as_ref(), &eye);
            self.has_lamp.set(style.lamp.is_some());
            let lamp = style.lamp.unwrap_or_default();
            gl.uniform_3_f32_slice(at("lamp").as_ref(), &lamp);
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.sight));
            gl.active_texture(glow::TEXTURE0);
        }
    }

    /// Whether everything but the sky is seen in grays that are inverted, until this is called again.
    pub fn set_inverted(&self, is_inverted: bool) {
        for program in [self.scene, self.model] {
            unsafe {
                self.gl.use_program(Some(program));
                let at = self.gl.get_uniform_location(program, "inverted");
                self.gl.uniform_1_i32(at.as_ref(), is_inverted as i32);
            }
        }
    }

    /// Draws triangles, three corners each.
    pub fn draw(&self, texture: Texture, corners: &[Vertex]) {
        let gl = &self.gl;
        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, Some(texture.id));
            let has_relief = texture.has_relief && self.has_lamp.get();
            let at = gl.get_uniform_location(self.scene, "has_relief");
            gl.uniform_1_i32(at.as_ref(), has_relief as i32);
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffer));
            let bytes =
                std::slice::from_raw_parts(corners.as_ptr().cast::<u8>(), size_of_val(corners));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::STREAM_DRAW);
            gl.draw_arrays(glow::TRIANGLES, 0, corners.len() as i32);
        }
    }

    /// Draws a picture that fills `area`: rows of `0xAARRGGBB`, the top one first. Each pixel is repeated until the
    /// picture is too large, and then it is smoothly made smaller: rows and columns look equally large and keep their
    /// edges. Without `opaque`, what was drawn before shows through where a pixel is 0.
    pub fn draw_picture(
        &self,
        area: Area,
        (width, height): (usize, usize),
        pixels: &[u32],
        opaque: bool,
    ) {
        assert_eq!(pixels.len(), width * height);
        // WebGL takes red first only
        let in_order = |p: &u32| {
            if cfg!(target_arch = "wasm32") {
                let [b, g, r, a] = p.to_le_bytes();
                [r, g, b, a]
            } else {
                p.to_le_bytes()
            }
        };
        let bytes: Vec<u8> = pixels.iter().flat_map(in_order).collect();
        self.set_area(area);
        let repeat = [area[2] / width as f32, area[3] / height as f32].map(|n| n.ceil().max(1.0));
        let gl = &self.gl;
        unsafe {
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            gl.use_program(Some(self.picture));
            gl.bind_texture(glow::TEXTURE_2D, Some(self.screen));
            let size = (width, height);
            image(
                gl,
                size,
                glow::RGBA8,
                if cfg!(target_arch = "wasm32") {
                    glow::RGBA
                } else {
                    glow::BGRA
                },
                glow::UNSIGNED_BYTE,
                &bytes,
            );
            let at = |name| gl.get_uniform_location(self.picture, name);
            gl.uniform_2_f32_slice(at("repeat").as_ref(), &repeat);
            gl.uniform_1_i32(at("opaque").as_ref(), opaque as i32);
            gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
        }
    }

    /// What was drawn in the window: three bytes for each pixel, the bottom row first.
    pub fn read(&self, (width, height): (usize, usize)) -> Vec<u8> {
        let mut pixels = vec![0; width * height * 3];
        unsafe {
            self.gl.read_pixels(
                0,
                0,
                width as i32,
                height as i32,
                glow::RGB,
                glow::UNSIGNED_BYTE,
                glow::PixelPackData::Slice(Some(&mut pixels)),
            );
        }
        pixels
    }
}

unsafe fn program(
    gl: &glow::Context,
    vertices: &str,
    pixels: &str,
) -> Result<glow::Program, String> {
    unsafe {
        let program = gl.create_program()?;
        for (kind, source) in [
            (glow::VERTEX_SHADER, vertices),
            (glow::FRAGMENT_SHADER, pixels),
        ] {
            let shader = gl.create_shader(kind)?;
            gl.shader_source(shader, &format!("{VERSION}{source}"));
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                return Err(gl.get_shader_info_log(shader));
            }
            gl.attach_shader(program, shader);
        }
        gl.link_program(program);
        if !gl.get_program_link_status(program) {
            return Err(gl.get_program_info_log(program));
        }
        Ok(program)
    }
}

/// How the bound texture looks when it is made smaller and larger.
unsafe fn set_filter(gl: &glow::Context, smaller: u32, larger: u32) {
    for (parameter, value) in [
        (glow::TEXTURE_MIN_FILTER, smaller),
        (glow::TEXTURE_MAG_FILTER, larger),
    ] {
        unsafe { gl.tex_parameter_i32(glow::TEXTURE_2D, parameter, value as i32) };
    }
}

/// Sets the picture of the bound texture.
unsafe fn image(
    gl: &glow::Context,
    (width, height): (usize, usize),
    stored_as: u32,
    format: u32,
    part: u32,
    bytes: &[u8],
) {
    unsafe {
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            stored_as as i32,
            width as i32,
            height as i32,
            0,
            format,
            part,
            glow::PixelUnpackData::Slice(Some(bytes)),
        );
    }
}
