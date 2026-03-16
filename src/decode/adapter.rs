use fixed_resample::rubato::audioadapter::Adapter;

/// [`Adapter`] wrapper for a slice of slices.
pub(super) struct SequentialSliceOfSlices<'a, T> {
    buf: &'a [&'a [T]],
    frames: usize,
    channels: usize,
}

impl<'a, T> SequentialSliceOfSlices<'a, T> {
    pub fn new(buf: &'a [&'a [T]], channels: usize, frames: usize) -> Self {
        assert_eq!(buf.len(), channels);
        for ch in buf.iter() {
            assert!(ch.len() >= frames);
        }

        Self {
            buf,
            frames,
            channels,
        }
    }
}

impl<'a, T> Adapter<'a, T> for SequentialSliceOfSlices<'a, T>
where
    T: Clone,
{
    unsafe fn read_sample_unchecked(&self, channel: usize, frame: usize) -> T {
        // Safety: The number of channels and the length of each channel
        // was checked in the constructor.
        self.buf.get_unchecked(channel).get_unchecked(frame).clone()
    }

    fn channels(&self) -> usize {
        self.channels
    }

    fn frames(&self) -> usize {
        self.frames
    }

    fn copy_from_channel_to_slice(&self, channel: usize, skip: usize, slice: &mut [T]) -> usize {
        if channel >= self.channels || skip >= self.frames {
            return 0;
        }
        let frames_to_write = if (self.frames - skip) < slice.len() {
            self.frames - skip
        } else {
            slice.len()
        };
        slice[..frames_to_write].clone_from_slice(&self.buf[channel][skip..skip + frames_to_write]);
        frames_to_write
    }
}
