use bevy::app::plugin_group;

mod gaussian_blur;
mod mix;
pub mod sand;
mod temporal;
mod threshold;

pub mod prelude {
    use super::gaussian_blur;
    use super::mix;
    use super::sand;
    use super::temporal;
    use super::threshold;

    pub use gaussian_blur::{GaussianBlurPlugin, GaussianBlurSettings};
    pub use mix::{MixPlugin, MixSettings};
    pub use sand::{SandPlugin, SandSettings};
    pub use temporal::{TemporalPlugin, TemporalSettings};
    pub use threshold::{ThresholdPlugin, ThresholdSettings};
}

plugin_group! {
    pub struct PostProcessPlugins {
        prelude:::ThresholdPlugin,
        prelude:::MixPlugin,
        prelude:::GaussianBlurPlugin,
        prelude:::TemporalPlugin,
    }
}
