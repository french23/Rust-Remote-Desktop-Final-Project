use std::borrow::Cow;
use gstreamer as gst;
use gstreamer_app::{AppSrc, AppSink};
use gstreamer_video::{VideoInfo, VideoFormat};
use gst::prelude::*;
use anyhow::anyhow;

pub struct Vp8Encoder {
    appsrc: AppSrc,
    appsink: AppSink,
    pipeline: gst::Pipeline,
    pts: gst::ClockTime,
    frame_duration: gst::ClockTime,
    width: usize,
    height: usize,
}

impl Vp8Encoder {
    pub fn new(width: i32, height: i32, fps: (i32, i32)) -> Result<Self, anyhow::Error> {
        gst::init()?;

        let pipeline_str = r#"
            appsrc name=src is-live=true format=time
            ! videoconvert
            ! video/x-raw,format=I420
            ! vp8enc deadline=1 keyframe-max-dist=30 cpu-used=8
            ! appsink name=sink emit-signals=true sync=false
        "#;
        let pipeline = gst::parse::launch(pipeline_str)?
            .downcast::<gst::Pipeline>()
            .map_err(|_| anyhow!("Couldn't downcast to Pipeline"))?;

        // ---------- caps on AppSrc ----------
        let appsrc = pipeline.by_name("src").unwrap().downcast::<AppSrc>().unwrap();
        let caps = gst::Caps::builder("video/x-raw")
            .field("format", &"BGRA")
            .field("width", &width)
            .field("height", &height)
            .field("framerate", &gst::Fraction::new(fps.0, fps.1))
            .build();
        appsrc.set_caps(Some(&caps));

        pipeline.set_state(gst::State::Playing)?;
        let appsink = pipeline.by_name("sink").unwrap().downcast::<AppSink>().unwrap();

        let vi = VideoInfo::builder(VideoFormat::Bgra, width as u32, height as u32)
            .fps(gst::Fraction::new(fps.0, fps.1))
            .build()?;
        let frame_duration = gst::ClockTime::from_nseconds(
            (1_000_000_000u64 / vi.fps().numer() as u64) * vi.fps().denom() as u64,
        );

        Ok(Self {
            appsrc,
            appsink,
            pipeline,
            pts: gst::ClockTime::ZERO,
            frame_duration,
            width: width as usize,
            height: height as usize,
        })
    }

    /// `frame` is the raw BGRA buffer from `scrap`,
    /// `stride` is the exact bytes-per-row reported by `scrap::Frame::stride()`.
    pub fn encode_frame(&mut self, frame: &[u8], stride: usize) -> Result<Vec<u8>, anyhow::Error> {
        let row_bytes = self.width * 4; // BGRA ⇒ 4 bytes per pixel

        // ---------- 1. Pack the frame (only if needed) ----------
        let packed: Cow<'_, [u8]> = if stride == row_bytes {
            // Fast path – already tightly packed
            Cow::Borrowed(frame)
        } else {
            // Repack into a contiguous buffer without padding
            let mut buf = Vec::with_capacity(row_bytes * self.height);
            for row in 0..self.height {
                let start = row * stride;
                let end   = start + row_bytes;          // we only want visible pixels
                buf.extend_from_slice(&frame[start..end]);
            }
            Cow::Owned(buf)
        };

        // ---------- 2. Wrap buffer and push into pipeline ----------
        let mut gst_buffer = gst::Buffer::with_size(packed.len())?;
        {
            let buf_ref = gst_buffer.get_mut().ok_or_else(|| anyhow!("No buffer ref"))?;
            buf_ref.set_pts(self.pts);
            buf_ref.set_duration(self.frame_duration);
            let mut map = buf_ref.map_writable()?;
            map.copy_from_slice(&packed);
        }
        self.pts += self.frame_duration;

        if self.appsrc.push_buffer(gst_buffer)? != gst::FlowSuccess::Ok {
            return Err(anyhow!("Failed to push buffer to appsrc"));
        }

        // Pull encoded VP8 sample
        let sample = self
            .appsink
            .pull_sample()
            .map_err(|e| anyhow!("Failed to pull sample: {e}"))?;
        let encoded_buf = sample
            .buffer()
            .ok_or_else(|| anyhow!("No buffer in sample"))?;
        let map = encoded_buf.map_readable()?;

        Ok(map.to_vec())
    }
}

impl Drop for Vp8Encoder {
    fn drop(&mut self) {
        let _ = self.appsrc.end_of_stream();
        let _ = self.pipeline.set_state(gst::State::Null);
    }
}