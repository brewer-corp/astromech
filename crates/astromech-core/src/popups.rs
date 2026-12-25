//! The in-flight corner popup: a small card over the game for what Elite's HUD doesn't show
//! (mission astromech-p6lu, `design.md §2`). The core decides which cards exist and for how
//! long; the UI only draws one ([`Ui::show_callout`], which the installed app sends to the GPUI
//! helper and a world records).
//!
//! Two things make a card ([`CalloutCard`]):
//!
//! - **A route arrival**: [`crate::route::Desk`] makes one on a live arrival while following a
//!   route that was not plotted in the galaxy map.
//! - **A callout on the allowlist** ([`NOTICES`]): [`crate::callouts::router`] turns the
//!   reactions of those rules into one [`CalloutCard::Notice`] ([`notice`]).
//!
//! [`Popups`] shows one card at a time. A newer card replaces the one showing, except that a
//! notice waits out a route card: an arrival fires both at once, and the route card is the one
//! to act on (the briefing is spoken anyway). A card hides [`SHOWN_FOR`] after it was shown,
//! measured on the core's clock, so a world moves the timer with `advance`.
//!
//! `[popups] corner = false` in `astromech.toml` (Settings → Callouts → In-flight corner
//! popups) turns the cards off.

use crate::app::Ui;
use crate::logging::log;
use astromech_announce::Reaction;
use astromech_api::Recover;
pub use astromech_hud::protocol::{CalloutCard, CalloutCategory};
use astromech_proto::Clock;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// How long a card stays up.
pub const SHOWN_FOR: Duration = Duration::from_secs(6);

/// The callouts that show as a corner card, by rule id, each with the category the card prints.
/// Only what the game's HUD doesn't show: the arrival briefing (a shopping-list hit), known
/// biology and a planet worth mapping, a prospector hit, where the docking pad is, and the
/// material notices. Never heat, shields, hull or an interdiction: the HUD shows those, and a
/// card over the game in a fight is in the way.
pub const NOTICES: &[(&str, CalloutCategory)] = &[
    ("arrival", CalloutCategory::Arrival),
    ("biology", CalloutCategory::Exploration),
    ("discovery", CalloutCategory::Exploration),
    ("prospector", CalloutCategory::Mining),
    ("docking", CalloutCategory::Docking),
    ("hge", CalloutCategory::Materials),
    ("materials_cap", CalloutCategory::Materials),
];

/// The category of `rule`'s card, if its callouts show as one.
pub fn notice_category(rule: &str) -> Option<CalloutCategory> {
    NOTICES.iter().find(|(id, _)| *id == rule).map(|(_, c)| *c)
}

/// The card for the reactions delivered together: the lines of the rules on the allowlist, in
/// order, under the first one's category. One card, because a second would replace the first
/// before anyone read it. None when no reaction is on the allowlist.
pub fn notice(reactions: &[Reaction]) -> Option<CalloutCard> {
    let mut listed = reactions.iter().filter_map(|r| notice_category(r.rule).map(|c| (c, r.text.as_str())));
    let (category, first) = listed.next()?;
    let text = listed.fold(first.to_string(), |text, (_, more)| text + " " + more);
    Some(CalloutCard::Notice { category, text })
}

/// Where the route follower and the callout router send a card. True when the card was shown.
pub type CardSink = Arc<dyn Fn(CalloutCard) -> bool + Send + Sync>;

/// The card showing.
struct Showing {
    route: bool,
    since: Instant,
}

struct State {
    enabled: bool,
    showing: Option<Showing>,
    stop: bool,
}

struct Shared {
    ui: Arc<dyn Ui>,
    clock: Arc<dyn Clock>,
    /// Held across every call to `ui`, so a hide the timer decided on can't land after a newer
    /// card's show.
    state: Arc<Mutex<State>>,
    changed: Arc<Condvar>,
}

/// The corner popup's one card: what shows, and when it hides.
pub struct Popups {
    shared: Arc<Shared>,
    timer: Mutex<Option<std::thread::JoinHandle<()>>>,
}

impl Popups {
    /// Cards go to `ui` and are timed on `clock`. Nothing hides a card until [`Popups::start`].
    pub fn new(ui: Arc<dyn Ui>, clock: Arc<dyn Clock>, enabled: bool) -> Self {
        let state = State { enabled, showing: None, stop: false };
        let shared = Shared { ui, clock, state: Arc::new(Mutex::new(state)), changed: Arc::default() };
        Self { shared: Arc::new(shared), timer: Mutex::new(None) }
    }

    /// Start the thread that hides a card [`SHOWN_FOR`] after it was shown. It is registered
    /// with the clock and waits on it; dropping this stops it.
    pub fn start(&self) -> std::io::Result<()> {
        let s = self.shared.clone();
        let thread = self.shared.clock.spawn(std::thread::Builder::new().name("popups".into()), move || s.run())?;
        *self.timer.lock().recover() = Some(thread);
        Ok(())
    }

