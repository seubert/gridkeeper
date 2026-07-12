//! Terminal input polling.
//!
//! Kept deliberately simple for now: a blocking poll with a timeout, called
//! once per frame from the main loop in [`crate::app::App::run`]. If we
//! later need background ticks (e.g. a solve timer) independent of input,
//! this is the place to grow into a channel-based event thread.

use std::time::Duration;

use anyhow::Result;
use crossterm::event::{self, Event as CEvent};

/// How long to block waiting for a terminal event before returning control
/// to the caller (which then redraws). Small enough to feel responsive,
/// large enough not to busy-loop.
const POLL_TIMEOUT: Duration = Duration::from_millis(250);

/// Poll for the next terminal event, if any arrive within the timeout.
pub fn next() -> Result<Option<CEvent>> {
    if event::poll(POLL_TIMEOUT)? {
        Ok(Some(event::read()?))
    } else {
        Ok(None)
    }
}
