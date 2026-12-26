//! Preferences › HGE: what HGE does differently from the Legacy
//! Viewer, and for each redrawn element the way back to the Legacy look.
//! The entry of the sidebar carries the hge gradient, the one exception
//! to the theme here (docs/BRANDING.md); the settings keep the rows of the
//! other pages.

use super::super::cx::{Cx, F, field};
use crate::build::MoveHologram;
use crate::settings::{ChatStyle, DestinationsStyle, NotificationsStyle, PhotoWindowStyle, Settings, WorldMapStyle};
use crate::theme::Palette;
use crate::world::beams::Style as BeamStyle;
use crate::world::lookat::{Aim, Style};
use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Color32, FontId, Pos2, Rect, Sense, Shape, Vec2};

/// The two looks a redrawn element can take.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    Hge,
    Legacy,
}

/// Every choice of the page set to one look;
/// the avatar plates' own settings and the filing of received items are
/// left as they are, and so is a gaze on the point under the cursor: the
/// HGE look does not choose to show others what the cursor is over.
/// Nor does it turn on the Instant movement, HGE's water or the colored
/// sky ambient, still experimental: only their own rows do; the Legacy look
/// turns them off.
pub fn set_all(s: &mut Settings, look: Look) {
    s.choose(|s| write_all(s, look));
}

fn write_all(s: &mut Settings, look: Look) {
    let hge = look == Look::Hge;
    s.chat_style = if hge { ChatStyle::Hge } else { ChatStyle::Legacy };
    s.classic_name_tags = !hge;
    s.lookat.style = if hge { Style::Hge } else { Style::Legacy };
    s.beams.style = if hge { BeamStyle::Hge } else { BeamStyle::Legacy };
    if !hge {
        s.lookat.aim = Aim::Direction;
    }
    s.notifications_style = if hge {
        NotificationsStyle::Hge
    } else {
        NotificationsStyle::Legacy
    };
    s.world_map_style = if hge { WorldMapStyle::Hge } else { WorldMapStyle::Legacy };
    s.classic_bars = !hge;
    s.classic_people = !hge;
    s.classic_profiles = !hge;
    s.photo_window = if hge {
        PhotoWindowStyle::Hge
    } else {
        PhotoWindowStyle::Legacy
    };
    s.classic_about_land = !hge;
    s.classic_search = !hge;
    s.classic_region_estate = !hge;
    s.classic_inventory = !hge;
    s.classic_outfit_gallery = !hge;
    s.build.legacy_window = !hge;
    s.classic_places = !hge;
    s.destinations_style = if hge {
        DestinationsStyle::Hge
    } else {
        DestinationsStyle::Legacy
    };
    s.classic_pay_window = !hge;
    s.legacy_money_tracker = !hge;
    s.classic_controls = !hge;
    s.classic_restart_alert = !hge;
    s.classic_chat_lines = !hge;
    // Preferences › Chat's usernames: Firestorm's chat headers name them
    // (FSChatHistoryHeader, fschathistory.cpp), the HGE look leaves the
    // display name alone (the human's decision of 2026-12-03)
    s.chat_show_usernames = !hge;
    s.classic_rez_effect = !hge;
    s.classic_hover_tips = !hge;
    if !hge {
        s.predict_own_motion = false;
        s.water_effects.enabled = false;
        s.colored_sky_ambient = false;
    }
    s.synchronize_animations = hge;
}

/// The hge gradient at `t` (0 at its start, 1 at its end): the brand's
/// green, turquoise, indigo, violet and rose, taken from the palette.
pub(crate) fn hge_color(p: &Palette, t: f32) -> Color32 {
    let stops = [p.success, p.teal, p.indigo_light, p.violet_light, p.rose];
    let x = t.clamp(0.0, 1.0) * (stops.len() - 1) as f32;
    let i = (x.floor() as usize).min(stops.len() - 2);
    stops[i].lerp_to_gamma(stops[i + 1], x - i as f32)
}

