//! The installed app's [`InputFeed`]: while a page listens for presses (press-to-bind, "press a
//! control to find it", the key tester), every press and release of every stick, pad and key is
//! published on [`Topic::Input`]. A subscriber to the process's one input source
//! (`astromech_input::listen::source`), which push-to-talk and the kill switch share; read-only.
//! Off Windows there is no source, so nothing is published.

use super::events::{Events, InputFeed};
use astromech_api::Recover;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// The press listener: one thread while the feed is on, which ends once it is told to stop.
#[derive(Default)]
pub struct Presses {
    /// Set to stop the running listener.
    stop: Mutex<Option<Arc<AtomicBool>>>,
}

impl InputFeed for Presses {
    fn start(&self, events: &Arc<Events>) {
        let stop = Arc::new(AtomicBool::new(false));
        if let Some(old) = self.stop.lock().recover().replace(stop.clone()) {
            old.store(true, Ordering::SeqCst);
        }
        #[cfg(windows)]
        {
            let events = events.clone();
            let spawned = std::thread::Builder::new().name("page-input".into()).spawn(move || listen(&events, &stop));
            match spawned {
                Ok(_) => crate::logging::log("page input: listening for presses (a page subscribed to them)"),
                Err(e) => crate::logging::log(&format!("page input: couldn't start the press listener: {e}")),
            }
        }
        #[cfg(not(windows))]
        let _ = (events, stop);
    }

    fn stop(&self) {
        // Not joined: the listener notices within one wait for a sample, and may be publishing.
        if let Some(stop) = self.stop.lock().recover().take() {
            stop.store(true, Ordering::SeqCst);
            #[cfg(windows)]
            crate::logging::log("page input: stopped (no page is subscribed)");
        }
    }
}

/// Publish the presses until `stop` is set.
#[cfg(windows)]
#[allow(clippy::disallowed_methods, reason = "raw-input and XInput sample timing, against the source's epoch")]
fn listen(events: &Events, stop: &AtomicBool) {
    use super::events::Topic;
    use astromech_input::listen::{source, tracker::Processor, win};
    use std::time::Duration;
    let mut p = Processor::new(astromech_input::ELITE_TITLE, None, true);
    for d in win::rawinput::list_devices() {
        p.add_device(d);
    }
    let source::Subscription { rx, epoch: start, .. } = source::subscribe();
    while !stop.load(Ordering::SeqCst) {
        let evs = match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(source::Msg::Device(d)) => {
                p.add_device(d);
                continue;
            }
            Ok(source::Msg::Sample(s)) => p.process(&s),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => p.tick(start.elapsed().as_secs_f64() * 1000.0),
            Err(_) => break,
        };
        p.events.clear();
        for e in evs {
            let device = match e.kind.as_str() {
                "key" => "Keyboard".to_string(),
                "mouse" => "Mouse".to_string(),
                "xinput" => "GamePad".to_string(),
                _ => e.elite_id.clone().unwrap_or_default(),
            };
            let Some(key) = e.elite_name.clone() else { continue };
            if e.kind != "axis" && e.down != Some(true) && e.down != Some(false) {
                continue;
            }
            events.publish(
                Topic::Input,
                &serde_json::json!({
                    "device": device,
                    "key": key,
                    "kind": e.kind,
                    "down": e.down,
                    "device_name": e.device,
                    "t_ms": e.t_ms,
                }),
            );
        }
    }
    // Dropping the receiver unsubscribes: the source forgets a subscriber whose send fails.
}
