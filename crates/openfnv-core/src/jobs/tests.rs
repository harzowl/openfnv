use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use super::*;

/// Polls one job response with a short deadline so tests never hang.
fn wait_response<K, T, E>(service: &mut JobService<K, u32, T, E>) -> JobResponse<K, T, E>
where
    K: Clone + PartialEq + Send + 'static,
    T: Send + 'static,
    E: fmt::Display + Send + 'static,
{
    let deadline = std::time::Instant::now() + Duration::from_secs(2);

    loop {
        if let Some(response) = service.poll() {
            return response;
        }

        assert!(std::time::Instant::now() < deadline, "job timed out");
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn newer_request_cancels_running_and_overwrites_pending_work() {
    let (started_tx, started_rx) = mpsc::sync_channel(1);

    let mut service = JobService::<u32, u32, u32, &'static str>::new(
        "test-latest",
        2,
        0,
        move |request, cancel| {
            if *request == 1 {
                let _ = started_tx.send(());

                while !cancel.is_cancelled() {
                    std::thread::yield_now();
                }

                return JobOutcome::Cancelled;
            }

            JobOutcome::Completed {
                value: *request * 10,
            }
        },
    )
    .expect("service");

    assert!(service.submit(1, 1));
    started_rx.recv().expect("first job started");
    assert_eq!(service.status().phase, JobPhase::Running);

    assert!(service.submit(2, 2));
    assert!(service.submit(3, 3));

    let response = wait_response(&mut service);
    assert_eq!(response.key, 3);
    assert_eq!(response.generation, 3);
    assert_eq!(response.result, Ok(30));
    assert_eq!(service.status().phase, JobPhase::Ready);
}

#[test]
fn failed_jobs_retry_until_the_limit_and_report_status() {
    let attempts = Arc::new(AtomicU32::new(0));
    let worker_attempts = Arc::clone(&attempts);

    let mut service =
        JobService::<u32, u32, u32, &'static str>::new("test-retry", 2, 1, move |request, _| {
            let attempt = worker_attempts.fetch_add(1, Ordering::SeqCst);

            if attempt < 1 {
                return JobOutcome::Failed { error: "transient" };
            }

            JobOutcome::Completed {
                value: *request + 1,
            }
        })
        .expect("service");

    assert!(service.submit(1, 9));

    let response = wait_response(&mut service);

    assert_eq!(response.result, Ok(10));
    assert_eq!(attempts.load(Ordering::SeqCst), 2);
    assert_eq!(service.status().retries, 1);
    assert_eq!(service.status().last_error.as_deref(), Some("transient"));
    assert_eq!(service.status().phase, JobPhase::Ready);
}

#[test]
fn exhausted_retries_return_the_typed_error_and_failed_status() {
    let mut service =
        JobService::<u32, u32, u32, &'static str>::new("test-failure", 1, 0, |_, _| {
            JobOutcome::Failed { error: "broken" }
        })
        .expect("service");

    assert!(service.submit(4, 1));

    let response = wait_response(&mut service);

    assert_eq!(response.result, Err("broken"));
    assert_eq!(service.status().phase, JobPhase::Failed);
    assert_eq!(service.status().last_error.as_deref(), Some("broken"));
    assert!(service.submit(4, 1), "failed key may be submitted again");
}
