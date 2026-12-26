//! What a pointing device asks a player to do. It is turned into the usual commands, as those of keys are.
use crate::math::fixed::Angle;

#[derive(Clone, Copy, Debug)]
pub struct Steer {
    /// The direction to turn to.
    pub heading: Angle,
    pub pace: SteerPace,
    pub attack: bool,
    pub open: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SteerPace {
    Stand,
    Walk,
    Run,
}
