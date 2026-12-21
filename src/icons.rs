use crate::theme::rgb;
use gpui::{prelude::*, *};

fn control_svg(name: &str, size: f32) -> Option<(&'static str, f32)> {
    crate::reference::control_path(name).map(|svg| (svg, size))
}
pub fn icon(name: &str, size: f32) -> Svg {
    if let Some((svg_source, width)) = control_svg(name, size) {
        return svg()
            .data(svg_source.as_bytes())
            .text_color(rgb(crate::reference::LABEL))
            .w(px(width))
            .h(px(size))
            .flex_shrink_0();
    }
    // Electron delegates these caption buttons to the Windows overlay. Nori
    // draws the glyphs and delegates the hit regions to GPUI's Windows backend.
    let path = match name {
        "min" => "M3 12H21",
        "max" => "M4 4H20V20H4Z",
        "restore" => "M4 8H16V20H4Z M8 8V4H20V16H16",
        "close" => "M5 5 19 19 M5 19 19 5",
        _ => {
            eprintln!("Missing control {name}");
            ""
        }
    };
    let svg_source = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24"><path d="{path}" fill="none" stroke="black" stroke-width="1.25"/></svg>"#
    );
    svg()
        .data(svg_source.as_bytes())
        .size(px(size))
        .flex_shrink_0()
}

pub fn page_symbol(symbol: &str, size: f32) -> Div {
    let slot = div()
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center();
    if symbol == "builtin:page-text" {
        slot.child(icon("file-text", size))
    } else if symbol.is_empty() {
        slot.child(icon("file", size))
    } else if let Some(name) = symbol.strip_prefix("icon:") {
        slot.child(crate::ui::tab_icons::glyph(name, size))
    } else if let Some(path) = crate::emoji::local_path(symbol) {
        // GPUI retains frame index and timing only for images with an element ID.
        let animated = path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("gif"));
        let icon = img(path).size_full().object_fit(ObjectFit::Contain);
        if animated {
            slot.child(icon.id(("animated-icon", size.to_bits() as usize)))
        } else {
            slot.child(icon)
        }
    } else if let Some(glyph) = crate::emoji::glyph(symbol) {
        slot.child(glyph)
    } else {
        slot.text_size(px(size))
            .font_family("Segoe UI Emoji")
            .line_height(px(size))
            .child(symbol.to_string())
    }
}

pub fn page_icon(symbol: &str) -> Div {
    div()
        .size(px(20.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .child(page_symbol(
            symbol,
            if symbol.is_empty() || symbol == "builtin:page-text" {
                19.
            } else {
                16.
            },
        ))
}

#[cfg(test)]
mod tests {
    use super::control_svg;
    use crate::reference::*;
    use gpui::{DevicePixels, SvgSize, size};

    #[test]
    fn lucide_controls_paint_visible_pixels() {
        let renderer = gpui::SvgRenderer::new(std::sync::Arc::new(()));
        for &name in CONTROL_NAMES {
            let (svg, width) = control_svg(name, 20.).unwrap();
            let parsed = renderer
                .parse_svg(svg.as_bytes())
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            let image = renderer
                .render_parsed(
                    &parsed,
                    SvgSize::ExactSize(size(DevicePixels(width.round() as i32), DevicePixels(20))),
                )
                .unwrap();
            assert!(
                image
                    .as_bytes(0)
                    .unwrap()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|px| px[3] > 0),
                "empty control {name}"
            );
        }
    }

    #[test]
    fn command_registries_resolve_to_lucide_icons() {
        for glyph in BASIC_BLOCKS
            .iter()
            .chain(ADVANCED_BLOCKS)
            .chain(TOGGLE_HEADINGS)
            .map(|t| t.1)
            .chain(INLINE_ACTIONS.iter().map(|t| t.1))
            .chain(TREE_ACTIONS.iter().map(|t| t.3))
        {
            assert!(
                control_path(glyph).is_some(),
                "missing command icon {glyph}"
            );
        }
    }
}