fn vertex(pos: Pos2, color: Color32) -> Vertex {
    Vertex { pos, uv: WHITE_UV, color }
}

/// A strip of the hge gradient, from its top to its bottom.
fn hge_strip(p: &Palette, r: Rect) -> Shape {
    const STEPS: usize = 16;
    let mut m = Mesh::default();
    for i in 0..=STEPS {
        let t = i as f32 / STEPS as f32;
        let c = hge_color(p, t);
        let y = r.top() + r.height() * t;
        m.vertices.push(vertex(Pos2::new(r.left(), y), c));
        m.vertices.push(vertex(Pos2::new(r.right(), y), c));
        if i > 0 {
            let k = (i as u32) * 2;
            m.add_triangle(k - 2, k - 1, k);
            m.add_triangle(k - 1, k + 1, k);
        }
    }
    Shape::mesh(m)
}

/// `text` in the hge gradient, one letter after the other: the mark of
/// what is HGE's own (this page's entry, the HGE Weather titles).
pub(crate) fn hge_text(p: &Palette, text: &str, font: FontId) -> egui::text::LayoutJob {
    let count = text.chars().count().max(2) as f32 - 1.0;
    let mut job = egui::text::LayoutJob::default();
    for (i, ch) in text.chars().enumerate() {
        let color = hge_color(p, i as f32 / count);
        job.append(&ch.to_string(), 0.0, egui::TextFormat::simple(font.clone(), color));
    }
    job
}

/// `text` with only the word "HGE" in the hge gradient, the rest in
/// `ink`: an HGE feature's title outside Preferences (HGE Weather),
/// whatever the word order of the language.
pub(crate) fn hge_word(p: &Palette, text: &str, font: FontId, ink: Color32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let mut rest = text;
    while let Some(at) = rest.find("HGE") {
        job.append(&rest[..at], 0.0, egui::TextFormat::simple(font.clone(), ink));
        for (i, ch) in "HGE".chars().enumerate() {
            let color = hge_color(p, i as f32 / 5.0);
            job.append(&ch.to_string(), 0.0, egui::TextFormat::simple(font.clone(), color));
        }
        rest = &rest[at + "HGE".len()..];
    }
    job.append(rest, 0.0, egui::TextFormat::simple(font, ink));
    job
}

/// The entry of the page in the sidebar: the neighbours' entry, with the
/// hge gradient in its edge mark and its name.
pub fn nav_entry(ui: &mut egui::Ui, p: &Palette, label: &str, icon: &str, selected: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
    let radius = ui.visuals().widgets.inactive.corner_radius;
    let face = if selected {
        p.violet.gamma_multiply(0.24)
    } else if response.hovered() {
        p.raised
    } else {
        p.raised.gamma_multiply(0.3)
    };
    ui.painter().rect_filled(rect, radius, face);
    ui.painter().add(hge_strip(
        p,
        Rect::from_min_max(rect.left_top(), Pos2::new(rect.left() + 3.0, rect.bottom())),
    ));
    if let Some(texture) = crate::ui::icons::global(icon) {
        ui.painter().image(
            texture.id(),
            Rect::from_center_size(rect.left_center() + Vec2::new(17.0, 0.0), Vec2::splat(17.0)),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            p.teal,
        );
    }
    // the name in the gradient, one letter after the other
    let font = FontId::new(12.0, crate::ui::fonts::semibold(ui.ctx()));
    let galley = ui.painter().layout_job(hge_text(p, label, font));
    ui.painter()
        .galley(rect.left_center() + Vec2::new(34.0, -galley.size().y / 2.0), galley, p.ink);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, label));
    response.on_hover_text(label)
}

