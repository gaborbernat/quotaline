//! Runs the feed on a thread the dashboard waits for, so a live engine releases its lease before the process exits.

use std::{any::Any, io, sync::mpsc, thread};

pub(crate) struct Worker<J> {
    jobs: mpsc::Sender<J>,
    thread: Option<thread::JoinHandle<io::Result<()>>>,
}

impl<J: Send + 'static> Worker<J> {
    pub(crate) fn spawn(work: impl FnOnce(mpsc::Receiver<J>) -> io::Result<()> + Send + 'static) -> Self {
        let (jobs, queue) = mpsc::channel();
        Self {
            jobs,
            thread: Some(thread::spawn(move || work(queue))),
        }
    }
}

impl<J> Worker<J> {
    pub(crate) fn send(&mut self, job: J) -> io::Result<()> {
        if self.jobs.send(job).is_ok() {
            return Ok(());
        }
        // A closed queue means the worker ended early, so report why it ended.
        self.finish().and(Err(io::Error::other("the worker stopped")))
    }

    pub(crate) fn finish(&mut self) -> io::Result<()> {
        // Swapping in an unconnected sender closes the queue, which ends the worker's loop.
        self.jobs = mpsc::channel().0;
        let Some(thread) = self.thread.take() else {
            return Ok(());
        };
        // A panic message printed while the alternate screen is up is lost when the terminal is restored, so it
        // travels back as the error.
        thread.join().map_err(panicked("worker"))?
    }
}

impl<J> Drop for Worker<J> {
    fn drop(&mut self) {
        // Reached unfinished only when the dashboard returns early with an error of its own, which is the one to report.
        let _ = self.finish();
    }
}

pub(crate) fn panicked(what: &'static str) -> impl FnOnce(Box<dyn Any + Send>) -> io::Error {
    move |panic| {
        let message = panic
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied())
            .unwrap_or("no message");
        io::Error::other(format!("the {what} panicked: {message}"))
    }
}

#[cfg(test)]
#[path = "../tests/unit/worker.rs"]
mod tests;
