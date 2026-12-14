use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, Theme, ThemeMode, ThemeRegistry,
    button::Button,
    menu::{DropdownMenu as _, PopupMenuItem},
    progress::{Progress, ProgressCircle},
    spinner::Spinner,
};
use gpui_kit::*;
use std::{path::PathBuf, rc::Rc, sync::Arc};

const THEME: &str = include_str!("../assets/arcubic.json");
const VALUES: [f32; 5] = [0., 25., 50., 75., 100.];
const WINDOW_SIZE: (f32, f32) = (800., 720.);
const ARCUBIC_LABEL: &str = "Arcubic";
const STANDARD_LABEL: &str = "Standard";
const THEME_LABEL: &str = "Theme auswählen";
const LIGHT_LABEL: &str = "Hellen Modus einschalten";
const DARK_LABEL: &str = "Dunklen Modus einschalten";

#[derive(Clone)]
struct Defaults {
    light: Rc<gpui_kit::component::ThemeConfig>,
    dark: Rc<gpui_kit::component::ThemeConfig>,
}
impl Global for Defaults {}
struct ArtworkThemes {
    light: arcubic_gpui::Theme,
    dark: arcubic_gpui::Theme,
}
impl Global for ArtworkThemes {}
fn artwork(cx: &App) -> arcubic_gpui::Theme {
    let t = cx.global::<ArtworkThemes>();
    if cx.theme().mode.is_dark() {
        t.dark.clone()
    } else {
        t.light.clone()
    }
}
fn initialize(cx: &mut App) {
    gpui_kit::init(cx);
    cx.set_global(Defaults {
        light: cx.theme().light_theme.clone(),
        dark: cx.theme().dark_theme.clone(),
    });
    let variants = arcubic_gpui::Theme::bundled();
    cx.set_global(ArtworkThemes {
        light: variants.iter().find(|t| !t.is_dark()).unwrap().clone(),
        dark: variants.iter().find(|t| t.is_dark()).unwrap().clone(),
    });
    ThemeRegistry::global_mut(cx)
        .load_themes_from_str(THEME)
        .unwrap();
    apply_theme(true, ThemeMode::Dark, cx);
}
fn spinner(arcubic: bool, at: Pixels, cx: &App) -> AnyElement {
    if arcubic {
        arcubic_gpui::Spinner::new(artwork(cx))
            .with_size(at)
            .into_any_element()
    } else {
        Spinner::new().with_size(at).into_any_element()
    }
}
fn progress(
    id: impl Into<ElementId>,
    arcubic: bool,
    value: Option<f32>,
    bar: bool,
    cx: &App,
) -> AnyElement {
    let id = id.into();
    if arcubic {
        let progress = arcubic_gpui::Progress::new(id, artwork(cx))
            .value(value.unwrap_or(0.))
            .loading(value.is_none())
            .accessibility_label("Fortschritt");
        if bar {
            progress.bar().into_any_element()
        } else {
            progress.with_size(px(48.)).into_any_element()
        }
    } else if bar {
        Progress::new(id)
            .value(value.unwrap_or(0.))
            .loading(value.is_none())
            .accessibility_label("Fortschritt")
            .into_any_element()
    } else {
        ProgressCircle::new(id)
            .value(value.unwrap_or(0.))
            .loading(value.is_none())
            .with_size(px(64.))
            .accessibility_label("Fortschritt")
            .into_any_element()
    }
}
fn refresh(arcubic: bool, at: Pixels, cx: &App) -> AnyElement {
    if arcubic {
        arcubic_gpui::RefreshIndicator::new(artwork(cx))
            .with_size(at)
            .into_any_element()
    } else {
        Spinner::new()
            .icon(IconName::RefreshCw)
            .with_size(at)
            .into_any_element()
    }
}
fn save_button(arcubic: bool, cx: &App) -> AnyElement {
    if arcubic {
        arcubic_gpui::Button::new("save", artwork(cx))
            .label("Speichern")
            .loading(true)
            .into_any_element()
    } else {
        Button::new("save")
            .label("Speichern")
            .loading(true)
            .into_any_element()
    }
}
fn apply_theme(arcubic: bool, mode: ThemeMode, cx: &mut App) {
    let (light, dark) = if arcubic {
        let themes = ThemeRegistry::global(cx).themes();
        (
            themes["Arcubic Light"].clone(),
            themes["Arcubic Dark"].clone(),
        )
    } else {
        let d = cx.global::<Defaults>();
        (d.light.clone(), d.dark.clone())
    };
    let theme = Theme::global_mut(cx);
    theme.light_theme = light;
    theme.dark_theme = dark;
    Theme::change(mode, None, cx);
}
struct Preview {
    arcubic: bool,
    value: f32,
}
impl Render for Preview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().downgrade();
        let arcubic = self.arcubic;
        let dark = cx.theme().mode.is_dark();
        let mode_label = if dark { LIGHT_LABEL } else { DARK_LABEL };
        div()
            .size_full()
            .p_6()
            .flex()
            .flex_col()
            .gap_4()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .font_family("DejaVu Sans")
            .child("Ladeanzeigen – Theme-Vorschau")
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new("theme-picker")
                            .label(if arcubic {
                                ARCUBIC_LABEL
                            } else {
                                STANDARD_LABEL
                            })
                            .accessibility_label(THEME_LABEL)
                            .dropdown_caret(true)
                            .w_40()
                            .dropdown_menu(move |menu, _, _| {
                                let arcubic_view = view.clone();
                                let standard_view = view.clone();
                                menu.item(
                                    PopupMenuItem::new(ARCUBIC_LABEL).checked(arcubic).on_click(
                                        move |_, _, cx| {
                                            let _ = arcubic_view.update(cx, |this, cx| {
                                                this.arcubic = true;
                                                apply_theme(true, cx.theme().mode, cx);
                                                cx.notify();
                                            });
                                        },
                                    ),
                                )
                                .item(
                                    PopupMenuItem::new(STANDARD_LABEL)
                                        .checked(!arcubic)
                                        .on_click(move |_, _, cx| {
                                            let _ = standard_view.update(cx, |this, cx| {
                                                this.arcubic = false;
                                                apply_theme(false, cx.theme().mode, cx);
                                                cx.notify();
                                            });
                                        }),
                                )
                            }),
                    )
                    .child(
                        Button::new("appearance-toggle")
                            .icon(if dark { IconName::Sun } else { IconName::Moon })
                            .accessibility_label(mode_label)
                            .tooltip(mode_label)
                            .on_click(|_, _, cx| {
                                let mode = if cx.theme().mode.is_dark() {
                                    ThemeMode::Light
                                } else {
                                    ThemeMode::Dark
                                };
                                Theme::change(mode, None, cx);
                            }),
                    ),
            )
            .child("Spinner")
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(spinner(self.arcubic, px(40.), cx))
                    .child(save_button(self.arcubic, cx)),
            )
            .child("Fortschritt")
            .child(
                div()
                    .flex()
                    .gap_6()
                    .children(VALUES.into_iter().enumerate().map(|(i, value)| {
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(progress(
                                ("sample", i),
                                self.arcubic,
                                Some(value),
                                false,
                                cx,
                            ))
                            .child(format!("{value:.0} %"))
                    })),
            )
            .child(div().flex_shrink_0().child(progress(
                "measured",
                self.arcubic,
                Some(self.value),
                true,
                cx,
            )))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .children(VALUES.into_iter().enumerate().map(|(i, value)| {
                        Button::new(("value", i))
                            .label(format!("{value:.0} %"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.value = value;
                                cx.notify();
                            }))
                    })),
            )
            .child("Fortschritt ohne Messwert")
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(progress("unknown-compact", self.arcubic, None, false, cx))
                    .child(div().flex_1().child(progress(
                        "unknown-bar",
                        self.arcubic,
                        None,
                        true,
                        cx,
                    ))),
            )
            .child("Refresh")
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(refresh(self.arcubic, px(40.), cx))
                    .child(refresh(self.arcubic, px(64.), cx)),
            )
            .child(
                Button::new("reduced")
                    .label(if cx.reduce_motion() {
                        "Bewegung einschalten"
                    } else {
                        "Weniger Bewegung"
                    })
                    .on_click(|_, _, cx| cx.set_reduce_motion(!cx.reduce_motion())),
            )
    }
}
fn main() {
    if std::env::args().any(|a| a == "--screenshots") {
        let out = std::env::args()
            .nth(2)
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::temp_dir().join("arcubic-gpui-preview"));
        std::fs::create_dir_all(&out).unwrap();
        let mut cx = HeadlessAppContext::with_platform(
            gpui_kit::platform::current_platform(true).text_system(),
            Arc::new(gpui_kit::assets::Assets),
            gpui_kit::platform::current_headless_renderer,
        );
        cx.update(|cx| {
            initialize(cx);
            cx.set_reduce_motion(true);
        });
        for arcubic in [true, false] {
            cx.update(|cx| apply_theme(arcubic, ThemeMode::Light, cx));
            let window: AnyWindowHandle = cx
                .open_window(size(px(WINDOW_SIZE.0), px(WINDOW_SIZE.1)), |_, cx| {
                    cx.new(|_| Preview {
                        arcubic,
                        value: 50.,
                    })
                })
                .unwrap()
                .into();
            for (mode, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
                cx.update(|cx| Theme::change(mode, None, cx));
                cx.run_until_parked();
                cx.update_window(window, |_, window, cx| window.draw(cx).clear(cx))
                    .unwrap();
                let family = if arcubic { "" } else { "standard-" };
                cx.capture_screenshot(window)
                    .unwrap()
                    .save(out.join(format!("theme-indicator-{family}{name}.png")))
                    .unwrap();
            }
        }
        return;
    }
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            initialize(cx);
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        point(px(180.), px(120.)),
                        size(px(WINDOW_SIZE.0), px(WINDOW_SIZE.1)),
                    ))),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Ladeanzeigen – Theme-Vorschau".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                cx,
                |_, cx| {
                    cx.new(|_| Preview {
                        arcubic: true,
                        value: 50.,
                    })
                },
            )
            .detach_and_log_err(cx);
        });
}

