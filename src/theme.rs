//! GPUI renders all windows on its UI thread. Resolve the current window's
//! palette before composing the tree, including deferred input and tooltip paints.
use crate::reference::*;
use gpui::{Rgba, WindowAppearance};
use serde::{Deserialize, Serialize};
use std::cell::Cell;

#[derive(Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Theme {
    System,
    Light,
    #[default]
    Dark,
}
thread_local! {
    static IS_LIGHT:Cell<bool>=const {Cell::new(false)};
}

impl Theme {
    pub fn apply(self, appearance: WindowAppearance) {
        IS_LIGHT.set(match self {
            Self::System => matches!(
                appearance,
                WindowAppearance::Light | WindowAppearance::VibrantLight
            ),
            Self::Light => true,
            Self::Dark => false,
        });
    }
}
pub fn is_light() -> bool {
    IS_LIGHT.get()
}
pub fn color(dark: u32) -> u32 {
    if !IS_LIGHT.get() {
        return dark;
    }
    match dark {
        CANVAS | POPOVER => LIGHT_CANVAS,
        SIDE => LIGHT_SIDE,
        TEXT | 0xe5e4e2 => LIGHT_TEXT,
        MUTED | 0x666461 | 0x797979 => LIGHT_MUTED,
        LABEL | 0x999692 | 0xb4b1ad | 0xcdccca => LIGHT_LABEL,
        BORDER => LIGHT_BORDER,
        HOVER | 0x383838 | 0x31312f | 0x343434 | 0x302f2e | 0x2b2b2b | 0x2d2c2b | 0x2d2d2d => {
            LIGHT_HOVER
        }
        SETUP_DISABLED | 0x494949 | 0x404040 => LIGHT_PRIMARY_BORDER,
        SYNTAX_COMMENT => LIGHT_SYNTAX_COMMENT,
        SYNTAX_KEYWORD => LIGHT_SYNTAX_KEYWORD,
        SYNTAX_OPERATOR => LIGHT_SYNTAX_OPERATOR,
        SYNTAX_STRING => LIGHT_SYNTAX_STRING,
        SYNTAX_NUMBER => LIGHT_SYNTAX_NUMBER,
        _ => tint(dark),
    }
}
fn tint(dark: u32) -> u32 {
    for ((_, fg, bg), (ink, fill)) in TINTS.iter().zip(LIGHT_TINTS) {
        if dark == *fg {
            return *ink;
        }
        if dark == *bg {
            return *fill;
        }
    }
    dark
}
pub fn rgb(value: u32) -> Rgba {
    gpui::rgb(color(value))
}
// The dark theme reuses the swatch outline as the selection fill. In
// light mode those roles are distinct, even for the default grey.
pub fn swatch(index: usize) -> (u32, u32, u32, u32) {
    if IS_LIGHT.get() {
        LIGHT_BLOCK_TINTS[index]
    } else {
        let (ink, edge, strong) = BLOCK_TINTS[index];
        (ink, edge, strong, edge)
    }
}
pub fn border() -> Rgba {
    gpui::rgb(if IS_LIGHT.get() {
        LIGHT_PRIMARY_BORDER
    } else {
        PRIMARY_BORDER
    })
}
pub fn rgba(value: u32) -> Rgba {
    gpui::rgba(if IS_LIGHT.get() {
        match value {
            SIDE_INTERACTIVE => LIGHT_INTERACTIVE,
            SIDE_DIVIDER_COLOR => LIGHT_DIVIDER,
            CODE_BG => LIGHT_CODE,
            SPACE_AVATAR => LIGHT_AVATAR,
            DIALOG_UNDERLAY => LIGHT_UNDERLAY,
            SWITCH_OFF => LIGHT_SWITCH,
            SEARCH_TINT => LIGHT_TINT,
            _ => value,
        }
    } else {
        value
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn system_palette_tracks_the_window_and_keeps_image_colors_independent() {
        Theme::System.apply(WindowAppearance::Light);
        assert_eq!(color(CANVAS), LIGHT_CANVAS);
        assert_eq!(color(TEXT), LIGHT_TEXT);
        assert_eq!(rgba(SEARCH_TINT), gpui::rgba(LIGHT_TINT));
        assert_eq!(rgb(TINTS[6].1), gpui::rgb(LIGHT_TINTS[6].0));
        Theme::System.apply(WindowAppearance::Dark);
        assert_eq!(rgb(CANVAS), gpui::rgb(CANVAS));
        Theme::Dark.apply(WindowAppearance::Light);
        assert_eq!(color(TEXT), TEXT);
    }
}
