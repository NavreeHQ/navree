//! A recording: the hidden audio with the toolkit's controls, the browser's player with no
//! script, the module and sheet a page links, and the sheet's theme parameters.

use http::{HeaderMap, StatusCode};
use navree_ui::{Recording, Uses, View, assets, render};

fn sheet() -> String {
    std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("styles/extra/recording.css"),
    )
    .unwrap()
    .replace("\r\n", "\n")
}

#[test]
fn a_recording_draws_the_play_button_track_and_time_over_a_lazy_audio() {
    let html = render(&Recording::new("/calls/41/recording.mp3", "6:12", "Play recording").into());
    assert!(
        html.starts_with(concat!(
            r#"<div data-slot="recording">"#,
            r#"<span data-noscript-only><audio data-slot="recording-audio" src="/calls/41/recording.mp3" preload="none" controls></audio></span>"#,
            r#"<span data-script-only>"#,
            r#"<button data-slot="recording-play" type="button" aria-label="Play recording" aria-pressed="false" data-ui-keep-attrs="aria-pressed"><svg"#,
        )),
        "{html}"
    );
    // A play and a pause icon, the CSS showing one by the pressed state.
    assert_eq!(
        html.matches(r#"<svg data-slot="icon""#).count(),
        2,
        "{html}"
    );
    assert!(
        html.contains(r#"<span data-slot="recording-track" aria-hidden="true" data-seconds="372"><span data-slot="recording-fill"></span></span>"#),
        "{html}"
    );
    assert!(
        html.ends_with(r#"<span data-slot="recording-time"><span data-slot="recording-at">0:00</span> / 6:12</span></span></div>"#),
        "{html}"
    );
}

#[test]
fn a_duration_that_is_not_minutes_and_seconds_writes_no_seconds_and_a_bad_url_goes_nowhere() {
    let html = render(&Recording::new("javascript:alert(1)", "about 6 min", "Play <it>").into());
    assert!(!html.contains("data-seconds"), "{html}");
    assert!(html.contains(r##"src="#""##), "{html}");
    assert!(html.contains(r#"aria-label="Play &lt;it&gt;""#), "{html}");
    assert!(html.contains("0:00</span> / about 6 min"), "{html}");
}

#[test]
fn a_page_with_a_recording_links_the_activity_module_and_its_sheet() {
    let page = View::new("Call").body(Recording::new("/calls/1.mp3", "1:02:45", "Play"));
    assert!(page.uses().has(Uses::ACTIVITY));
    let html = page.to_html();
    let scripts: Vec<&str> = assets::scripts(Uses::ACTIVITY).collect();
    assert_eq!(scripts.len(), 1);
    assert!(
        scripts[0].starts_with("/_navree/ui/activity-"),
        "{}",
        scripts[0]
    );
    assert!(html.contains(scripts[0]), "{html}");
    let sheets: Vec<&str> = assets::stylesheets(Uses::ACTIVITY).collect();
    assert_eq!(sheets.len(), 1);
    assert!(
        sheets[0].starts_with("/_navree/ui/activity-styles-"),
        "{}",
        sheets[0]
    );
    assert!(html.contains(sheets[0]), "{html}");
    for url in [scripts[0], sheets[0]] {
        let file = url.strip_prefix("/_navree/ui/").unwrap();
        assert_eq!(
            assets::respond(file, &HeaderMap::new()).status(),
            StatusCode::OK
        );
    }
    assert!(html.contains(r#"data-seconds="3765""#), "{html}");
}

#[test]
fn the_sheet_reads_its_colours_sizes_and_corner_from_the_theme() {
    let css = sheet();
    for needle in [
        "--activity-inset,var(--ink-2)",
        "--radius-activity-inset,var(--radius)",
        "--activity-inset-x,10px",
        "--activity-play,color-mix(in oklab,var(--accent) 14%,transparent)",
        "--activity-play-fg,var(--accent-text)",
        "--activity-track,var(--line-2)",
        "--activity-track-fill,var(--accent)",
        "--activity-track-h,4px",
        "--activity-time,var(--fg-3)",
        "--text-activity-time-size,12px",
        "--control-sm,1.75rem",
    ] {
        assert!(css.contains(needle), "missing `{needle}` in recording.css");
    }
}
