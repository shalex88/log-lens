use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};

/// Each revision has its own receiver. Dropping it prevents a late completion
/// from reaching a newer request, even if the old worker missed cancellation.
pub struct Job<T> {
    active: Option<(Receiver<io::Result<T>>, Arc<Progress>)>,
}

impl<T> Default for Job<T> {
    fn default() -> Self {
        Self { active: None }
    }
}

#[derive(Default)]
pub struct Progress {
    cancelled: AtomicBool,
    percent: AtomicU32,
}

impl Progress {
    pub fn report(&self, current: u64, total: u64) -> io::Result<()> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let percent = (current as u128 * 100 / total.max(1) as u128).min(100);
        self.percent.store(percent as u32, Ordering::Relaxed);
        Ok(())
    }
}

impl<T> Job<T> {
    pub fn start(&mut self, work: impl FnOnce(&Progress) -> io::Result<T> + Send + 'static)
    where
        T: Send + 'static,
    {
        self.cancel();
        let (sender, receiver) = mpsc::channel();
        let progress = Arc::new(Progress::default());
        let worker = progress.clone();
        let result = std::thread::Builder::new().spawn(move || {
            let _ = sender.send(work(&worker));
        });
        if let Err(error) = result {
            let (sender, receiver) = mpsc::channel();
            let _ = sender.send(Err(error));
            self.active = Some((receiver, progress));
        } else {
            self.active = Some((receiver, progress));
        }
    }

    pub fn progress(&self) -> Option<u32> {
        self.active
            .as_ref()
            .map(|(_, progress)| progress.percent.load(Ordering::Relaxed))
    }

    pub fn cancel(&mut self) {
        if let Some((_, progress)) = self.active.take() {
            progress.cancelled.store(true, Ordering::Relaxed);
        }
    }

    pub fn poll(&mut self) -> Option<io::Result<T>> {
        let result = match self.active.as_ref()?.0.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => {
                Err(io::Error::other("Background task ended unexpectedly"))
            }
        };
        self.active = None;
        Some(result)
    }

    pub fn wait(&mut self) -> Option<io::Result<T>> {
        let (receiver, _) = self.active.take()?;
        Some(
            receiver
                .recv()
                .unwrap_or_else(|_| Err(io::Error::other("Background task ended unexpectedly"))),
        )
    }
}

impl<T> Drop for Job<T> {
    fn drop(&mut self) {
        self.cancel();
    }
}
