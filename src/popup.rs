//! Shared anchored-popup geometry for Tooltip, Popover, and Popconfirm.

use gpui::{
    Anchor, AnyElement, Bounds, IntoElement, PathBuilder, Pixels, Point, Size, canvas, div, point,
    prelude::*, px, rgb, size,
};

/// Twelve Element Plus popper placements.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PopupPlacement {
    Top,
    TopStart,
    TopEnd,
    #[default]
    Bottom,
    BottomStart,
    BottomEnd,
    Left,
    LeftStart,
    LeftEnd,
    Right,
    RightStart,
    RightEnd,
}

impl PopupPlacement {
    pub(crate) fn target_anchor(self) -> Anchor {
        match self {
            Self::Top => Anchor::TopCenter,
            Self::TopStart => Anchor::TopLeft,
            Self::TopEnd => Anchor::TopRight,
            Self::Bottom => Anchor::BottomCenter,
            Self::BottomStart => Anchor::BottomLeft,
            Self::BottomEnd => Anchor::BottomRight,
            Self::Left | Self::LeftStart | Self::LeftEnd => Anchor::LeftCenter,
            Self::Right | Self::RightStart | Self::RightEnd => Anchor::RightCenter,
        }
    }

    pub(crate) fn popup_anchor(self) -> Anchor {
        match self {
            Self::Top => Anchor::BottomCenter,
            Self::TopStart => Anchor::BottomLeft,
            Self::TopEnd => Anchor::BottomRight,
            Self::Bottom => Anchor::TopCenter,
            Self::BottomStart => Anchor::TopLeft,
            Self::BottomEnd => Anchor::TopRight,
            Self::Left | Self::LeftStart | Self::LeftEnd => Anchor::RightCenter,
            Self::Right | Self::RightStart | Self::RightEnd => Anchor::LeftCenter,
        }
    }

    pub(crate) fn offset(self, target: Bounds<Pixels>, distance: f32) -> Point<Pixels> {
        match self {
            Self::Top | Self::TopStart | Self::TopEnd => point(px(0.), px(-distance)),
            Self::Bottom | Self::BottomStart | Self::BottomEnd => point(px(0.), px(distance)),
            Self::Left => point(px(-distance), px(0.)),
            Self::LeftStart => point(px(-distance), -target.size.height / 2.),
            Self::LeftEnd => point(px(-distance), target.size.height / 2.),
            Self::Right => point(px(distance), px(0.)),
            Self::RightStart => point(px(distance), -target.size.height / 2.),
            Self::RightEnd => point(px(distance), target.size.height / 2.),
        }
    }

    pub(crate) fn opposite(self) -> Self {
        match self {
            Self::Top | Self::TopStart | Self::TopEnd => match self {
                Self::TopStart => Self::BottomStart,
                Self::TopEnd => Self::BottomEnd,
                _ => Self::Bottom,
            },
            Self::Bottom | Self::BottomStart | Self::BottomEnd => match self {
                Self::BottomStart => Self::TopStart,
                Self::BottomEnd => Self::TopEnd,
                _ => Self::Top,
            },
            Self::Left | Self::LeftStart | Self::LeftEnd => match self {
                Self::LeftStart => Self::RightStart,
                Self::LeftEnd => Self::RightEnd,
                _ => Self::Right,
            },
            Self::Right | Self::RightStart | Self::RightEnd => match self {
                Self::RightStart => Self::LeftStart,
                Self::RightEnd => Self::LeftEnd,
                _ => Self::Left,
            },
        }
    }

    fn origin(
        self,
        target: Bounds<Pixels>,
        popup_size: Size<Pixels>,
        distance: f32,
    ) -> Point<Pixels> {
        let popup_anchor =
            Bounds::new(point(px(0.), px(0.)), popup_size).corner(self.popup_anchor());
        let target_anchor = target.corner(self.target_anchor());
        let offset = self.offset(target, distance);
        point(
            target_anchor.x - popup_anchor.x + offset.x,
            target_anchor.y - popup_anchor.y + offset.y,
        )
    }

    fn shift_cross_axis(
        self,
        mut origin: Point<Pixels>,
        popup: Size<Pixels>,
        viewport: Size<Pixels>,
    ) -> Point<Pixels> {
        let margin = px(4.);
        if self.is_vertical() {
            origin.x = origin
                .x
                .clamp(margin, (viewport.width - popup.width - margin).max(margin));
        } else {
            origin.y = origin.y.clamp(
                margin,
                (viewport.height - popup.height - margin).max(margin),
            );
        }
        origin
    }

    fn fits(self, origin: Point<Pixels>, popup_size: Size<Pixels>, viewport: Size<Pixels>) -> bool {
        let margin = px(4.);
        origin.x >= margin
            && origin.y >= margin
            && origin.x + popup_size.width <= viewport.width - margin
            && origin.y + popup_size.height <= viewport.height - margin
    }
}

