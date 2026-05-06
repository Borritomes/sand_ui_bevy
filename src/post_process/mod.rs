use bevy::app::plugin_group;

mod threshold;
mod gaussian_blur;
mod temporal;
mod sand;

pub mod prelude {
    use super::threshold;
    use super::gaussian_blur;
    use super::temporal;
    use super::sand;

    pub use threshold::{ThresholdPlugin, ThresholdSettings};
    pub use gaussian_blur::{GaussianBlurPlugin, GaussianBlurSettings};
    pub use temporal::{TemporalPlugin, TemporalSettings};
    pub use sand::{SandPlugin, SandSettings};
}

plugin_group! {
    pub struct PostProcessPlugins {
        prelude:::ThresholdPlugin,
        prelude:::GaussianBlurPlugin,
        prelude:::TemporalPlugin,
    }
}
