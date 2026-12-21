#![forbid(unsafe_code)]

pub struct ICdmusState {
    pub cd_Error: i32,
}
impl ICdmusState {
    pub const fn new() -> Self {
        Self {
            cd_Error: 0,
        }
    }
}