/// A resolved placement: where the popup goes and where its arrow points.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ResolvedPopup {
    pub placement: PopupPlacement,
    pub origin: Point<Pixels>,
    /// The target's center on the popup's cross axis, in popup-local pixels.
    /// Clamped by [`arrow`] so the tip stays on the popup.
    pub anchor: Pixels,
}

impl PopupPlacement {
    /// Whether the popup sits above/below the target rather than beside it.
    fn is_vertical(self) -> bool {
        !matches!(
            self,
            Self::Left
                | Self::LeftStart
                | Self::LeftEnd
                | Self::Right
                | Self::RightStart
                | Self::RightEnd
        )
    }

    fn anchor_for(self, target: Bounds<Pixels>, origin: Point<Pixels>) -> Pixels {
        if self.is_vertical() {
            target.center().x - origin.x
        } else {
            target.center().y - origin.y
        }
    }
}

/// Resolves the requested placement, then caller-provided fallbacks, and
/// finally clamps the requested placement to the window.
pub(crate) fn resolve_placement(
    requested: PopupPlacement,
    fallbacks: &[PopupPlacement],
    target: Bounds<Pixels>,
    popup_size: Option<Size<Pixels>>,
    viewport: Size<Pixels>,
    distance: f32,
) -> ResolvedPopup {
    let popup_size = popup_size.unwrap_or_else(|| size(px(150.), px(40.)));
    for placement in std::iter::once(requested)
        .chain(fallbacks.iter().copied())
        .chain([
            requested.opposite(),
            PopupPlacement::Bottom,
            PopupPlacement::Top,
            PopupPlacement::Right,
            PopupPlacement::Left,
        ])
    {
        let origin = placement.shift_cross_axis(
            placement.origin(target, popup_size, distance),
            popup_size,
            viewport,
        );
        if placement.fits(origin, popup_size, viewport) {
            return ResolvedPopup {
                placement,
                origin,
                anchor: placement.anchor_for(target, origin),
            };
        }
    }
    // Nothing fits completely. Keep the requested *axis* where possible and
    // pick the side with the most space instead of covering the target on the
    // requested side. The panel itself caps its size and scrolls internally.
    let margin = px(4.);
    let mut best = requested;
    let mut best_origin = requested.origin(target, popup_size, distance);
    let mut best_overflow = f32::INFINITY;
    for placement in ALL_PLACEMENTS {
        if placement.is_vertical() != requested.is_vertical() {
            continue;
        }
        let origin = placement.origin(target, popup_size, distance);
        let overflow = (margin - origin.x).max(px(0.))
            + (origin.x + popup_size.width - (viewport.width - margin)).max(px(0.))
            + (margin - origin.y).max(px(0.))
            + (origin.y + popup_size.height - (viewport.height - margin)).max(px(0.));
        let overflow = f32::from(overflow);
        if overflow < best_overflow {
            best_overflow = overflow;
            best = placement;
            best_origin = origin;
        }
    }
    let origin = point(
        best_origin.x.clamp(
            margin,
            (viewport.width - popup_size.width - margin).max(margin),
        ),
        best_origin.y.clamp(
            margin,
            (viewport.height - popup_size.height - margin).max(margin),
        ),
    );
    ResolvedPopup {
        placement: best,
        anchor: best.anchor_for(target, origin),
        origin,
    }
}

const ALL_PLACEMENTS: [PopupPlacement; 12] = [
    PopupPlacement::Top,
    PopupPlacement::TopStart,
    PopupPlacement::TopEnd,
    PopupPlacement::Bottom,
    PopupPlacement::BottomStart,
    PopupPlacement::BottomEnd,
    PopupPlacement::Left,
    PopupPlacement::LeftStart,
    PopupPlacement::LeftEnd,
    PopupPlacement::Right,
    PopupPlacement::RightStart,
    PopupPlacement::RightEnd,
];

