//! Arcubic application components on GPUI Kit Base.
mod artwork;
mod button;
use artwork::{Artwork, Trace, bar, pixels, svg_route};
pub use button::{Button, Tone};
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Disableable, Icon, IconName, Selectable, Sizable, Size};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use serde::Deserialize;
use std::{rc::Rc, time::Duration};

const CURVE_SAMPLES: usize = 96;
const PERCENT: f32 = 100.;
const BUTTON_BEVEL_WIDTH: f32 = 2.;
const BUTTON_HOVER_LIGHTEN: f32 = 0.03;
const DISABLED_OPACITY: f32 = 0.5;
const BUNDLED_THEME: &str = include_str!("../assets/arcubic.json");

#[derive(Clone, Deserialize)]
struct Bevel {
    face: Hsla,
    high: Hsla,
    low: Hsla,
    accent_high: Hsla,
    accent_low: Hsla,
}
#[derive(Clone, Deserialize)]
struct LoaderStyle {
    view_box: [f32; 4],
    route: Vec<f32>,
    stroke_width: f32,
    fuse_ratio: f32,
    duration: f32,
}
#[derive(Clone, Deserialize)]
struct Frame {
    at: f32,
    opacity: f32,
    width: f32,
}
#[derive(Clone, Deserialize)]
struct FuseStyle {
    view_box: [f32; 4],
    stroke_width: f32,
    sizzle_length: f32,
    sizzle_color: Hsla,
    tip_color: Hsla,
    sizzle_duration: f32,
    tip_duration: f32,
    reduced_opacity: f32,
    frames: Vec<Frame>,
}
#[derive(Clone, Deserialize)]
struct RefreshStyle {
    view_box: [f32; 4],
    route_svg: String,
    stroke_width: f32,
    fuse_ratio: f32,
    arrow: Vec<f32>,
    duration: f32,
}
#[derive(Clone, Deserialize)]
struct BarStyle {
    background: Hsla,
    border_high: Hsla,
    border_low: Hsla,
    border_width: f32,
}
#[derive(Clone, Deserialize)]
struct Style {
    loader: LoaderStyle,
    fuse_progress: FuseStyle,
    refresh: RefreshStyle,
    progress_bar: BarStyle,
    bevel: Bevel,
}
#[derive(Deserialize)]
struct Variant {
    name: String,
    mode: String,
    colors: std::collections::BTreeMap<String, Hsla>,
    arcubic: Style,
}
#[derive(Deserialize)]
struct ThemeFile {
    themes: Vec<Variant>,
}

/// A validated Arcubic variant with shared artwork and palette data.
#[derive(Clone)]
pub struct Theme {
    data: Rc<Variant>,
    style: Rc<Style>,
    route: Rc<Vec<Point<f32>>>,
    refresh_route: Rc<Vec<Point<f32>>>,
}
impl Theme {
    /// Reads the variants from an Arcubic GPUI theme-set export.
    pub fn from_json(json: &str) -> Result<Vec<Self>, serde_json::Error> {
        let file: ThemeFile = serde_json::from_str(json)?;
        file.themes
            .into_iter()
            .map(|data| {
                for role in [
                    "foreground",
                    "muted.background",
                    "primary.background",
                    "primary.foreground",
                    "primary.hover.background",
                    "danger.background",
                    "danger.foreground",
                    "ring",
                    "progress_bar.background",
                ] {
                    if !data.colors.contains_key(role) {
                        return Err(serde_json::Error::io(std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            format!("missing Arcubic color {role}"),
                        )));
                    }
                }
                if data.arcubic.loader.route.len() < 4
                    || data.arcubic.loader.route.len() % 2 != 0
                    || data.arcubic.fuse_progress.frames.is_empty()
                {
                    return Err(serde_json::Error::io(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        "invalid Arcubic route or sizzle frames",
                    )));
                }
                let route = Rc::new(
                    data.arcubic
                        .loader
                        .route
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|p| point(p[0], p[1]))
                        .collect(),
                );
                let refresh_route = Rc::new(svg_route(&data.arcubic.refresh.route_svg)?);
                let style = Rc::new(data.arcubic.clone());
                Ok(Self {
                    data: Rc::new(data),
                    style,
                    route,
                    refresh_route,
                })
            })
            .collect()
    }
    /// The two variants generated from the repository's shared design tokens.
    pub fn bundled() -> Vec<Self> {
        Self::from_json(BUNDLED_THEME).expect("validated bundled Arcubic theme")
    }
    /// The variant's exported name.
    pub fn name(&self) -> &str {
        &self.data.name
    }
    /// Whether this is the dark variant.
    pub fn is_dark(&self) -> bool {
        self.data.mode == "dark"
    }
    fn color(&self, role: &str) -> Hsla {
        if role == "danger.hover.background" {
            *self
                .data
                .colors
                .get(role)
                .unwrap_or(&self.data.colors["danger.background"])
        } else {
            self.data.colors[role]
        }
    }
    fn style(&self) -> Rc<Style> {
        self.style.clone()
    }
    fn trace(&self, kind: Artwork, color: Option<Hsla>, size: Option<Size>) -> Trace {
        Trace {
            style: self.style(),
            route: if matches!(kind, Artwork::Refresh) {
                self.refresh_route.clone()
            } else {
                self.route.clone()
            },
            kind,
            color: Some(color.unwrap_or(self.color("progress_bar.background"))),
            size,
        }
    }
}

