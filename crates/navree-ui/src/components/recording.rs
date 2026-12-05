//! Recording: a call's recording as a row of its own, a tonal play button, a track that fills
//! as it plays and the time, over a hidden `<audio>`. A small runtime module plays and pauses
//! it; with no script the browser's own player shows instead.

use super::{icon, root_methods};
use crate::html::Href;
use crate::icons;
use crate::node::{Element, Node, Uses, el, into_node};

/// A recording to play in place: a play button, a track and "0:00 / 6:12". The `<audio>` is
/// in the page with `preload="none"`, so nothing is fetched until it is played. The runtime's
/// activity module plays and pauses it from the button, fills the track and counts the time;
/// with no script the native `<audio controls>` shows in the row's place.
///
/// Audio is a load the page policy ([`PAGE_CSP`](crate::PAGE_CSP)) refuses until the app allows
/// where it comes from: an app that shows recordings lists their origin, `'self'` for its own,
/// in `ui.policy.allow.app.media_src`. Until then the browser plays nothing and reports the
/// refusal.
///
/// ```
/// use navree_ui::{Recording, render};
///
/// let html = render(&Recording::new("/calls/41/recording.mp3", "6:12", "Play recording").into());
/// assert!(html.contains(r#"<audio data-slot="recording-audio" src="/calls/41/recording.mp3" preload="none" controls></audio>"#));
/// assert!(html.contains(r#"aria-label="Play recording""#));
/// assert!(html.contains(r#"<span data-slot="recording-at">0:00</span> / 6:12"#));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct Recording {
    el: Element,
    src: Href,
    duration: String,
    play_label: String,
}

impl Recording {
    /// The recording at `src`, `duration` long as people read it ("6:12", "1:02:45"), with
    /// `play_label` naming its play button.
    pub fn new(
        src: impl Into<Href>,
        duration: impl Into<String>,
        play_label: impl Into<String>,
    ) -> Self {
        Self {
            el: el("div").slot("recording").uses(Uses::ACTIVITY),
            src: src.into(),
            duration: duration.into(),
            play_label: play_label.into(),
        }
    }

    fn into_node(self) -> Node {
        let seconds = seconds_of(&self.duration);
        let audio = el("audio")
            .slot("recording-audio")
            .attr("src", self.src)
            .attr("preload", "none")
            .flag("controls", true);
        let play = el("button")
            .slot("recording-play")
            .attr("type", "button")
            .attr("aria-label", self.play_label)
            .attr("aria-pressed", "false")
            .attr("data-ui-keep-attrs", "aria-pressed")
            .children((icon(icons::PLAY), icon(icons::PAUSE)));
        // The track says nothing a reader needs: the time beside it says it in words.
        let track = el("span")
            .slot("recording-track")
            .attr("aria-hidden", "true")
            .attr_opt("data-seconds", seconds)
            .child(el("span").slot("recording-fill"));
        let time = el("span").slot("recording-time").children((
            el("span").slot("recording-at").child("0:00"),
            " / ",
            self.duration,
        ));
        self.el
            .children((
                el("span").flag("data-noscript-only", true).child(audio),
                el("span")
                    .flag("data-script-only", true)
                    .children((play, track, time)),
            ))
            .into()
    }
}

/// The seconds in a duration written "m:ss" or "h:mm:ss", or `None` for anything else.
fn seconds_of(duration: &str) -> Option<i64> {
    let mut total: i64 = 0;
    let mut parts = 0;
    for part in duration.trim().split(':') {
        let digits = part.bytes().all(|b| b.is_ascii_digit());
        if part.is_empty() || !digits || (parts > 0 && part.len() > 2) {
            return None;
        }
        total = total.checked_mul(60)?.checked_add(part.parse().ok()?)?;
        parts += 1;
    }
    (2..=3).contains(&parts).then_some(total)
}

root_methods!(Recording);
into_node!(Recording);

#[cfg(test)]
mod tests {
    use super::seconds_of;

    #[test]
    fn a_duration_reads_as_seconds_and_anything_else_as_none() {
        assert_eq!(seconds_of("6:12"), Some(372));
        assert_eq!(seconds_of("1:02:45"), Some(3765));
        assert_eq!(seconds_of("0:07"), Some(7));
        assert_eq!(seconds_of("6 min"), None);
        assert_eq!(seconds_of("12"), None);
        assert_eq!(seconds_of("1:2:3:4"), None);
        assert_eq!(seconds_of("1::2"), None);
        assert_eq!(seconds_of("1:234"), None);
    }
}
