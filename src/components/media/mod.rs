//! Production and media components: scrubbers, zoomable timelines, time rulers,
//! selection ranges, markers, track headers, waveforms, thumbnail strips, and
//! precision parameter controls.
//!
//! All components accept domain data and emit intent; decoding, playback, and
//! editing remain in their owning engines and applications.

mod knob;
mod scrubber;
mod thumbnails;
mod timeline;
mod tracks;

pub use knob::{precision_knob, step_parameter};
pub use scrubber::{format_timecode, scrubber};
pub use thumbnails::{
    ThumbnailSlot, thumbnail_strip, virtual_thumbnail_strip, visible_thumbnail_range,
};
pub use timeline::{
    RulerTick, TimelineIntent, TimelineMarker, TimelineView, ruler_ticks, time_ruler, timeline,
};
pub use tracks::{TrackIntent, downsample_peaks, track_header, waveform_view};