/// Draws the ten-pixel popper arrow as a filled native path. `anchor` is the
/// target center on the popup's cross axis, in popup-local pixels; the arrow
/// slides along the edge to keep pointing at the target when the popup is
/// clamped or shifted away from it.
pub(crate) fn arrow(
    placement: PopupPlacement,
    popup_size: Size<Pixels>,
    color: u32,
    anchor: Pixels,
) -> AnyElement {
    let mut element = div().absolute().w(px(10.)).h(px(10.)).child(
        canvas(
            move |_, _, _| placement,
            move |_, placement, window, _| {
                let mut path = PathBuilder::fill();
                match placement {
                    PopupPlacement::Top | PopupPlacement::TopStart | PopupPlacement::TopEnd => {
                        path.move_to(point(px(0.), px(0.)));
                        path.line_to(point(px(10.), px(0.)));
                        path.line_to(point(px(5.), px(10.)));
                    }
                    PopupPlacement::Bottom
                    | PopupPlacement::BottomStart
                    | PopupPlacement::BottomEnd => {
                        path.move_to(point(px(0.), px(10.)));
                        path.line_to(point(px(10.), px(10.)));
                        path.line_to(point(px(5.), px(0.)));
                    }
                    PopupPlacement::Left | PopupPlacement::LeftStart | PopupPlacement::LeftEnd => {
                        path.move_to(point(px(0.), px(0.)));
                        path.line_to(point(px(0.), px(10.)));
                        path.line_to(point(px(10.), px(5.)));
                    }
                    PopupPlacement::Right
                    | PopupPlacement::RightStart
                    | PopupPlacement::RightEnd => {
                        path.move_to(point(px(10.), px(0.)));
                        path.line_to(point(px(10.), px(10.)));
                        path.line_to(point(px(0.), px(5.)));
                    }
                }
                path.close();
                if let Ok(path) = path.build() {
                    window.paint_path(path, rgb(color));
                }
            },
        )
        .size(px(10.)),
    );
    element = match placement {
        PopupPlacement::Top | PopupPlacement::TopStart | PopupPlacement::TopEnd => {
            element.bottom(px(-5.))
        }
        PopupPlacement::Bottom | PopupPlacement::BottomStart | PopupPlacement::BottomEnd => {
            element.top(px(-5.))
        }
        PopupPlacement::Left | PopupPlacement::LeftStart | PopupPlacement::LeftEnd => {
            element.right(px(-5.))
        }
        PopupPlacement::Right | PopupPlacement::RightStart | PopupPlacement::RightEnd => {
            element.left(px(-5.))
        }
    };
    let cross = if placement.is_vertical() {
        (anchor - px(5.)).clamp(px(6.), (popup_size.width - px(16.)).max(px(6.)))
    } else {
        (anchor - px(5.)).clamp(px(6.), (popup_size.height - px(16.)).max(px(6.)))
    };
    element = if placement.is_vertical() {
        element.left(cross)
    } else {
        element.top(cross)
    };
    element.into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placements_flip_and_align_start_end() {
        let target = Bounds::new(point(px(400.), px(300.)), size(px(100.), px(40.)));
        let viewport = size(px(800.), px(600.));
        let popup = size(px(150.), px(40.));
        let resolved =
            resolve_placement(PopupPlacement::Top, &[], target, Some(popup), viewport, 12.);
        assert_eq!(resolved.placement, PopupPlacement::Top);
        assert_eq!(resolved.origin, point(px(375.), px(248.)));
        assert_eq!(resolved.anchor, px(75.));
        let resolved = resolve_placement(
            PopupPlacement::LeftStart,
            &[],
            target,
            Some(popup),
            viewport,
            12.,
        );
        assert_eq!(resolved.placement, PopupPlacement::LeftStart);
        assert_eq!(resolved.origin, point(px(238.), px(280.)));
        assert_eq!(resolved.anchor, px(40.));
    }

    #[test]
    fn crowded_targets_use_the_opposite_side() {
        let target = Bounds::new(point(px(20.), px(20.)), size(px(80.), px(30.)));
        let viewport = size(px(320.), px(240.));
        let popup = size(px(150.), px(60.));
        let resolved =
            resolve_placement(PopupPlacement::Top, &[], target, Some(popup), viewport, 12.);
        assert_eq!(resolved.placement, PopupPlacement::Bottom);
        assert_eq!(resolved.origin, point(px(4.), px(62.)));
        assert_eq!(resolved.anchor, px(56.));
    }

    #[test]
    fn cross_axis_adjustment_preserves_the_requested_side() {
        let target = Bounds::new(point(px(12.), px(120.)), size(px(32.), px(24.)));
        let resolved = resolve_placement(
            PopupPlacement::Top,
            &[],
            target,
            Some(size(px(140.), px(48.))),
            size(px(320.), px(240.)),
            8.,
        );
        assert_eq!(resolved.placement, PopupPlacement::Top);
        assert_eq!(resolved.origin, point(px(4.), px(64.)));
        assert_eq!(resolved.anchor, px(24.));
    }

    #[test]
    fn oversize_popup_picks_the_roomiest_side_and_keeps_the_arrow_on_target() {
        // Neither above nor below has room for the 400 px popup.
        let target = Bounds::new(point(px(120.), px(90.)), size(px(80.), px(40.)));
        let viewport = size(px(320.), px(220.));
        let popup = size(px(120.), px(400.));
        let resolved = resolve_placement(
            PopupPlacement::Bottom,
            &[],
            target,
            Some(popup),
            viewport,
            4.,
        );
        assert!(resolved.placement.is_vertical());
        assert!(resolved.origin.y >= px(4.));
        // The arrow still points at the target center after clamping.
        assert_eq!(resolved.origin.x, px(100.));
        assert_eq!(resolved.anchor, px(60.));
    }
}
