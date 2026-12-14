use super::*;
use gpui_kit::base::StyledExt as _;
use gpui_kit::prelude::FluentBuilder as _;
/// Semantic role of a framed action.
#[derive(Clone, Copy, Debug, Default)]
#[non_exhaustive]
pub enum Tone {
    #[default]
    Plain,
    Primary,
    Danger,
}

/// Application-owned Arcubic button. Base owns pointer, keyboard, focus and disabled behavior.
#[derive(IntoElement)]
pub struct Button {
    base: gpui_kit::base::Button,
    theme: Theme,
    tone: Tone,
    label: Option<SharedString>,
    icon: Option<Icon>,
    tooltip: Option<SharedString>,
    loading: bool,
    disabled: bool,
    selected: bool,
    open: bool,
    caret: bool,
    quiet: bool,
    size: Size,
}
impl Button {
    pub fn new(id: impl Into<ElementId>, theme: Theme) -> Self {
        Self {
            base: gpui_kit::base::Button::new(id),
            theme,
            tone: Tone::Plain,
            label: None,
            icon: None,
            tooltip: None,
            loading: false,
            disabled: false,
            selected: false,
            open: false,
            caret: false,
            quiet: false,
            size: Size::default(),
        }
    }
    pub fn ghost(mut self) -> Self {
        self.quiet = true;
        self
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
    pub fn dropdown_caret(mut self, caret: bool) -> Self {
        self.caret = caret;
        self
    }
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.base = self.base.on_click(handler);
        self
    }
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.base = self.base.track_focus(focus);
        self
    }
    pub fn tab_stop(mut self, stop: bool) -> Self {
        self.base = self.base.tab_stop(stop);
        self
    }
}
impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}
impl InteractiveElement for Button {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}
impl Disableable for Button {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
impl Selectable for Button {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    fn is_selected(&self) -> bool {
        self.selected
    }
    fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
    fn is_open(&self) -> bool {
        self.open
    }
}
impl Sizable for Button {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}
impl DropdownMenu for Button {}

fn bevel_edges(high: Hsla, low: Hsla) -> Vec<BoxShadow> {
    [(high, BUTTON_BEVEL_WIDTH), (low, -BUTTON_BEVEL_WIDTH)]
        .into_iter()
        .map(|(color, offset)| BoxShadow {
            color,
            offset: point(px(offset), px(offset)),
            blur_radius: px(0.),
            spread_radius: px(0.),
            inset: true,
        })
        .collect()
}
impl RenderOnce for Button {
    fn render(mut self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let instance_style = std::mem::take(self.base.style());
        let theme = &self.theme;
        let bevel = &theme.data.arcubic.bevel;
        let (mut fill, foreground, mut hover, high, low) = match self.tone {
            Tone::Plain => (
                bevel.face,
                theme.color("foreground"),
                Hsla {
                    l: (bevel.face.l + BUTTON_HOVER_LIGHTEN).min(1.),
                    ..bevel.face
                },
                bevel.high,
                bevel.low,
            ),
            Tone::Primary => (
                theme.color("primary.background"),
                theme.color("primary.foreground"),
                theme.color("primary.hover.background"),
                bevel.accent_high,
                bevel.accent_low,
            ),
            Tone::Danger => (
                theme.color("danger.background"),
                theme.color("danger.foreground"),
                theme.color("danger.hover.background"),
                bevel.high,
                bevel.low,
            ),
        };
        if self.quiet {
            fill = fill.opacity(0.);
            hover = theme.color("muted.background");
        }
        let selected = self.selected || self.open;
        let disabled = self.disabled || self.loading;
        let raised = if self.quiet {
            vec![]
        } else {
            bevel_edges(high, low)
        };
        let pressed = if self.quiet {
            vec![]
        } else {
            bevel_edges(low, high)
        };
        let ring = theme.color("ring");
        let icon_size = match self.size {
            Size::XSmall => px(12.),
            Size::Small => px(14.),
            _ => px(16.),
        };
        let label = self.label.clone().or(self.tooltip.clone());
        let icon_only = self.label.is_none();
        let content = div()
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .min_w_0()
            .when(self.loading, |content| {
                content.child(
                    Spinner::new(self.theme.clone())
                        .with_size(icon_size)
                        .when(!matches!(self.tone, Tone::Plain), |spinner| {
                            spinner.color(foreground)
                        }),
                )
            })
            .when_some(self.icon.filter(|_| !self.loading), |content, icon| {
                content.child(icon.with_size(icon_size))
            })
            .when_some(self.label, |content, label| {
                content.child(div().min_w_0().text_ellipsis().child(label))
            })
            .when(self.caret, |content| {
                content.child(Icon::new(IconName::ChevronDown).with_size(icon_size))
            });
        self.base
            .disabled(disabled)
            .selected(selected)
            .when_some(label, |button, label| button.accessibility_label(label))
            .cursor_default()
            .flex_shrink_0()
            .bg(fill)
            .text_color(foreground)
            .rounded_none()
            .border_0()
            .text_sm()
            .map(|button| match self.size {
                Size::XSmall => button.h_5().when(icon_only, |b| b.w_5()).px_1(),
                Size::Small => button.h_6().when(icon_only, |b| b.w_6()).px_2(),
                Size::Medium | Size::Large => button.h_8().when(icon_only, |b| b.w_8()).px_2p5(),
                Size::Size(s) => button.h(s).when(icon_only, |b| b.w(s)).px(s * 0.2),
            })
            .shadow(if selected { pressed.clone() } else { raised })
            .hover(move |style| style.bg(hover))
            .active(move |style| style.bg(fill).shadow(pressed))
            .styles(|styles| {
                styles.disabled(|style| {
                    style
                        .opacity(DISABLED_OPACITY)
                        .shadow(Vec::<BoxShadow>::new())
                })
            })
            .focus_visible(move |style| {
                style.shadow(vec![BoxShadow {
                    color: ring,
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(0.),
                    spread_radius: px(2.),
                    inset: false,
                }])
            })
            .when_some(self.tooltip, |button, tooltip| {
                button.tooltip(move |window, cx| Tooltip::new(tooltip.clone()).build(window, cx))
            })
            .refine_style(&instance_style)
            .child(content)
    }
}
