//! Background worker thread for non-blocking progressive CPU path tracing.

use geo_kernel::render_delegate::{RenderDelegate, RenderFrameOutput, RenderSceneSnapshot};
use render_pathtracer::PathTracerDelegate;
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError};
use std::thread::JoinHandle;

struct CpuPtJob {
    snapshot: RenderSceneSnapshot,
    width: u32,
    height: u32,
}

/// Non-blocking background worker running `PathTracerDelegate` off the UI thread.
pub struct CpuPathTracerWorker {
    job_tx: SyncSender<CpuPtJob>,
    result_rx: Receiver<RenderFrameOutput>,
    latest_frame: Option<RenderFrameOutput>,
    in_flight: bool,
    _handle: Option<JoinHandle<()>>,
}

impl CpuPathTracerWorker {
    /// Spawns the background CPU path-tracing thread.
    #[must_use]
    pub fn spawn(max_bounces: u32, max_viewport_samples: u32) -> Self {
        let (job_tx, job_rx) = mpsc::sync_channel::<CpuPtJob>(1);
        let (result_tx, result_rx) = mpsc::channel::<RenderFrameOutput>();

        let handle = std::thread::Builder::new()
            .name("plumb-cpu-pathtracer".to_string())
            .spawn(move || {
                let mut delegate = PathTracerDelegate::new(max_bounces, max_viewport_samples);
                while let Ok(job) = job_rx.recv() {
                    delegate.sync_snapshot(&job.snapshot);
                    if let Some(frame_out) = delegate.render_progressive(job.width, job.height) {
                        if result_tx.send(frame_out).is_err() {
                            break;
                        }
                    }
                }
            })
            .ok();

        Self {
            job_tx,
            result_rx,
            latest_frame: None,
            in_flight: false,
            _handle: handle,
        }
    }

    /// Polls completed frames, submits a new progressive step if idle and below `max_samples`,
    /// and returns the latest available frame without blocking the UI thread.
    pub fn poll_and_submit(
        &mut self,
        snapshot: &RenderSceneSnapshot,
        width: u32,
        height: u32,
        max_samples: u32,
    ) -> Option<&RenderFrameOutput> {
        loop {
            match self.result_rx.try_recv() {
                Ok(frame) => {
                    self.latest_frame = Some(frame);
                    self.in_flight = false;
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.in_flight = false;
                    break;
                }
            }
        }

        let needs_more = self
            .latest_frame
            .as_ref()
            .is_none_or(|f| f.samples_accumulated < max_samples);

        if !self.in_flight && needs_more {
            let job = CpuPtJob {
                snapshot: snapshot.clone(),
                width,
                height,
            };
            if self.job_tx.try_send(job).is_ok() {
                self.in_flight = true;
            }
        }

        self.latest_frame.as_ref()
    }
}