#[cfg(test)]
mod toolbar_check {
    use super::*;
    use core::prelude::v1::test;
    use gpui_kit::test::TestWindowExt as _;

    #[gpui_kit::test]
    fn switches_theme_and_appearance_without_reopening(cx: &mut TestAppContext) {
        cx.update(|cx| {
            initialize(cx);
            cx.set_reduce_motion(true);
        });
        let mut content = None;
        let window = cx.open_window(size(px(WINDOW_SIZE.0), px(WINDOW_SIZE.1)), |window, cx| {
            let view = cx.new(|_| Preview {
                arcubic: true,
                value: 50.,
            });
            content = Some(view.clone());
            gpui_kit::base::Root::new(view, window, cx)
        });
        let content = content.unwrap();
        cx.update_window(window.into(), |_, window, cx| {
            window.render_frame(cx);
            window.click("theme-picker", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window.into(), |_, window, cx| {
            window.render_frame(cx);
            window.within("popup-menu").click(1usize, cx);
            assert!(!content.read(cx).arcubic);
            assert!(!cx.theme().theme_name().contains("Arcubic"));
        })
        .unwrap();
        let before = cx.update(|cx| cx.theme().mode);
        cx.update_window(window.into(), |_, window, cx| {
            window.click("appearance-toggle", cx);
            assert_ne!(cx.theme().mode, before);
            window.click("theme-picker", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window.into(), |_, window, cx| {
            window.render_frame(cx);
            window.within("popup-menu").click(0usize, cx);
            assert!(content.read(cx).arcubic);
            assert!(cx.theme().theme_name().contains("Arcubic"));
            assert_ne!(
                cx.theme().mode,
                before,
                "changing the theme must preserve the chosen appearance"
            );
        })
        .unwrap();
    }
}
