//! Adaptive event-driven loop (not a game loop)

use std::time::Duration;
use crossterm::event::{self, Event, KeyCode};

pub enum DriftEvent {
    Input(KeyCode),
    AgentToken(String),
    Resize(u16, u16),
    Tick,
}

/// Poll for events with adaptive timing
pub fn poll_event(timeout: Duration) -> Option<DriftEvent> {
    if event::poll(timeout).ok()? {
        match event::read().ok()? {
            Event::Key(key) => Some(DriftEvent::Input(key.code)),
            Event::Resize(w, h) => Some(DriftEvent::Resize(w, h)),
            _ => None,
        }
    } else {
        Some(DriftEvent::Tick)
    }
}
