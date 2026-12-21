//! Bounding box helpers (C: m_bbox.c).
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::*;
pub fn M_ClearBox(box_0: &mut [fixed_t; 4]) {
    box_0[BOXRIGHT as usize] = INT_MIN;
    box_0[BOXTOP as usize] = INT_MIN;
    box_0[BOXLEFT as usize] = INT_MAX;
    box_0[BOXBOTTOM as usize] = INT_MAX;
}
pub fn M_AddToBox(box_0: &mut [fixed_t; 4], x: fixed_t, y: fixed_t) {
    if x < box_0[BOXLEFT as usize] {
        box_0[BOXLEFT as usize] = x;
    } else if x > box_0[BOXRIGHT as usize] {
        box_0[BOXRIGHT as usize] = x;
    }
    if y < box_0[BOXBOTTOM as usize] {
        box_0[BOXBOTTOM as usize] = y;
    } else if y > box_0[BOXTOP as usize] {
        box_0[BOXTOP as usize] = y;
    }
}
