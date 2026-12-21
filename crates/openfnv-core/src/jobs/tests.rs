use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use super::*;

/// Polls one job response with a short deadline so tests never hang.
fn wait_response<K, T, E>(service: &mut JobService<K, u32, T, E>) -> JobResponse<K, T, E>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Send + 'static,
    E: fmt::Display + Send + Sync + 'static,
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

    let policy = JobPolicy::builder()
        .response_capacity(2)
        .max_retries(0)
        .build();
    let mut service = JobService::<u32, u32, u32, &'static str>::builder()
        .thread_name("test-latest")
        .policy(policy)
        .worker(move |request, cancel| {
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
        })
        .build()
        .expect("service");

    assert_eq!(service.submit(1, 1), 1);
    started_rx.recv().expect("first job started");
    assert_eq!(service.status().phase, JobPhase::Running);

    assert_eq!(service.submit(2, 2), 2);
    assert_eq!(service.submit(3, 3), 3);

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

    let mut service = JobService::<u32, u32, u32, &'static str>::builder()
        .thread_name("test-retry")
        .worker(move |request, _| {
            let attempt = worker_attempts.fetch_add(1, Ordering::SeqCst);

            if attempt < 1 {
                return JobOutcome::Failed { error: "transient" };
            }

            JobOutcome::Completed {
                value: *request + 1,
            }
        })
        .build()
        .expect("service");

    assert_eq!(service.submit(1, 9), 1);

    let response = wait_response(&mut service);

    assert_eq!(response.result, Ok(10));
    assert_eq!(attempts.load(Ordering::SeqCst), 2);
    assert_eq!(service.status().retries(), 1);
    assert_eq!(service.status().last_error.as_deref(), Some("transient"));
    assert_eq!(service.status().phase, JobPhase::Ready);
}

#[test]
fn exhausted_retries_return_the_typed_error_and_failed_status() {
    let policy = JobPolicy::builder()
        .response_capacity(1)
        .max_retries(0)
        .build();
    let mut service = JobService::<u32, u32, u32, &'static str>::builder()
        .thread_name("test-failure")
        .policy(policy)
        .worker(|_, _| JobOutcome::Failed { error: "broken" })
        .build()
        .expect("service");

    assert_eq!(service.submit(4, 1), 1);

    let response = wait_response(&mut service);

    assert_eq!(response.result, Err("broken"));
    assert_eq!(service.status().phase, JobPhase::Failed);
    assert_eq!(service.status().last_error.as_deref(), Some("broken"));
    assert_eq!(service.submit(4, 1), 2, "failed key may be submitted again");
}

#[test]
fn job_policy_defaults_and_overrides_are_owned_by_policy() {
    let default = JobPolicy::default();
    let custom = JobPolicy::builder()
        .response_capacity(2)
        .max_retries(3)
        .build();

    assert_eq!(default.response_capacity(), 4);
    assert_eq!(default.max_retries(), 1);
    assert_eq!(custom.response_capacity(), 2);
    assert_eq!(custom.max_retries(), 3);
}

#[test]
fn keyed_service_builder_accepts_defaults_and_a_policy_override() {
    let mut default = KeyedService::<u32, &'static str>::builder()
        .thread_name("test-keyed-default")
        .worker(|key, _| JobOutcome::Completed {
            value: key.radius() as u32,
        })
        .build()
        .expect("keyed service");
    let cell = crate::FormId::from_raw(0x100);
    default.request(cell, 2);

    let deadline = std::time::Instant::now() + Duration::from_secs(2);

    loop {
        if let Some(response) = default.poll() {
            assert_eq!(response.into_result(), Ok(2));

            break;
        }

        assert!(std::time::Instant::now() < deadline, "keyed job timed out");
        std::thread::sleep(Duration::from_millis(1));
    }

    let policy = JobPolicy::builder().max_retries(2).build();
    let custom = KeyedService::<u32, &'static str>::builder()
        .thread_name("test-keyed-custom")
        .policy(policy)
        .worker(|_, _| JobOutcome::Completed { value: 1 })
        .build();

    assert!(custom.is_ok());
}

#[test]
fn dropping_a_service_cancels_and_joins_its_worker() {
    let stopped = Arc::new(AtomicU32::new(0));
    let worker_stopped = Arc::clone(&stopped);
    let (started_tx, started_rx) = mpsc::sync_channel(1);

    let mut service = JobService::<u32, u32, u32, &'static str>::builder()
        .thread_name("test-drop-join")
        .worker(move |_request, cancel| {
            let _ = started_tx.send(());

            while !cancel.is_cancelled() {
                std::thread::yield_now();
            }

            worker_stopped.store(1, Ordering::SeqCst);

            JobOutcome::Cancelled
        })
        .build()
        .expect("service");

    let _generation = service.submit(1, 1);
    started_rx.recv().expect("worker started");
    drop(service);

    assert_eq!(stopped.load(Ordering::SeqCst), 1);
}