/// A continuous triangle tracer, stationary at its initial position under reduced motion.
#[derive(IntoElement)]
pub struct Spinner {
    theme: Theme,
    size: Size,
    color: Option<Hsla>,
}
impl Spinner {
    pub fn new(theme: Theme) -> Self {
        Self {
            theme,
            size: Size::default(),
            color: None,
        }
    }
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
}
impl Sizable for Spinner {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}
impl RenderOnce for Spinner {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.theme
            .trace(Artwork::Spinner, self.color, Some(self.size))
    }
}

/// The existing Arcubic sync trace with its leading arrow.
#[derive(IntoElement)]
pub struct RefreshIndicator {
    theme: Theme,
    size: Size,
    color: Option<Hsla>,
}
impl RefreshIndicator {
    pub fn new(theme: Theme) -> Self {
        Self {
            theme,
            size: Size::default(),
            color: None,
        }
    }
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
}
impl Sizable for RefreshIndicator {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}
impl RenderOnce for RefreshIndicator {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.theme
            .trace(Artwork::Refresh, self.color, Some(self.size))
    }
}

/// Layout of an Arcubic progress indicator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProgressVariant {
    Compact,
    Bar,
}

/// Controlled progress using Base's numeric accessibility and stable identity.
#[derive(IntoElement)]
pub struct Progress {
    id: ElementId,
    theme: Theme,
    variant: ProgressVariant,
    value: f32,
    loading: bool,
    size: Size,
    color: Option<Hsla>,
    label: Option<SharedString>,
    style: StyleRefinement,
}
impl Progress {
    pub fn new(id: impl Into<ElementId>, theme: Theme) -> Self {
        Self {
            id: id.into(),
            theme,
            variant: ProgressVariant::Compact,
            value: 0.,
            loading: false,
            size: Size::default(),
            color: None,
            label: None,
            style: StyleRefinement::default(),
        }
    }
    pub fn value(mut self, value: f32) -> Self {
        self.value = if value.is_nan() {
            0.
        } else {
            value.clamp(0., PERCENT)
        };
        self
    }
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
    pub fn bar(mut self) -> Self {
        self.variant = ProgressVariant::Bar;
        self
    }
    pub fn compact(mut self) -> Self {
        self.variant = ProgressVariant::Compact;
        self
    }
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}
impl Sizable for Progress {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}
impl Styled for Progress {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
impl RenderOnce for Progress {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let value = (!self.loading).then_some(self.value);
        let color = self
            .color
            .unwrap_or(self.theme.color("progress_bar.background"));
        let artwork = match self.variant {
            ProgressVariant::Compact => self
                .theme
                .trace(
                    value.map(Artwork::Progress).unwrap_or(Artwork::Spinner),
                    Some(color),
                    None,
                )
                .into_any_element(),
            ProgressVariant::Bar => bar(
                self.theme.style(),
                value,
                color,
                gpui_kit::base::LayoutDirection::global(cx).is_rtl(),
                cx.reduce_motion(),
            ),
        };
        let frame = gpui_kit::base::Progress::new(self.id)
            .value(self.value)
            .indeterminate(self.loading)
            .when_some(self.label, |frame, label| frame.accessibility_label(label))
            .relative()
            .map(|frame| match self.variant {
                ProgressVariant::Compact => frame.size(pixels(self.size)),
                ProgressVariant::Bar => frame.w_full().h(match self.size {
                    Size::XSmall => px(4.),
                    Size::Small => px(6.),
                    Size::Medium => px(8.),
                    Size::Large => px(10.),
                    Size::Size(s) => s,
                }),
            });
        gpui_kit::base::StyledExt::refine_style(frame, &self.style)
            .child(div().absolute().size_full().child(artwork))
    }
}
#[cfg(test)]
mod geometry_checks {
    use crate::artwork::segment;
    use core::prelude::v1::test;
    use gpui_kit::{Point, point};

    fn square() -> Vec<Point<f32>> {
        vec![
            point(0., 0.),
            point(10., 0.),
            point(10., 10.),
            point(0., 10.),
            point(0., 0.),
        ]
    }

    #[test]
    fn stretch_follows_corners() {
        assert_eq!(
            segment(&square(), 5., 15.),
            vec![point(5., 0.), point(10., 0.), point(10., 5.)]
        );
    }

    #[test]
    fn stretch_starts_with_only_the_initial_segment() {
        assert_eq!(
            segment(&square(), 0., 5.),
            vec![point(0., 0.), point(5., 0.)]
        );
    }

    #[test]
    fn stretch_wraps_past_the_end() {
        assert_eq!(
            segment(&square(), 35., 45.),
            vec![point(0., 5.), point(0., 0.), point(5., 0.)]
        );
    }
}
