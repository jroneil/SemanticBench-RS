//! Observable startup progress for long directory-index operations.
use std::{
    sync::{Arc, Mutex},
    time::Instant,
};

#[derive(Clone)]
pub struct StartupProgress {
    state: Option<Arc<Mutex<State>>>,
}

struct State {
    session_started: Instant,
    stage: String,
    stage_started: Instant,
    last_percent: usize,
    last_emit: Instant,
}

impl StartupProgress {
    pub fn console() -> Self {
        Self {
            state: Some(Arc::new(Mutex::new(State {
                session_started: Instant::now(),
                stage: String::new(),
                stage_started: Instant::now(),
                last_percent: 0,
                last_emit: Instant::now(),
            }))),
        }
    }

    pub fn silent() -> Self {
        Self { state: None }
    }

    pub fn is_enabled(&self) -> bool {
        self.state.is_some()
    }

    pub fn stage(&self, label: &str) {
        let Some(state) = &self.state else {
            return;
        };
        let Ok(mut state) = state.lock() else {
            return;
        };
        state.stage = label.to_owned();
        state.stage_started = Instant::now();
        state.last_percent = 0;
        state.last_emit = Instant::now();
        let elapsed = state.session_started.elapsed().as_secs_f64();
        eprintln!("[startup {elapsed:.1}s] {label}");
    }

    pub fn update(
        &self,
        label: &str,
        completed: usize,
        total: usize,
        extra: Option<(&str, usize)>,
    ) {
        let Some(state) = &self.state else {
            return;
        };
        if total == 0 {
            return;
        }
        let Ok(mut state) = state.lock() else {
            return;
        };
        let percent = (completed.min(total) * 100) / total;
        let stage_elapsed = state.stage_started.elapsed().as_secs_f64();
        let session_elapsed = state.session_started.elapsed().as_secs_f64();
        let should_emit = percent == 100
            || percent >= state.last_percent.saturating_add(10)
            || (percent > state.last_percent && state.last_emit.elapsed().as_secs_f64() >= 2.0);
        if !should_emit {
            return;
        }
        state.last_percent = percent;
        state.last_emit = Instant::now();
        let extra = match extra {
            Some((name, value)) => format!("; {name} {value}"),
            None => String::new(),
        };
        eprintln!(
            "[startup {session_elapsed:.1}s] {label}: {completed}/{total} ({percent}%){extra}; {stage_elapsed:.1}s in stage"
        );
    }
}
