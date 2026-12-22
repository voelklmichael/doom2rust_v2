//! Bounding box helpers (C: m_bbox.c).
use crate::types::*;
pub fn M_ClearBox(box_0: &mut [Fixed; 4]) {
    box_0[BOXRIGHT] = Fixed(INT_MIN);
    box_0[BOXTOP] = Fixed(INT_MIN);
    box_0[BOXLEFT] = Fixed(INT_MAX);
    box_0[BOXBOTTOM] = Fixed(INT_MAX);
}
pub fn M_AddToBox(box_0: &mut [Fixed; 4], x: Fixed, y: Fixed) {
    if x < box_0[BOXLEFT] {
        box_0[BOXLEFT] = x;
    } else if x > box_0[BOXRIGHT] {
        box_0[BOXRIGHT] = x;
    }
    if y < box_0[BOXBOTTOM] {
        box_0[BOXBOTTOM] = y;
    } else if y > box_0[BOXTOP] {
        box_0[BOXTOP] = y;
    }
}
