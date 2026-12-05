//! Persistent renderer for the editor viewport. Requests arriving during a draw are coalesced.
use eframe::egui;
use s2fm::{dmx, render, shot, timeline::Cam};
use std::path::{Path, PathBuf};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

static RENDERER: Mutex<()> = Mutex::new(());

fn document(template: &Path, base: &Path, shot: &shot::Shot) -> Result<dmx::Doc, String> {
    let bytes = std::fs::read(template).map_err(|e| format!("{}: {e}", template.display()))?;
    let mut doc = dmx::read(&bytes)?;
    shot::shot(&mut doc, shot, base, "preview.dmx")?;
    Ok(doc)
}

pub fn export(
    template: PathBuf,
    base: PathBuf,
    shot: shot::Shot,
    assets: PathBuf,
    folder: PathBuf,
    ctx: egui::Context,
) -> Receiver<Result<String, String>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = (|| {
            let _guard = RENDERER.lock().unwrap_or_else(|p| p.into_inner());
            let doc = document(&template, &base, &shot)?;
            render::export(&doc, &folder, &assets)
        })();
        let _ = tx.send(result);
        ctx.request_repaint();
    });
    rx
}

use std::sync::mpsc::{self, Receiver, Sender};

type Request = (f64, Option<Cam>);
struct Worker {
    progress: Sender<&'static str>,
    cancelled: Arc<AtomicBool>,
    requests: Receiver<Request>,
    results: Sender<Result<(Cam, egui::ColorImage), String>>,
    ctx: egui::Context,
}

impl render::Preview for Worker {
    fn progress(&mut self, stage: &'static str) {
        let _ = self.progress.send(stage);
        self.ctx.request_repaint();
    }
    fn cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }

    fn next_view(&mut self) -> Option<Request> {
        let mut view = self.requests.recv().ok()?;
        loop {
            match self.requests.try_recv() {
                Ok(newer) => view = newer,
                Err(mpsc::TryRecvError::Empty) => return Some(view),
                Err(mpsc::TryRecvError::Disconnected) => return None,
            }
        }
    }

    fn present(&mut self, camera: Cam, width: u32, height: u32, pixels: Vec<u8>) {
        let image =
            egui::ColorImage::from_rgba_unmultiplied([width as usize, height as usize], &pixels);
        let _ = self.results.send(Ok((camera, image)));
        self.ctx.request_repaint();
    }
}

pub struct Viewport {
    pub stage: &'static str,
    progress: Receiver<&'static str>,
    cancelled: Arc<AtomicBool>,
    requests: Sender<Request>,
    results: Receiver<Result<(Cam, egui::ColorImage), String>>,
    requested: Option<Request>,
    pub image: Option<egui::TextureHandle>,
    pub camera: Option<Cam>,
    pub error: Option<String>,
}

impl Viewport {
    pub fn load(
        template: PathBuf,
        assets: PathBuf,
        base: PathBuf,
        shot: shot::Shot,
        ctx: egui::Context,
    ) -> Self {
        let (tx, requests) = mpsc::channel();
        let (results, rx) = mpsc::channel();
        let (progress, stages) = mpsc::channel();
        let cancelled = Arc::new(AtomicBool::new(false));
        let stop = cancelled.clone();
        std::thread::spawn(move || {
            let mut worker = Worker {
                progress,
                cancelled: stop.clone(),
                requests,
                results,
                ctx,
            };
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _guard = RENDERER.lock().unwrap_or_else(|p| p.into_inner());
                if stop.load(Ordering::Acquire) {
                    return Ok(());
                }
                let doc = document(&template, &base, &shot)?;
                if stop.load(Ordering::Acquire) {
                    return Ok(());
                }
                render::preview(&doc, &assets, &mut worker)
            }))
            .unwrap_or_else(|_| Err("GPU worker stopped while preparing the scene".into()));
            if let Err(e) = result {
                let _ = worker.results.send(Err(e));
                worker.ctx.request_repaint();
            }
        });
        Self {
            progress: stages,
            stage: "Preparing shot animation...",
            cancelled,
            requests: tx,
            results: rx,
            requested: None,
            image: None,
            camera: None,
            error: None,
        }
    }

    pub fn update(&mut self, time: f64, camera: Option<Cam>, ctx: &egui::Context) {
        if let Some(stage) = self.progress.try_iter().last() {
            self.stage = stage;
        }
        let view = (time, camera);
        if self.requested != Some(view) && self.error.is_none() {
            let _ = self.requests.send(view);
            self.requested = Some(view);
        }
        match self.results.try_iter().last() {
            Some(Ok((cam, pixels))) => {
                self.camera = Some(cam);
                if let Some(texture) = &mut self.image {
                    texture.set(pixels, egui::TextureOptions::LINEAR);
                } else {
                    self.image = Some(ctx.load_texture(
                        "Rendered shot",
                        pixels,
                        egui::TextureOptions::LINEAR,
                    ));
                }
            }
            Some(Err(e)) => self.error = Some(e),
            None => {}
        }
    }
}

impl Drop for Viewport {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Release);
    }
}
