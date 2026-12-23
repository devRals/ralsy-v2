use rals_math::vectors::FVector4;

use crate::state::{StandardState, StateHandler};
use winit::application::ApplicationHandler;

pub trait App<S = StandardState>: ApplicationHandler<S>
where
    S: StateHandler,
{
    const DEFAULT_CLEAR_COLOR: FVector4;
    fn clear_color(&self) -> FVector4 {
        Self::DEFAULT_CLEAR_COLOR
    }
}