    /// Show `card`, replacing the one showing. False when it was not shown: the cards are
    /// turned off, this UI has no corner popup, or `card` is a notice and a route card is
    /// still up.
    pub fn show(&self, card: CalloutCard) -> bool {
        let s = &self.shared;
        let route = matches!(card, CalloutCard::RouteArrival { .. });
        {
            let mut st = s.state.lock().recover();
            if !st.enabled {
                return false;
            }
            if !route && st.showing.as_ref().is_some_and(|c| c.route) {
                log("corner popup: a notice waits out the route card and is not shown");
                return false;
            }
            if !s.ui.show_callout(&card) {
                return false;
            }
            st.showing = Some(Showing { route, since: s.clock.now() });
        }
        s.clock.notify_all(&s.state, &s.changed);
        true
    }

    /// Turn the cards on or off (`[popups] corner`). Off also hides the card showing.
    pub fn set_enabled(&self, enabled: bool) {
        let s = &self.shared;
        {
            let mut st = s.state.lock().recover();
            st.enabled = enabled;
            if !enabled && st.showing.take().is_some() {
                s.ui.hide_callout();
            }
        }
        s.clock.notify_all(&s.state, &s.changed);
    }

    /// [`Popups::show`] as the sink the route follower and the callout router take.
    pub fn sink(self: &Arc<Self>) -> CardSink {
        let me = Arc::downgrade(self);
        Arc::new(move |card| me.upgrade().is_some_and(|p| p.show(card)))
    }
}

impl Shared {
    fn run(&self) {
        let mut st = self.state.lock().recover();
        while !st.stop {
            let Some(since) = st.showing.as_ref().map(|c| c.since) else {
                st = self.clock.wait(&self.state, &self.changed, st);
                continue;
            };
            let now = self.clock.now();
            let left = SHOWN_FOR.saturating_sub(now.saturating_duration_since(since));
            if left.is_zero() {
                st.showing = None;
                self.ui.hide_callout();
            } else {
                st = self.clock.wait_timeout_from(&self.state, &self.changed, st, now, left).0;
            }
        }
    }
}

