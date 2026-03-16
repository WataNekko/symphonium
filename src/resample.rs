use std::{
    collections::HashMap,
    fmt::Debug,
    num::{NonZeroU32, NonZeroUsize},
};

pub use fixed_resample;

pub use fixed_resample::ResampleQuality;
use fixed_resample::{PacketResampler, ResamplerConfig, Sequential};

/// The parameters to get a custom resampler
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ResamplerParams {
    pub num_channels: NonZeroUsize,
    pub source_sample_rate: NonZeroU32,
    pub target_sample_rate: NonZeroU32,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ResamplerKey {
    pcm_sr: NonZeroU32,
    target_sr: NonZeroU32,
    channels: u16,
    quality: u16,
}

pub(crate) fn get_resampler<'a>(
    resamplers: &'a mut HashMap<ResamplerKey, PacketResampler<f32, Sequential<f32>>>,
    resample_quality: ResampleQuality,
    pcm_sr: NonZeroU32,
    target_sr: NonZeroU32,
    num_channels: NonZeroUsize,
) -> &'a mut PacketResampler<f32, Sequential<f32>> {
    let key = ResamplerKey {
        pcm_sr,
        target_sr,
        channels: num_channels.get() as u16,
        quality: match resample_quality {
            ResampleQuality::Low => 0,
            _ => 1,
        },
    };

    resamplers.entry(key).or_insert_with(|| {
        PacketResampler::new(
            num_channels.get(),
            pcm_sr.get(),
            target_sr.get(),
            ResamplerConfig {
                quality: resample_quality,
                ..Default::default()
            },
        )
    })
}
