//! Shared by the desktop windows. Keep at most one waiting snapshot, never
//! schedule a later disk write behind a backlog of intermediate keystrokes.
use crate::Workspace;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex, mpsc},
    thread,
};

#[derive(Default)]
struct Queue {
    latest: Option<Workspace>,
    error: Option<String>,
}

pub struct Writer {
    queue: Arc<Mutex<Queue>>,
    wake: Option<mpsc::SyncSender<Option<mpsc::Sender<()>>>>,
    worker: Option<thread::JoinHandle<()>>,
}
impl gpui::Global for Writer {}

impl Writer {
    pub fn new(file: PathBuf) -> Self {
        let queue = Arc::new(Mutex::new(Queue::default()));
        let state = Arc::clone(&queue);
        let (wake, rx) = mpsc::sync_channel::<Option<mpsc::Sender<()>>>(1);
        let worker = thread::spawn(move || {
            while let Ok(barrier) = rx.recv() {
                let next = state.lock().unwrap().latest.take();
                if let Some(snapshot) = next {
                    let error = snapshot
                        .write(&file)
                        .err()
                        .map(|e| format!("Could not save changes. {e}"));
                    state.lock().unwrap().error = error;
                }
                if let Some(done) = barrier {
                    let _ = done.send(());
                }
            }
        });
        Self {
            queue,
            wake: Some(wake),
            worker: Some(worker),
        }
    }
    pub fn enqueue(&self, workspace: &Workspace) -> Option<String> {
        let latest = workspace.clone();
        let old = self.queue.lock().unwrap().latest.replace(latest);
        drop(old);
        if let Err(mpsc::TrySendError::Disconnected(_)) = self.wake.as_ref().unwrap().try_send(None)
        {
            return Some("Workspace save worker stopped.".into());
        }
        self.error()
    }
    // A queued notification may already have been consumed while the writer
    // is still replacing the file. Wait for acknowledgement after that write.
    pub fn flush(&self) -> bool {
        let (tx, rx) = mpsc::channel();
        self.wake.as_ref().is_some_and(|w| w.send(Some(tx)).is_ok())
            && rx.recv().is_ok()
            && self.error().is_none()
    }
    pub fn finish(mut self) -> Option<String> {
        self.wake.take();
        if self
            .worker
            .take()
            .is_some_and(|worker| worker.join().is_err())
        {
            return Some("The workspace save worker stopped.".into());
        }
        self.error()
    }
    pub fn error(&self) -> Option<String> {
        self.queue.lock().unwrap().error.clone()
    }
}
impl Drop for Writer {
    fn drop(&mut self) {
        // Closing the sender drains the final notification before recv exits.
        self.wake.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[test]
fn drains_latest_snapshot_on_close() {
    let file = std::env::temp_dir().join(format!("nori-{}.json", uuid::Uuid::new_v4()));
    {
        let writer = Writer::new(file.clone());
        let mut ws = Workspace::sample();
        for i in 0..80 {
            ws.pages[0].title = format!("Edit {i}");
            assert!(writer.enqueue(&ws).is_none());
        }
        assert!(writer.flush());
        assert_eq!(Workspace::read(&file).unwrap().pages[0].title, "Edit 79");
    }
    assert_eq!(Workspace::read(&file).unwrap().pages[0].title, "Edit 79");
    std::fs::remove_file(file).unwrap();
}