/// A choice between HGE's look (first, in the accent) and the Legacy
/// one, over a "classic" switch.
fn look(cx: &mut Cx, name: &str, help: &str, hge: &str, legacy: &str, f: &F<bool>) {
    cx.wide().choice(name, help, f, &[(false, hge, true), (true, legacy, false)]);
}

/// An experimental choice: its warning joins its help.
fn warned(help: &str, warning: &str) -> String {
    format!("{help}\n{warning}")
}

pub fn page(cx: &mut Cx, tab: usize) {
    use hge_i18n::tr;
    let hge = tr!("ui-options-hge-about-land-hge");
    let classic = tr!("ui-options-hge-about-land-classic");
    match tab {
        0 => cx.group(tr!("ui-options-hge-redrawn-windows"), |cx| {
            cx.wide().choice(
                tr!("ui-options-hge-conversations"),
                tr!("ui-options-hge-conversations-help"),
                &field!(chat_style),
                &[
                    (ChatStyle::Hge, tr!("ui-options-hge-workspace"), true),
                    (ChatStyle::Compact, tr!("ui-options-hge-compact"), true),
                    (ChatStyle::Bubbles, tr!("ui-options-hge-bubbles"), true),
                    (ChatStyle::Legacy, tr!("ui-options-hge-lines"), false),
                ],
            );
            look(
                cx,
                tr!("ui-options-hge-chat-lines"),
                tr!("ui-options-hge-chat-lines-help"),
                tr!("ui-options-hge-chat-lines-cards"),
                tr!("ui-options-hge-chat-lines-classic"),
                &field!(classic_chat_lines),
            );
            cx.wide().choice(
                tr!("ui-options-hge-world-map"),
                tr!("ui-options-hge-world-map-help"),
                &field!(world_map_style),
                &[
                    (WorldMapStyle::Hge, tr!("ui-options-hge-world-map-full"), true),
                    (WorldMapStyle::Legacy, tr!("ui-options-hge-world-map-side"), false),
                ],
            );
            look(
                cx,
                tr!("ui-options-hge-places"),
                tr!("ui-options-hge-places-help"),
                tr!("ui-options-hge-places-hge"),
                tr!("ui-options-hge-places-classic"),
                &field!(classic_places),
            );
            cx.wide().choice(
                tr!("ui-options-hge-destinations"),
                tr!("ui-options-hge-destinations-help"),
                &field!(destinations_style),
                &[
                    (DestinationsStyle::Hge, tr!("ui-options-hge-destinations-hge"), true),
                    (DestinationsStyle::Legacy, tr!("ui-options-hge-destinations-classic"), false),
                ],
            );
            look(
                cx,
                tr!("ui-options-hge-people"),
                tr!("ui-options-hge-people-help"),
                tr!("ui-options-hge-people-rows"),
                tr!("ui-options-hge-people-table"),
                &field!(classic_people),
            );
            look(
                cx,
                tr!("ui-options-hge-profiles"),
                tr!("ui-options-hge-profiles-help"),
                tr!("ui-options-hge-profiles-hge"),
                tr!("ui-options-hge-profiles-classic"),
                &field!(classic_profiles),
            );
            let classic_profiles = cx.s.classic_profiles;
            cx.subs(classic_profiles, |cx| {
                cx.toggle(
                    tr!("ui-options-hge-profiles-rights"),
                    tr!("ui-options-hge-profiles-rights-help"),
                    &field!(profile_rights),
                );
            });
            cx.wide().choice(
                tr!("ui-options-hge-photo-window"),
                tr!("ui-options-hge-photo-window-help"),
                &field!(photo_window),
                &[
                    (PhotoWindowStyle::Hge, tr!("ui-options-hge-photo-viewfinder"), true),
                    (PhotoWindowStyle::Panel, tr!("ui-options-hge-photo-panel"), true),
                    (PhotoWindowStyle::Legacy, tr!("ui-options-hge-photo-classic"), false),
                ],
            );
            let viewfinder = cx.s.photo_window == PhotoWindowStyle::Hge;
            cx.subs(!viewfinder, |cx| {
                use crate::snapshot::viewfinder::OnScreen;
                let labels = [
                    (tr!("ui-options-hge-vf-controls-always"), true),
                    (tr!("ui-options-hge-vf-controls-hover"), true),
                    (tr!("ui-options-hge-vf-controls-hidden"), false),
                ];
                let choices: Vec<(OnScreen, &str, bool)> = OnScreen::ALL.iter().zip(labels).map(|(o, (l, a))| (*o, l, a)).collect();
                cx.wide().choice(
                    tr!("ui-options-hge-vf-controls"),
                    tr!("ui-options-hge-vf-controls-help"),
                    &field!(snapshot.viewfinder.controls),
                    &choices,
                );
            });
            look(
                cx,
                tr!("ui-options-hge-about-land"),
                tr!("ui-options-hge-about-land-help"),
                hge,
                classic,
                &field!(classic_about_land),
            );
            look(
                cx,
                tr!("search-title"),
                tr!("ui-options-hge-search-help"),
                hge,
                tr!("ui-options-hge-search-classic"),
                &field!(classic_search),
            );
            look(
                cx,
                tr!("region-title"),
                tr!("ui-options-hge-region-estate-help"),
                hge,
                classic,
                &field!(classic_region_estate),
            );
            look(
                cx,
                tr!("common-inventory"),
                tr!("ui-options-hge-inventory-help"),
                hge,
                classic,
                &field!(classic_inventory),
            );
            look(
                cx,
                tr!("ui-options-hge-outfit-gallery"),
                tr!("ui-options-hge-outfit-gallery-help"),
                tr!("ui-options-hge-outfit-gallery-hge"),
                tr!("ui-options-hge-outfit-gallery-classic"),
                &field!(classic_outfit_gallery),
            );
            look(
                cx,
                tr!("ui-options-hge-build"),
                tr!("ui-options-hge-build-help"),
                hge,
                classic,
                &field!(build.legacy_window),
            );
            look(
                cx,
                tr!("ui-options-hge-pay-window"),
                tr!("ui-options-hge-pay-window-help"),
                tr!("ui-options-hge-pay-hge"),
                tr!("ui-options-hge-pay-classic"),
                &field!(classic_pay_window),
            );
            // the HGE window's contactless terminal is on the Just for
            // fun page (`fun.rs`)
            look(
                cx,
                tr!("money-tracker-title"),
                tr!("ui-options-hge-money-tracker-help"),
                hge,
                classic,
                &field!(legacy_money_tracker),
            );
            look(
                cx,
                tr!("ui-options-hge-controls"),
                tr!("ui-options-hge-controls-help"),
                tr!("ui-options-hge-controls-hge"),
                tr!("ui-options-hge-controls-classic"),
                &field!(classic_controls),
            );
            // the compact camera is both styles' (the Classic style's small
            // camera window, the Legacy Viewer's FSUseSmallCameraFloater);
            // the compact Movement tab is HGE's: greyed in the Classic
            // style, whose movement window is small already
            let classic_controls = cx.s.classic_controls;
            cx.subs(false, |cx| {
                cx.toggle(
                    tr!("ui-options-hge-controls-compact"),
                    tr!("ui-options-hge-controls-compact-help"),
                    &field!(compact_controls),
                );
                cx.greyed(classic_controls);
                cx.toggle(
                    tr!("ui-options-hge-controls-compact-movement"),
                    tr!("ui-options-hge-controls-compact-movement-help"),
                    &field!(compact_movement_controls),
                );
                cx.greyed(false);
            });
        }),
        1 => {
            cx.group(tr!("ui-options-hge-in-the-world"), |cx| {
                look(
                    cx,
                    tr!("ui-options-hge-name-tags"),
                    tr!("ui-options-hge-name-tags-help"),
                    tr!("ui-options-hge-plates"),
                    tr!("ui-options-hge-classic"),
                    &field!(classic_name_tags),
                );
                cx.wide().choice(
                    tr!("ui-options-hge-look-at"),
                    tr!("ui-options-hge-look-at-help"),
                    &field!(lookat.style),
                    &[
                        (Style::Hge, tr!("ui-options-hge-halo"), true),
                        (Style::Legacy, tr!("ui-options-hge-crosshair"), false),
                    ],
                );
                cx.wide().choice(
                    tr!("ui-options-hge-beams"),
                    tr!("ui-options-hge-beams-help"),
                    &field!(beams.style),
                    &[
                        (BeamStyle::Hge, tr!("ui-options-hge-beams-thread"), true),
                        (BeamStyle::Legacy, tr!("ui-options-hge-beams-particles"), false),
                    ],
                );
                look(
                    cx,
                    tr!("ui-options-hge-rez-effect"),
                    tr!("ui-options-hge-rez-effect-help"),
                    tr!("ui-options-hge-rez-effect-hge"),
                    tr!("ui-options-hge-rez-effect-classic"),
                    &field!(classic_rez_effect),
                );
                look(
                    cx,
                    tr!("ui-options-hge-hover-tips"),
                    tr!("ui-options-hge-hover-tips-help"),
                    hge,
                    tr!("ui-options-hge-hover-tips-legacy"),
                    &field!(classic_hover_tips),
                );
                // also in Graphics › Sky and environment, the same setting
                cx.wide().experimental().choice(
                    tr!("ui-options-colored-sky-ambient"),
                    tr!("ui-options-colored-sky-ambient-help"),
                    &field!(colored_sky_ambient),
                    &[(true, hge, true), (false, tr!("ui-options-hge-classic"), false)],
                );
                // the Legacy Viewer's flat layer until tried on modest GPUs;
                // the two buttons leave it alone
                let help = warned(tr!("ui-options-hge-clouds-help"), tr!("ui-options-hge-clouds-experimental"));
                cx.wide().experimental().choice(
                    tr!("ui-options-hge-clouds"),
                    &help,
                    &field!(volumetric_clouds),
                    &[
                        (true, tr!("ui-options-hge-clouds-volumetric"), true),
                        (false, tr!("ui-options-hge-clouds-flat"), false),
                    ],
                );
            });
            cx.group(tr!("common-interface"), |cx| {
                cx.wide().choice(
                    tr!("ui-options-hge-notifications"),
                    tr!("ui-options-hge-notifications-help"),
                    &field!(notifications_style),
                    &[
                        (NotificationsStyle::Hge, tr!("ui-options-hge-animated-bell"), true),
                        (NotificationsStyle::Legacy, tr!("ui-options-hge-toasts"), false),
                    ],
                );
                look(
                    cx,
                    tr!("ui-options-hge-bars"),
                    tr!("ui-options-hge-bars-help"),
                    tr!("ui-options-hge-bars-islands"),
                    tr!("ui-options-hge-bars-classic"),
                    &field!(classic_bars),
                );
                look(
                    cx,
                    tr!("ui-options-hge-restart-alert"),
                    tr!("ui-options-hge-restart-alert-help"),
                    tr!("ui-options-hge-restart-card"),
                    tr!("ui-options-hge-restart-classic"),
                    &field!(classic_restart_alert),
                );
            });
        }
        // HyperGrid Explorer: the About tab (what this fork is, which HGE
        // Viewer it started from, who maintains it, thanks to HGE's team)
        3 => cx.group(&tr!("about-fork-title", name = hge_version::brand::NAME), |cx| {
            for line in crate::ui::about::fork_lines() {
                cx.note(&line);
            }
            cx.note(&tr!("about-fork-notices", upstream = hge_version::brand::UPSTREAM));
        }),
        _ => {
            cx.group(tr!("ui-options-hge-building"), |cx| {
                cx.wide().choice(
                    tr!("ui-options-hge-move-hologram"),
                    tr!("ui-options-hge-move-hologram-help"),
                    &field!(build.move_hologram),
                    &[
                        (MoveHologram::Off, tr!("ui-options-hge-move-hologram-off"), false),
                        (MoveHologram::Moving, tr!("ui-options-hge-move-hologram-moving"), true),
                        (MoveHologram::Start, tr!("ui-options-hge-move-hologram-start"), true),
                    ],
                );
            });
            cx.group(tr!("ui-options-hge-bridge"), |cx| {
                cx.toggle(
                    tr!("ui-options-hge-use-bridge"),
                    tr!("ui-options-hge-use-bridge-help"),
                    &field!(use_bridge),
                );
            });
            cx.group(tr!("ui-options-hge-gaze"), |cx| {
                cx.wide().choice(
                    tr!("ui-options-hge-aim"),
                    tr!("ui-options-hge-aim-help"),
                    &field!(lookat.aim),
                    &[
                        (Aim::Point, tr!("ui-options-hge-aim-point"), true),
                        (Aim::Direction, tr!("ui-options-hge-aim-direction"), false),
                    ],
                );
            });
            // the Legacy Viewer's until the human has tried it on the grid,
            // marked experimental meanwhile
            cx.group(tr!("ui-options-hge-movement"), |cx| {
                let help = warned(
                    tr!("ui-options-hge-own-motion-help"),
                    tr!("ui-options-hge-own-motion-experimental"),
                );
                cx.wide().experimental().choice(
                    tr!("ui-options-hge-own-motion"),
                    &help,
                    &field!(predict_own_motion),
                    &[
                        (true, tr!("ui-options-hge-own-motion-instant"), true),
                        (false, tr!("ui-options-hge-own-motion-server"), false),
                    ],
                );
            });
            cx.group(tr!("ui-options-hge-animations"), |cx| {
                let help = warned(
                    tr!("ui-options-hge-animation-clock-help"),
                    tr!("ui-options-hge-animation-clock-experimental"),
                );
                cx.wide().experimental().choice(
                    tr!("ui-options-hge-animation-clock"),
                    &help,
                    &field!(synchronize_animations),
                    &[
                        (true, tr!("ui-options-hge-animation-clock-synchronized"), true),
                        (false, tr!("ui-options-hge-animation-clock-legacy"), false),
                    ],
                );
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn received_filing_stays_opt_in_when_the_looks_change() {
        let mut settings = Settings::default();
        set_all(&mut settings, Look::Hge);
        assert!(!settings.sort_received_items);
        settings.sort_received_items = true;
        set_all(&mut settings, Look::Legacy);
        assert!(settings.sort_received_items);
    }

    #[test]
    fn the_hge_button_never_turns_on_the_experimental_rendering() {
        let mut s = Settings::default();
        set_all(&mut s, Look::Hge);
        assert!(!s.water_effects.enabled, "only its own row turns HGE's water on");
        assert!(!s.colored_sky_ambient, "only its own row turns the colored ambient on");
        s.water_effects.enabled = true;
        s.colored_sky_ambient = true;
        set_all(&mut s, Look::Hge);
        assert!(s.water_effects.enabled, "a water chosen on its own row stays");
        assert!(s.colored_sky_ambient, "a colored ambient chosen on its own row stays");
        set_all(&mut s, Look::Legacy);
        assert!(!s.water_effects.enabled);
        assert!(!s.colored_sky_ambient);
    }

    #[test]
    fn the_two_buttons_leave_the_volumetric_clouds_as_set() {
        let mut s = Settings::default();
        assert!(!s.volumetric_clouds, "the Legacy Viewer's layer by default");
        set_all(&mut s, Look::Hge);
        assert!(!s.volumetric_clouds, "never switched on by the HGE button");
        s.volumetric_clouds = true;
        set_all(&mut s, Look::Legacy);
        assert!(s.volumetric_clouds, "nor off by the Legacy one");
        set_all(&mut s, Look::Hge);
        assert!(s.volumetric_clouds);
    }

    #[test]
    fn the_looks_set_the_chat_usernames() {
        let mut s = Settings::default();
        set_all(&mut s, Look::Legacy);
        assert!(s.chat_show_usernames, "Firestorm's chat headers name the username");
        set_all(&mut s, Look::Hge);
        assert!(!s.chat_show_usernames, "the HGE look shows the display name alone");
    }

    #[test]
    fn the_hge_button_keeps_the_gaze_choice() {
        let mut s = Settings::default();
        set_all(&mut s, Look::Hge);
        assert_eq!(s.lookat.aim, Aim::Direction, "never turned to the point by the button");
        s.lookat.aim = Aim::Point;
        set_all(&mut s, Look::Hge);
        assert_eq!(s.lookat.aim, Aim::Point, "a chosen point stays");
        set_all(&mut s, Look::Legacy);
        assert_eq!(s.lookat.aim, Aim::Direction);
    }

    #[test]
    fn the_two_buttons_set_every_look_and_leave_the_plates_alone() {
        let mut s = Settings {
            plates_friends_only_full: true,
            ..Settings::default()
        };
        set_all(&mut s, Look::Legacy);
        assert_eq!(s.chat_style, ChatStyle::Legacy);
        assert!(s.classic_name_tags);
        assert_eq!(s.lookat.style, Style::Legacy);
        assert_eq!(s.lookat.aim, Aim::Direction);
        assert_eq!(s.notifications_style, NotificationsStyle::Legacy);
        assert_eq!(s.world_map_style, WorldMapStyle::Legacy);
        assert!(s.classic_bars, "the full-width bars come back");
        assert!(s.classic_people, "People › Near you shows the radar table");
        assert!(s.classic_profiles);
        assert_eq!(s.photo_window, PhotoWindowStyle::Legacy);
        assert!(s.classic_about_land, "About Land opens the Legacy Viewer's nine tabs");
        assert!(s.classic_search, "Search opens the Legacy Viewer's tabs");
        assert!(s.classic_region_estate);
        assert!(s.classic_inventory, "the Legacy Viewer's single inventory tree");
        assert!(s.classic_outfit_gallery, "the Legacy Viewer's small outfit tiles");
        assert!(s.build.legacy_window, "the Legacy Viewer's build tools and tabs");
        assert!(s.classic_places, "Places opens the Legacy Viewer's three tabs");
        assert_eq!(s.destinations_style, DestinationsStyle::Legacy, "the guide's web page");
        assert!(s.classic_pay_window);
        assert!(s.legacy_money_tracker, "the Legacy Viewer's Time / Name / Amount list");
        assert!(s.classic_controls, "the Legacy Viewer's two control windows");
        assert!(s.classic_restart_alert, "the Legacy Viewer's yellow restart box");
        assert!(s.classic_chat_lines, "the Legacy Viewer's one-line chat lines");
        assert!(s.classic_rez_effect, "grey objects while they load");
        assert!(s.classic_hover_tips, "the Legacy Viewer's text tooltips");
        assert!(!s.predict_own_motion, "the avatar waits for the simulator");
        assert!(!s.synchronize_animations);
        assert!(!s.water_effects.enabled);
        assert!(s.plates_friends_only_full, "a plate setting is not a look");
        set_all(&mut s, Look::Hge);
        let fresh = Settings::default();
        assert_eq!(s.chat_style, fresh.chat_style);
        assert_eq!(s.classic_name_tags, fresh.classic_name_tags);
        assert_eq!(s.lookat.style, fresh.lookat.style);
        assert_eq!(s.lookat.aim, fresh.lookat.aim);
        assert_eq!(s.notifications_style, NotificationsStyle::Hge);
        assert_eq!(fresh.notifications_style, NotificationsStyle::Hge);
        assert_eq!(s.world_map_style, fresh.world_map_style);
        assert!(!s.classic_bars && !fresh.classic_bars, "the islands are the default");
        assert!(
            !s.classic_people && !fresh.classic_people,
            "the rows grouped by range are the default"
        );
        assert_eq!(s.classic_profiles, fresh.classic_profiles);
        assert_eq!(s.photo_window, PhotoWindowStyle::Hge);
        assert_eq!(fresh.photo_window, PhotoWindowStyle::Hge);
        assert_eq!(s.classic_about_land, fresh.classic_about_land);
        assert!(!fresh.classic_about_land, "the HGE About Land is the default");
        assert!(!s.classic_search && !fresh.classic_search, "the HGE Search is the default");
        assert!(!s.classic_region_estate && !fresh.classic_region_estate);
        assert!(
            !s.classic_inventory && !fresh.classic_inventory,
            "the HGE inventory is the default"
        );
        assert!(!s.classic_places && !fresh.classic_places, "HGE's Places is the default");
        assert_eq!(s.destinations_style, DestinationsStyle::Hge);
        assert_eq!(
            fresh.destinations_style,
            DestinationsStyle::Hge,
            "HGE's Destinations is the default"
        );
        assert!(
            !s.classic_outfit_gallery && !fresh.classic_outfit_gallery,
            "the showcase is the default"
        );
        assert!(!s.build.legacy_window && !fresh.build.legacy_window);
        assert!(!s.classic_pay_window && !fresh.classic_pay_window);
        assert!(!s.legacy_money_tracker && !fresh.legacy_money_tracker);
        assert!(!s.classic_controls && !fresh.classic_controls);
        assert!(!s.classic_restart_alert && !fresh.classic_restart_alert);
        assert!(!s.classic_chat_lines && !fresh.classic_chat_lines, "the cards are the default");
        assert!(!s.classic_rez_effect && !fresh.classic_rez_effect, "the rez effect is the default");
        assert!(!s.classic_hover_tips && !fresh.classic_hover_tips, "HGE's tips are the default");
        assert!(!s.predict_own_motion, "the experimental movement is never a bulk choice");
        assert!(!fresh.predict_own_motion, "the Legacy movement until tried on the grid");
        s.predict_own_motion = true;
        set_all(&mut s, Look::Hge);
        assert!(s.predict_own_motion, "a movement chosen on its own row stays");
        assert!(s.synchronize_animations, "the HGE bulk choice enables receipt clocks");
        assert!(!s.water_effects.enabled, "the experimental water is never a bulk choice");
        assert!(!fresh.water_effects.enabled, "enhanced water is disabled by default");
        assert!(!fresh.synchronize_animations, "Legacy animation timing is the default");
        assert!(s.plates_friends_only_full);
    }

    /// The notifications' style is saved; a file from before it was added
    /// gets the animated bell.
    #[test]
    fn the_notifications_style_is_saved() {
        let s = Settings {
            notifications_style: NotificationsStyle::Legacy,
            ..Settings::default()
        };
        let json = serde_json::to_string(&s).expect("settings serialize");
        let back: Settings = serde_json::from_str(&json).expect("settings read back");
        assert_eq!(back.notifications_style, NotificationsStyle::Legacy);
        let old: Settings = serde_json::from_str("{}").expect("empty settings");
        assert_eq!(old.notifications_style, NotificationsStyle::Hge);
    }

    #[test]
    fn the_hge_gradient_runs_from_green_to_rose() {
        let p = crate::theme::Theme::default().palette();
        assert_eq!(hge_color(&p, 0.0), p.success);
        assert_eq!(hge_color(&p, 1.0), p.rose);
        assert_eq!(hge_color(&p, 0.5), p.indigo_light);
    }
}
