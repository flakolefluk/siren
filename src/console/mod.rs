mod api_token;
mod audit;
mod incidents;
mod inspire;
mod spike;
mod spike_probe;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
}
