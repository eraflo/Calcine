//! Following a job (a download, installing GenieX) in the terminal: a line
//! per phase and per quarter of the download, until it ends.

use calcine_core::Services;
use calcine_core::jobs::{JobId, JobPhase, JobState};
use tokio::sync::broadcast::Receiver;
use tokio::sync::broadcast::error::RecvError;

/// Wait for job `id` to end, printing its progress. `updates` must have been
/// subscribed before the job started, so no update is missed.
pub(super) async fn follow(
    services: &Services,
    mut updates: Receiver<calcine_core::jobs::Job>,
    id: JobId,
) -> Result<(), String> {
    let mut shown = (None, 0);
    loop {
        let job = match updates.recv().await {
            Ok(job) if job.id == id => job,
            Ok(_) => continue,
            Err(RecvError::Lagged(_)) => match services.jobs.get(id) {
                Some(job) => job,
                None => continue,
            },
            Err(RecvError::Closed) => return Err("it stopped".into()),
        };
        match job.state {
            JobState::Running => {}
            JobState::Succeeded => return Ok(()),
            JobState::Cancelled => return Err("it was cancelled".into()),
            JobState::Failed { message } => return Err(message),
        }
        let Some(progress) = job.progress else {
            continue;
        };
        let quarter = progress
            .total_bytes
            .filter(|total| *total > 0)
            .map_or(0, |total| progress.done_bytes * 4 / total);
        if (progress.phase, quarter) == shown {
            continue;
        }
        shown = (progress.phase, quarter);
        match progress.phase {
            Some(JobPhase::Verifying) => println!("  checking"),
            Some(JobPhase::Installing) => println!("  installing"),
            Some(JobPhase::Downloading) | None if progress.total_bytes.is_some() => {
                println!("  downloading {}%", quarter * 25);
            }
            _ => {}
        }
    }
}
