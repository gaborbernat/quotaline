use super::*;

// One job type throughout, because llvm-cov counts a generic function as covered only when one instantiation covers it.

#[test]
fn finish_returns_once_the_worker_handled_every_job() {
    let (handled, seen) = mpsc::channel();
    let mut worker = Worker::spawn(move |jobs| {
        for job in jobs {
            handled.send(job).unwrap();
        }
        Ok(())
    });
    worker.send(1).unwrap();
    worker.send(2).unwrap();
    worker.finish().unwrap();
    assert_eq!(seen.iter().collect::<Vec<u8>>(), [1, 2]);
}

#[test]
fn finish_returns_the_worker_error() {
    let mut worker = Worker::<u8>::spawn(|_| Err(io::Error::other("the feed broke")));
    assert_eq!(worker.finish().unwrap_err().to_string(), "the feed broke");
}

#[test]
fn finish_reports_a_panic_as_an_error() {
    for (payload, message) in [
        (Box::new(String::from("owned")) as Box<dyn Any + Send>, "owned"),
        (Box::new("static"), "static"),
        (Box::new(1), "no message"),
    ] {
        let mut worker = Worker::<u8>::spawn(move |_| std::panic::resume_unwind(payload));
        assert_eq!(
            worker.finish().unwrap_err().to_string(),
            format!("the worker panicked: {message}")
        );
    }
}

#[test]
fn panicked_names_what_panicked() {
    assert_eq!(
        panicked("engine")(Box::new("lost")).to_string(),
        "the engine panicked: lost"
    );
}

#[test]
fn send_after_the_worker_ended_reports_why() {
    for (outcome, message) in [
        (Err(io::Error::other("the feed broke")), "the feed broke"),
        (Ok(()), "the worker stopped"),
    ] {
        let (ended, end) = mpsc::channel();
        let mut worker = Worker::<u8>::spawn(move |jobs| {
            jobs.recv().unwrap();
            drop(jobs);
            ended.send(()).unwrap();
            outcome
        });
        worker.send(1).unwrap();
        end.recv().unwrap();
        assert_eq!(worker.send(2).unwrap_err().to_string(), message);
    }
}

#[test]
fn dropping_an_unfinished_worker_waits_for_it() {
    let (finished, done) = mpsc::channel();
    let worker = Worker::<u8>::spawn(move |jobs| {
        jobs.iter().for_each(drop);
        finished.send(()).unwrap();
        Ok(())
    });
    drop(worker);
    assert_eq!(done.try_recv(), Ok(()));
}