impl Drop for Popups {
    fn drop(&mut self) {
        self.shared.state.lock().recover().stop = true;
        self.shared.clock.notify_all(&self.shared.state, &self.shared.changed);
        if let Some(t) = self.timer.lock().recover().take() {
            let _ = t.join();
        }
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;
    use crate::app::{UiState, WindowState};

    /// A UI that records what the corner popup was asked to do: each card shown, and `None`
    /// for a hide.
    #[derive(Default)]
    pub(crate) struct CardUi {
        pub(crate) calls: Mutex<Vec<Option<CalloutCard>>>,
    }

    impl CardUi {
        pub(crate) fn take(&self) -> Vec<Option<CalloutCard>> {
            std::mem::take(&mut self.calls.lock().recover())
        }
    }

    impl Ui for CardUi {
        fn refresh(&self) {}
        fn open_window(&self, _route: Option<&str>) -> Result<(), String> {
            Ok(())
        }
        fn window_open(&self) -> bool {
            false
        }
        fn state(&self) -> UiState {
            UiState { window: WindowState::Closed, tray: false, page: None, window_pid: None }
        }
        fn quit(&self) {}
        fn show_callout(&self, card: &CalloutCard) -> bool {
            self.calls.lock().recover().push(Some(card.clone()));
            true
        }
        fn hide_callout(&self) {
            self.calls.lock().recover().push(None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::CardUi;
    use super::*;
    use astromech_announce::{Channels, Priority};
    use astromech_proto::ManualClock;

    fn route_card(next: &str) -> CalloutCard {
        CalloutCard::RouteArrival {
            stop_index: 2,
            total_stops: 3,
            remaining_jumps: None,
            next_system: next.into(),
            scoopable: None,
            neutron: false,
            refuel: false,
            off_route: false,
            copied: true,
            leg_ly: None,
        }
    }

    fn mining(text: &str) -> CalloutCard {
        CalloutCard::Notice { category: CalloutCategory::Mining, text: text.into() }
    }

    fn started() -> (Arc<ManualClock>, Arc<CardUi>, Popups) {
        let clock = Arc::new(ManualClock::at_unix(1_700_000_000));
        let ui = Arc::new(CardUi::default());
        let popups = Popups::new(ui.clone(), clock.clone(), true);
        popups.start().unwrap();
        (clock, ui, popups)
    }

    #[test]
    fn a_card_hides_six_seconds_after_it_was_shown() {
        let (clock, ui, popups) = started();
        assert!(popups.show(mining("Platinum 34%.")));
        clock.advance(SHOWN_FOR - Duration::from_millis(1));
        assert_eq!(ui.take(), [Some(mining("Platinum 34%."))], "still up just before six seconds");
        clock.advance(Duration::from_millis(1));
        assert_eq!(ui.take(), [None]);
        // Nothing more happens with no card up.
        clock.advance(SHOWN_FOR * 3);
        assert!(ui.take().is_empty());
    }

    #[test]
    fn a_newer_card_replaces_the_one_showing_and_restarts_the_six_seconds() {
        let (clock, ui, popups) = started();
        assert!(popups.show(mining("Platinum 34%.")));
        clock.advance(Duration::from_secs(4));
        assert!(popups.show(mining("Painite 41%.")));
        // The first card's six seconds end here; the second is still up.
        clock.advance(Duration::from_secs(2));
        assert_eq!(ui.take(), [Some(mining("Platinum 34%.")), Some(mining("Painite 41%."))]);
        clock.advance(Duration::from_secs(4));
        assert_eq!(ui.take(), [None], "one hide, six seconds after the second card");
    }

    #[test]
    fn a_notice_waits_out_a_route_card_and_a_route_card_replaces_anything() {
        let (clock, ui, popups) = started();
        assert!(popups.show(route_card("Deciat")));
        assert!(!popups.show(mining("Platinum 34%.")), "the route card holds its six seconds");
        assert!(popups.show(route_card("Sol")));
        clock.advance(SHOWN_FOR);
        assert_eq!(ui.take(), [Some(route_card("Deciat")), Some(route_card("Sol")), None]);
        assert!(popups.show(mining("Platinum 34%.")), "shown once the route card is gone");
        assert!(popups.show(route_card("Achenar")), "a route card replaces a notice");
        assert_eq!(ui.take(), [Some(mining("Platinum 34%.")), Some(route_card("Achenar"))]);
    }

    #[test]
    fn turned_off_shows_nothing_and_hides_the_card_showing() {
        let (clock, ui, popups) = started();
        assert!(popups.show(mining("Platinum 34%.")));
        popups.set_enabled(false);
        assert_eq!(ui.take(), [Some(mining("Platinum 34%.")), None]);
        assert!(!popups.show(route_card("Deciat")));
        assert!(!popups.show(mining("Painite 41%.")));
        clock.advance(SHOWN_FOR);
        assert!(ui.take().is_empty(), "nothing shown, and no second hide");
        popups.set_enabled(true);
        assert!(popups.show(mining("Painite 41%.")));
        assert_eq!(ui.take(), [Some(mining("Painite 41%."))]);
    }

    #[test]
    fn a_ui_with_no_corner_popup_shows_nothing() {
        let clock: Arc<dyn Clock> = Arc::new(ManualClock::at_unix(1_700_000_000));
        let popups = Popups::new(Arc::new(crate::app::Headless::default()), clock, true);
        assert!(!popups.show(mining("Platinum 34%.")));
    }

    fn reaction(rule: &'static str, text: &str) -> Reaction {
        let at = ManualClock::at_unix(0).now();
        Reaction { rule, text: text.into(), priority: Priority::Normal, channels: Channels::SPEECH, at }
    }

    #[test]
    fn only_the_allowlisted_callouts_make_a_card() {
        // Every id on the allowlist is a rule the engine has, so a renamed rule can't drop off
        // it unseen.
        let rules: Vec<&str> = astromech_announce::catalog().iter().map(|i| i.id).collect();
        for (id, _) in NOTICES {
            assert!(rules.contains(id), "{id} is not a callout rule");
        }
        let card = |rule| notice(&[reaction(rule, "Line.")]);
        let line = |category| Some(CalloutCard::Notice { category, text: "Line.".into() });
        assert_eq!(card("arrival"), line(CalloutCategory::Arrival));
        assert_eq!(card("biology"), line(CalloutCategory::Exploration));
        assert_eq!(card("discovery"), line(CalloutCategory::Exploration));
        assert_eq!(card("prospector"), line(CalloutCategory::Mining));
        assert_eq!(card("docking"), line(CalloutCategory::Docking));
        assert_eq!(card("hge"), line(CalloutCategory::Materials));
        assert_eq!(card("materials_cap"), line(CalloutCategory::Materials));
        // What the HUD shows, and the rest of the catalogue, makes none.
        for rule in rules.iter().filter(|r| notice_category(r).is_none()) {
            assert_eq!(card(rule), None, "{rule}");
        }
        for rule in ["heat", "shields", "hull", "interdiction", "scan", "fuel_range", "route_follow"] {
            assert_eq!(card(rule), None, "{rule}");
        }
    }

    #[test]
    fn the_callouts_delivered_together_share_one_card() {
        let together = [
            reaction("route_follow", "Next waypoint. Deciat."),
            reaction("biology", "Known biology on 3 bodies."),
            reaction("scoopable", "Next scoopable star in 2 jumps."),
            reaction("arrival", "Boom here. Proto Heat Radiators."),
        ];
        assert_eq!(
            notice(&together),
            Some(CalloutCard::Notice {
                category: CalloutCategory::Exploration,
                text: "Known biology on 3 bodies. Boom here. Proto Heat Radiators.".into(),
            })
        );
    }
}
