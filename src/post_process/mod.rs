use bevy::app::plugin_group;

mod gaussian_blur;
mod temporal;
mod threshold;

pub mod prelude {
    use super::gaussian_blur;
    use super::temporal;
    use super::threshold;

    pub use gaussian_blur::{GaussianBlurPlugin, GaussianBlurSettings};
    pub use temporal::{TemporalImage, TemporalPlugin, TemporalSettings};
    pub use threshold::{ThresholdPlugin, ThresholdSettings};
}

plugin_group! {
    pub struct PostProcessPlugins {
        prelude:::ThresholdPlugin,
        prelude:::GaussianBlurPlugin,
        prelude:::TemporalPlugin,
    }
}
