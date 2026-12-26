//! The pages of the preferences, one module each, in the order of the
//! sidebar. A page declares its rows through `Cx` for one of its tabs.

pub mod accessibility;
pub mod appearance;
pub mod hge;
pub mod avatars;
pub mod build;
pub mod camera;
pub mod chat;
pub mod commands;
pub mod confirmations;
pub mod controls;
pub mod fun;
pub mod game_controls;
pub mod graphics;
pub mod inventory;
pub mod joystick;
pub mod layout;
pub mod media;
pub mod network;
pub mod privacy;
pub mod protections;
pub mod proxy;
pub mod rlva;
pub mod shortcuts;
pub mod sound;
pub mod spelling;
pub mod system;
pub mod vr;

use super::Page;
use super::cx::Cx;

/// The tabs of a page.
pub fn tabs(page: Page) -> Vec<&'static str> {
    match page {
        Page::Hge => vec![
            hge_i18n::tr!("common-windows"),
            hge_i18n::tr!("ui-options-tab-world-and-interface"),
            hge_i18n::tr!("common-behavior"),
            // HyperGrid Explorer: what this fork is and where it comes from
            hge_i18n::tr!("ui-options-tab-about"),
        ],
        Page::Graphics => vec![
            hge_i18n::tr!("ui-options-quality"),
            hge_i18n::tr!("common-light"),
            hge_i18n::tr!("ui-options-tab-sky-and-environment"),
            hge_i18n::tr!("ui-options-tab-reflections-and-water"),
            hge_i18n::tr!("common-image"),
            hge_i18n::tr!("ui-options-smoothness"),
            hge_i18n::tr!("region-parcels"),
            hge_i18n::tr!("ui-options-tab-ray-tracing"),
        ],
        Page::Camera => vec![
            hge_i18n::tr!("common-viewpoint"),
            hge_i18n::tr!("common-behavior"),
            hge_i18n::tr!("common-mouselook"),
        ],
        Page::Controls => vec![hge_i18n::tr!("ui-options-page-controls"), hge_i18n::tr!("joystick-title")],
        Page::Gamepad => vec![
            hge_i18n::tr!("joystick-gamepad-settings"),
            hge_i18n::tr!("joystick-map-controls"),
        ],
        Page::Build => vec![
            hge_i18n::tr!("ui-options-build-new-objects"),
            hge_i18n::tr!("ui-options-build-tab-editing"),
            hge_i18n::tr!("common-scripts"),
        ],
        Page::Avatars => vec![
            hge_i18n::tr!("ui-options-tab-name-tags"),
            hge_i18n::tr!("ui-options-names"),
            hge_i18n::tr!("ui-options-look-at-targets"),
            hge_i18n::tr!("ui-options-hge-animations"),
        ],
        Page::Chat => vec![
            hge_i18n::tr!("common-nearby-chat"),
            hge_i18n::tr!("ui-options-hge-notifications"),
            hge_i18n::tr!("ui-options-tab-keywords"),
            hge_i18n::tr!("ui-options-tab-history"),
            hge_i18n::tr!("ui-options-tab-away-and-replies"),
            hge_i18n::tr!("ui-options-groups-and-blocking"),
            hge_i18n::tr!("ui-options-tab-spelling"),
        ],
        Page::Sound => vec![
            hge_i18n::tr!("ui-options-volumes"),
            hge_i18n::tr!("ui-options-interface-sounds"),
            hge_i18n::tr!("common-voice"),
        ],
        Page::Layout => vec![
            hge_i18n::tr!("ui-options-tab-bars-and-windows"),
            hge_i18n::tr!("ui-options-hover-tips"),
            hge_i18n::tr!("ui-options-tab-startup"),
        ],
        Page::Appearance => vec![
            hge_i18n::tr!("ui-options-font"),
            hge_i18n::tr!("ui-options-colors"),
            hge_i18n::tr!("extra-skin"),
        ],
        Page::GameControls => game_controls::tabs(),
        Page::Shortcuts => shortcuts::tabs(),
        _ => vec![page.name()],
    }
}

/// The rows of one tab of a page.
pub fn draw(cx: &mut Cx, page: Page, tab: usize) {
    match page {
        Page::Hge => hge::page(cx, tab),
        Page::Graphics => graphics::page(cx, tab),
        Page::Camera => camera::page(cx, tab),
        Page::Vr => vr::page(cx),
        Page::Avatars => avatars::page(cx, tab),
        Page::Build => build::page(cx, tab),
        Page::Chat => chat::page(cx, tab),
        Page::Sound => sound::page(cx, tab),
        Page::Media => media::page(cx),
        Page::Privacy => privacy::page(cx),
        Page::Protections => protections::page(cx),
        Page::Rlva => rlva::page(cx),
        Page::Layout => layout::page(cx, tab),
        Page::Appearance => appearance::page(cx, tab),
        Page::Accessibility => accessibility::page(cx),
        Page::Confirmations => confirmations::page(cx),
        Page::Inventory => inventory::page(cx),
        Page::Controls => {
            if tab == 0 {
                controls::page(cx)
            } else {
                joystick::page(cx)
            }
        }
        Page::Gamepad => joystick::gamepad_page(cx, tab),
        Page::GameControls => game_controls::page(cx, tab),
        Page::Shortcuts => shortcuts::page(cx, tab),
        Page::Commands => commands::page(cx),
        Page::System => system::page(cx),
        Page::Network => network::page(cx),
        Page::Fun => fun::page(cx),
    }
}
