//! What the core pushes to the page: the topics of `GET /api/events`, and their subscribers.
//!
//! [`Events::publish`] sends one event to every subscriber of its topic, as a Server-Sent Events
//! frame (`event: <topic>\ndata: <json>\n\n`). A [`Subscription`] is one open `GET /api/events`:
//! the response's body, which ends when the page goes or the server stops.
//!
//! `input` carries every press of every stick, pad and key on the PC, so it is opt-in twice over:
//! a subscriber gets it only by naming it, and the listener that produces it ([`InputFeed`]) runs
//! only while at least one subscriber has.

use astromech_api::Recover;
use axum::body::Bytes;
use serde_json::Value;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

/// A topic the core pushes on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Topic {
    /// A page the window is asked to show (the tray, a second start): its name, such as
    /// `"settings"`.
    Route,
    /// The core's state changed: the `status` reply.
    Status,
    /// A callout's toast, as `status` lists it in `toasts`.
    Callout,
    /// A press or release of a stick, pad or key, for press-to-bind and the key tester. Only for
    /// a subscriber that names it.
    Input,
}

impl Topic {
    pub const ALL: [Topic; 4] = [Topic::Route, Topic::Status, Topic::Callout, Topic::Input];

    /// The topic's name on the wire.
    pub fn name(self) -> &'static str {
        match self {
            Topic::Route => "route",
            Topic::Status => "status",
            Topic::Callout => "callout",
            Topic::Input => "input",
        }
    }

    /// The topics a `?topics=` list names (`route,input`), or the name that is no topic.
    pub fn parse_list(csv: &str) -> Result<Vec<Topic>, String> {
        let mut topics = vec![];
        for name in csv.split(',').map(str::trim).filter(|n| !n.is_empty()) {
            let t = Topic::ALL.into_iter().find(|t| t.name() == name).ok_or_else(|| name.to_string())?;
            if !topics.contains(&t) {
                topics.push(t);
            }
        }
        Ok(topics)
    }
}

/// The listener behind the `input` topic. [`Events`] starts it when the first `input` subscriber
/// arrives and stops it when the last one goes, never both at once. Neither call may wait on a
/// thread that publishes.
pub trait InputFeed: Send + Sync {
    /// Start publishing presses on `events` ([`Topic::Input`]).
    fn start(&self, events: &Arc<Events>);
    /// Stop publishing them.
    fn stop(&self);
}

/// No listener: `input` has subscribers and no events (a test that needs none).
pub struct NoInput;

impl InputFeed for NoInput {
    fn start(&self, _: &Arc<Events>) {}
    fn stop(&self) {}
}

struct Sub {
    id: u64,
    topics: Vec<Topic>,
    tx: UnboundedSender<Bytes>,
}

#[derive(Default)]
struct Subs {
    next: u64,
    open: Vec<Sub>,
}

/// The core's pushes and who gets them.
pub struct Events {
    subs: Mutex<Subs>,
    /// How many subscribers named `input`. The feed is started and stopped under this lock, so
    /// the two are never out of order; `publish` never takes it.
    input: Mutex<usize>,
    feed: Arc<dyn InputFeed>,
}

impl Events {
    pub fn new(feed: Arc<dyn InputFeed>) -> Arc<Self> {
        Arc::new(Self { subs: Mutex::default(), input: Mutex::new(0), feed })
    }

    /// Whether anyone is subscribed to `topic`: a publisher whose payload costs something to
    /// build asks first.
    pub fn wanted(&self, topic: Topic) -> bool {
        self.subs.lock().recover().open.iter().any(|s| s.topics.contains(&topic))
    }

    /// Send `payload` to every subscriber of `topic`.
    pub fn publish(&self, topic: Topic, payload: &Value) {
        let subs = self.subs.lock().recover();
        let mut frame: Option<Bytes> = None;
        for s in subs.open.iter().filter(|s| s.topics.contains(&topic)) {
            // serde_json writes no raw newline, so the payload is one `data:` line.
            let f = frame.get_or_insert_with(|| format!("event: {}\ndata: {payload}\n\n", topic.name()).into());
            // A subscriber that has gone is removed when its `Subscription` drops.
            let _ = s.tx.send(f.clone());
        }
    }

    /// Subscribe to `topics`. The stream starts with a comment frame, so a client knows it is
    /// subscribed once the response's first bytes arrive: every event published from then on
    /// reaches it.
    pub fn subscribe(self: &Arc<Self>, topics: &[Topic]) -> Subscription {
        let (tx, rx) = unbounded_channel();
        let id = {
            let mut subs = self.subs.lock().recover();
            subs.next += 1;
            let id = subs.next;
            subs.open.push(Sub { id, topics: topics.to_vec(), tx });
            id
        };
        let input = topics.contains(&Topic::Input);
        if input {
            let mut n = self.input.lock().recover();
            *n += 1;
            if *n == 1 {
                self.feed.start(self);
            }
        }
        Subscription { rx, events: self.clone(), id, input, hello: Some(Bytes::from_static(b": subscribed\n\n")) }
    }
}

/// One subscriber's stream of frames. Dropping it (the response ended) unsubscribes, and stops
/// the input feed if it was the last `input` subscriber.
pub struct Subscription {
    rx: UnboundedReceiver<Bytes>,
    events: Arc<Events>,
    id: u64,
    input: bool,
    hello: Option<Bytes>,
}

impl Drop for Subscription {
    fn drop(&mut self) {
        self.events.subs.lock().recover().open.retain(|s| s.id != self.id);
        if self.input {
            let mut n = self.events.input.lock().recover();
            *n -= 1;
            if *n == 0 {
                self.events.feed.stop();
            }
        }
    }
}

impl futures_core::Stream for Subscription {
    type Item = Result<Bytes, std::convert::Infallible>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        if let Some(hello) = self.hello.take() {
            return Poll::Ready(Some(Ok(hello)));
        }
        self.rx.poll_recv(cx).map(|frame| frame.map(Ok))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_topic_list_names_each_topic_once_and_refuses_what_is_no_topic() {
        assert_eq!(Topic::parse_list("route, input,route,"), Ok(vec![Topic::Route, Topic::Input]));
        assert_eq!(Topic::parse_list("status,callout"), Ok(vec![Topic::Status, Topic::Callout]));
        assert_eq!(Topic::parse_list(""), Ok(vec![]));
        assert_eq!(Topic::parse_list("route,keys"), Err("keys".into()));
    }
}
