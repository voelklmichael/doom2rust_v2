//! Bounding box helpers (C: m_bbox.c).
use crate::types::*;
pub fn M_ClearBox(box_0: &mut [Fixed; 4]) {
    box_0[BOXRIGHT as usize] = Fixed(INT_MIN);
    box_0[BOXTOP as usize] = Fixed(INT_MIN);
    box_0[BOXLEFT as usize] = Fixed(INT_MAX);
    box_0[BOXBOTTOM as usize] = Fixed(INT_MAX);
}
pub fn M_AddToBox(box_0: &mut [Fixed; 4], x: Fixed, y: Fixed) {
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
