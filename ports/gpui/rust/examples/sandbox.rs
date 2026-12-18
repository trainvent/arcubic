use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, IconName, Sizable as _, Theme, ThemeMode, ThemeRegistry,
    WindowExt as _,
    button::Button,
    checkbox::Checkbox,
    input::{Input, InputEvent, InputState},
    menu::{DropdownMenu as _, PopupMenuItem},
    progress::Progress,
    radio::RadioGroup,
    scroll::ScrollableElement as _,
    slider::{Slider, SliderEvent, SliderState},
    switch::Switch,
};
use gpui_kit::test::TestSupportExt as _;
use gpui_kit::*;
use std::{borrow::Cow, path::PathBuf, rc::Rc, sync::Arc};

const TITLE: &str = "Arcubic · Komponenten-Werkbank";
const THEME_DATA: &str = include_str!("../assets/arcubic.json");
const WINDOW_ORIGIN: (f32, f32) = (180., 120.);
const WINDOW_SIZE: (f32, f32) = (1000., 560.);
const MIN_WINDOW_SIZE: (f32, f32) = (760., 560.);
const FONT_UI: &str = "Chakra Petch";
const FONT_CODE: &str = "Geist Mono";
const FONT_STANDARD: &str = "DejaVu Sans";
const THEME_LABEL: &str = "Theme auswählen";
const ARCUBIC_LABEL: &str = "Arcubic";
const STANDARD_LABEL: &str = "Standard";
const LIGHT_LABEL: &str = "Hellen Modus einschalten";
const DARK_LABEL: &str = "Dunklen Modus einschalten";
const NAME_LABEL: &str = "Projektname";
const NAME_PLACEHOLDER: &str = "Ein neues Projekt";
const INITIAL_NAME: &str = "Mein Arbeitsbereich";
const SAVE_LABEL: &str = "Speichern";
const RESET_LABEL: &str = "Zurücksetzen";
const DISABLED_LABEL: &str = "Nicht verfügbar";
const SAVED_PREFIX: &str = "Gespeichert: ";
const NO_SAVE: &str = "Noch nicht gespeichert";
const ACTIONS_TITLE: &str = "Aktionen";
const INPUTS_TITLE: &str = "Eingabe und Auswahl";
const SELECTION_LABEL: &str = "Auswahl";
const CHOICE_LABELS: [&str; 2] = ["Persönlich", "Gemeinsam"];
const CHECK_LABEL: &str = "Änderungen merken";
const SWITCH_LABEL: &str = "Fokusmodus";
const MOTION_LABEL: &str = "Weniger Bewegung";
const LOADING_LABEL: &str = "Laden simulieren";
const PROGRESS_LABEL: &str = "Fortschritt";
const FEEDBACK_TITLE: &str = "Status und Fortschritt";
const INFO_LABEL: &str = "Vorschau-Info…";
const INFO_TITLE: &str = "Diese Werkbank";
const INFO_BODY: &str = "Alle Änderungen bleiben in dieser Vorschau. Es werden keine Projekte gespeichert oder übertragen.";
const PROGRESS_DEFAULT: f32 = 50.;
const PROGRESS_MAX: f32 = 100.;
const PROGRESS_STEP: f32 = 5.;

#[derive(Clone)]
struct StandardThemes {
    light: Rc<gpui_kit::component::ThemeConfig>,
    dark: Rc<gpui_kit::component::ThemeConfig>,
}
impl Global for StandardThemes {}
struct ArtworkThemes(Vec<arcubic_gpui::Theme>);
impl Global for ArtworkThemes {}

fn initialize(cx: &mut App) {
    gpui_kit::init(cx);
    if let Some(paths) = std::env::var_os("ARCUBIC_GPUI_FONTS") {
        let fonts = std::env::split_paths(&paths)
            .map(|path| Cow::Owned(std::fs::read(path).expect("read sandbox font")))
            .collect();
        cx.text_system()
            .add_fonts(fonts)
            .expect("load sandbox fonts");
    }
    cx.set_global(StandardThemes {
        light: cx.theme().light_theme.clone(),
        dark: cx.theme().dark_theme.clone(),
    });
    cx.set_global(ArtworkThemes(arcubic_gpui::Theme::bundled()));
    ThemeRegistry::global_mut(cx)
        .load_themes_from_str(THEME_DATA)
        .expect("load Arcubic theme");
    apply_theme(true, ThemeMode::Dark, cx);
}
fn apply_theme(arcubic: bool, mode: ThemeMode, cx: &mut App) {
    let (light, dark) = if arcubic {
        let themes = ThemeRegistry::global(cx).themes();
        (
            themes["Arcubic Light"].clone(),
            themes["Arcubic Dark"].clone(),
        )
    } else {
        let themes = cx.global::<StandardThemes>();
        (themes.light.clone(), themes.dark.clone())
    };
    let theme = Theme::global_mut(cx);
    theme.light_theme = light;
    theme.dark_theme = dark;
    Theme::change(mode, None, cx);
}
fn artwork(cx: &App) -> arcubic_gpui::Theme {
    cx.global::<ArtworkThemes>()
        .0
        .iter()
        .find(|theme| theme.is_dark() == cx.theme().mode.is_dark())
        .unwrap()
        .clone()
}
fn section(title: &'static str, cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_4()
        .p_5()
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().group_box)
        .child(div().text_lg().child(title))
}

struct Sandbox {
    arcubic: bool,
    name: Entity<InputState>,
    slider: Entity<SliderState>,
    remember: bool,
    focus: bool,
    choice: Option<usize>,
    loading: bool,
    saved: Option<SharedString>,
    _subscriptions: Vec<Subscription>,
}
impl Sandbox {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(NAME_PLACEHOLDER)
                .default_value(INITIAL_NAME)
        });
        let slider = cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(PROGRESS_MAX)
                .step(PROGRESS_STEP)
                .default_value(PROGRESS_DEFAULT)
        });
        let input_subscription = cx.subscribe_in(&name, window, |_, _, event, _, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });
        let slider_subscription = cx.subscribe(&slider, |_, _, event, cx| {
            if matches!(event, SliderEvent::Change(_)) {
                cx.notify();
            }
        });
        Self {
            arcubic: true,
            name,
            slider,
            remember: true,
            focus: false,
            choice: Some(0),
            loading: false,
            saved: None,
            _subscriptions: vec![input_subscription, slider_subscription],
        }
    }
    fn save(&mut self, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value();
        if !self.loading && !name.trim().is_empty() {
            self.saved = Some(name);
            cx.notify();
        }
    }
    fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.name
            .update(cx, |state, cx| state.set_value(INITIAL_NAME, window, cx));
        self.slider.update(cx, |state, cx| {
            state.set_value(PROGRESS_DEFAULT, window, cx)
        });
        self.remember = true;
        self.focus = false;
        self.choice = Some(0);
        self.loading = false;
        self.saved = None;
        cx.notify();
    }
    fn toolbar(&self, cx: &mut Context<Self>) -> Div {
        let view = cx.entity().downgrade();
        let arcubic = self.arcubic;
        let dark = cx.theme().mode.is_dark();
        let mode_label = if dark { LIGHT_LABEL } else { DARK_LABEL };
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .child(div().text_xl().child(TITLE))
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
                                Theme::change(
                                    if cx.theme().mode.is_dark() {
                                        ThemeMode::Light
                                    } else {
                                        ThemeMode::Dark
                                    },
                                    None,
                                    cx,
                                );
                            }),
                    ),
            )
    }
    fn actions(&self, cx: &mut Context<Self>) -> Div {
        let disabled = self.name.read(cx).value().trim().is_empty();
        let save = cx.listener(|this, _, _, cx| this.save(cx));
        let reset = cx.listener(|this, _, window, cx| this.reset(window, cx));
        let (save, reset, unavailable) = if self.arcubic {
            (
                arcubic_gpui::Button::new("save", artwork(cx))
                    .label(SAVE_LABEL)
                    .loading(self.loading)
                    .disabled(disabled)
                    .on_click(save)
                    .into_any_element(),
                arcubic_gpui::Button::new("reset", artwork(cx))
                    .label(RESET_LABEL)
                    .on_click(reset)
                    .into_any_element(),
                arcubic_gpui::Button::new("disabled-action", artwork(cx))
                    .label(DISABLED_LABEL)
                    .disabled(true)
                    .into_any_element(),
            )
        } else {
            (
                Button::new("save")
                    .label(SAVE_LABEL)
                    .loading(self.loading)
                    .disabled(disabled)
                    .on_click(save)
                    .into_any_element(),
                Button::new("reset")
                    .label(RESET_LABEL)
                    .on_click(reset)
                    .into_any_element(),
                Button::new("disabled-action")
                    .label(DISABLED_LABEL)
                    .disabled(true)
                    .into_any_element(),
            )
        };
        let status: SharedString = self
            .saved
            .as_ref()
            .map(|name| format!("{SAVED_PREFIX}{name}").into())
            .unwrap_or_else(|| NO_SAVE.into());
        section(ACTIONS_TITLE, cx)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(save)
                    .child(reset)
                    .child(unavailable),
            )
            .child(
                div()
                    .id("save-status")
                    .role(Role::Status)
                    .aria_label(status.clone())
                    .test_support()
                    .text_color(cx.theme().muted_foreground)
                    .child(status),
            )
            .child(
                Button::new("info")
                    .label(INFO_LABEL)
                    .on_click(|_, window, cx| {
                        window.open_dialog(cx, |dialog, _, _| {
                            dialog.title(INFO_TITLE).child(INFO_BODY)
                        });
                    }),
            )
    }
    fn inputs(&self, cx: &mut Context<Self>) -> Div {
        section(INPUTS_TITLE, cx)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(NAME_LABEL)
                    .child(Input::new(&self.name).id("project-name")),
            )
            .child(
                Checkbox::new("remember")
                    .label(CHECK_LABEL)
                    .checked(self.remember)
                    .on_change(cx.listener(|this, value, _, cx| {
                        this.remember = *value;
                        cx.notify();
                    })),
            )
            .child(
                Checkbox::new("disabled-check")
                    .label(DISABLED_LABEL)
                    .checked(true)
                    .disabled(true),
            )
            .child(
                Switch::new("focus-mode")
                    .label(SWITCH_LABEL)
                    .checked(self.focus)
                    .on_change(cx.listener(|this, value, _, cx| {
                        this.focus = *value;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(SELECTION_LABEL)
                    .child(
                        RadioGroup::new("choice")
                            .children(CHOICE_LABELS)
                            .selected_index(self.choice)
                            .on_change(cx.listener(|this, choice, _, cx| {
                                this.choice = Some(*choice);
                                cx.notify();
                            })),
                    ),
            )
    }
    fn feedback(&self, cx: &mut Context<Self>) -> Div {
        let value = self.slider.read(cx).value().start();
        let progress = if self.arcubic {
            arcubic_gpui::Progress::new("measured-progress", artwork(cx))
                .value(value)
                .loading(self.loading)
                .bar()
                .accessibility_label(PROGRESS_LABEL)
                .into_any_element()
        } else {
            Progress::new("measured-progress")
                .value(value)
                .loading(self.loading)
                .accessibility_label(PROGRESS_LABEL)
                .into_any_element()
        };
        let compact = if self.arcubic {
            div()
                .flex()
                .items_center()
                .gap_4()
                .child(arcubic_gpui::Spinner::new(artwork(cx)).large())
                .child(
                    arcubic_gpui::Progress::new("compact-progress", artwork(cx))
                        .value(value)
                        .large()
                        .accessibility_label(PROGRESS_LABEL),
                )
                .child(arcubic_gpui::RefreshIndicator::new(artwork(cx)).large())
                .into_any_element()
        } else {
            div()
                .child(gpui_kit::component::spinner::Spinner::new().large())
                .into_any_element()
        };
        section(FEEDBACK_TITLE, cx)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(PROGRESS_LABEL)
                    .child(div().font_family(FONT_CODE).child(format!("{value:.0} %"))),
            )
            .child(
                div()
                    .id("progress-slider")
                    .test_support()
                    .child(Slider::new(&self.slider).accessibility_label(PROGRESS_LABEL)),
            )
            .child(progress)
            .child(compact)
            .child(
                Checkbox::new("loading-mode")
                    .label(LOADING_LABEL)
                    .checked(self.loading)
                    .on_change(cx.listener(|this, value, _, cx| {
                        this.loading = *value;
                        cx.notify();
                    })),
            )
            .child(
                Checkbox::new("reduce-motion")
                    .label(MOTION_LABEL)
                    .checked(cx.reduce_motion())
                    .on_change(|value, _, cx| cx.set_reduce_motion(*value)),
            )
    }
}
impl Render for Sandbox {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .font_family(if self.arcubic { FONT_UI } else { FONT_STANDARD })
            .text_sm()
            .child(div().p_6().pb_0().child(self.toolbar(cx)))
            .child(
                div()
                    .id("sandbox-content")
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .p_6()
                            .pt_5()
                            .flex()
                            .items_start()
                            .gap_5()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap_5()
                                    .child(self.actions(cx))
                                    .child(self.feedback(cx)),
                            )
                            .child(div().flex_1().min_w_0().child(self.inputs(cx))),
                    )
                    .overflow_y_scrollbar(),
            )
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("--screenshots") {
        let out = PathBuf::from(
            args.next()
                .expect("--screenshots requires an output directory"),
        );
        std::fs::create_dir_all(&out).expect("create screenshot directory");
        let mut cx = HeadlessAppContext::with_platform(
            gpui_kit::platform::current_platform(true).text_system(),
            Arc::new(gpui_kit::assets::Assets),
            gpui_kit::platform::current_headless_renderer,
        );
        cx.update(|cx| {
            initialize(cx);
            cx.set_reduce_motion(true);
        });
        let window: AnyWindowHandle = cx
            .open_window(size(px(WINDOW_SIZE.0), px(WINDOW_SIZE.1)), |window, cx| {
                let view = cx.new(|cx| Sandbox::new(window, cx));
                cx.new(|cx| gpui_kit::base::Root::new(view, window, cx))
            })
            .expect("open screenshot window")
            .into();
        for (mode, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
            cx.update(|cx| Theme::change(mode, None, cx));
            cx.run_until_parked();
            cx.update_window(window, |_, window, cx| window.draw(cx).clear(cx))
                .unwrap();
            cx.capture_screenshot(window)
                .expect("capture native GPUI window")
                .save(out.join(format!("sandbox-{name}.png")))
                .expect("save screenshot");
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
                        point(px(WINDOW_ORIGIN.0), px(WINDOW_ORIGIN.1)),
                        size(px(WINDOW_SIZE.0), px(WINDOW_SIZE.1)),
                    ))),
                    window_min_size: Some(size(px(MIN_WINDOW_SIZE.0), px(MIN_WINDOW_SIZE.1))),
                    titlebar: Some(TitlebarOptions {
                        title: Some(TITLE.into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| Sandbox::new(window, cx)),
            )
            .detach_and_log_err(cx);
        });
}

#[cfg(test)]
mod checks {
    use super::*;
    use core::prelude::v1::test;
    use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};

    fn setup(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Sandbox>) {
        cx.update(|cx| {
            initialize(cx);
            cx.set_reduce_motion(true);
        });
        let mut content = None;
        let window = cx.open_window(size(px(WINDOW_SIZE.0), px(WINDOW_SIZE.1)), |window, cx| {
            let view = cx.new(|cx| Sandbox::new(window, cx));
            content = Some(view.clone());
            gpui_kit::base::Root::new(view, window, cx)
        });
        (window.into(), content.unwrap())
    }
    #[gpui_kit::test]
    fn edits_saves_and_rejects_empty_or_busy_submissions(cx: &mut TestAppContext) {
        let (window, view) = setup(cx);
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click("project-name", cx);
            window.press("secondary-a", cx);
            window.input("Meine Notizen", cx);
            window.click("save", cx);
            assert_eq!(view.read(cx).saved.as_deref(), Some("Meine Notizen"));
            assert_eq!(
                window.find("save-status").label(),
                Some("Gespeichert: Meine Notizen")
            );
            window.click("loading-mode", cx);
            assert_eq!(window.find("save").disabled(), Some(true));
            window.click("save", cx);
            assert_eq!(view.read(cx).saved.as_deref(), Some("Meine Notizen"));
            window.click("reset", cx);
            window.click("project-name", cx);
            window.press("secondary-a", cx);
            window.press("backspace", cx);
            assert_eq!(window.find("save").disabled(), Some(true));
            window.click("save", cx);
            assert!(view.read(cx).saved.is_none());
        })
        .unwrap();
    }
    #[gpui_kit::test]
    fn toggles_controls_and_changes_progress_through_keyboard(cx: &mut TestAppContext) {
        let (window, view) = setup(cx);
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click("remember", cx);
            assert!(!view.read(cx).remember);
            for _ in 0..24 {
                if window.find("remember").focused() == Some(true) {
                    break;
                }
                window.press("tab", cx);
            }
            assert_eq!(window.find("remember").focused(), Some(true));
            window.press("space", cx);
            assert!(view.read(cx).remember);
            window.click("disabled-check", cx);
            assert_eq!(window.find("disabled-check").checked(), Some(true));
            window.click("focus-mode", cx);
            assert!(view.read(cx).focus);
            window.click("progress-slider", cx);
            for _ in 0..24 {
                if window
                    .find_all_by_role(Role::Slider)
                    .iter()
                    .any(|slider| slider.focused() == Some(true))
                {
                    break;
                }
                window.press("tab", cx);
            }
            assert!(
                window
                    .find_all_by_role(Role::Slider)
                    .iter()
                    .any(|slider| slider.focused() == Some(true))
            );
            let before = view.read(cx).slider.read(cx).value().start();
            window.press("right", cx);
            assert!(view.read(cx).slider.read(cx).value().start() > before);
            window.click("appearance-toggle", cx);
            assert!(!cx.theme().mode.is_dark());
            assert_eq!(
                window.find("measured-progress").numeric_value(),
                Some(view.read(cx).slider.read(cx).value().start() as f64)
            );
        })
        .unwrap();
    }
    #[gpui_kit::test]
    fn compares_themes_without_resetting_edits(cx: &mut TestAppContext) {
        let (window, view) = setup(cx);
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click("remember", cx);
            window.click("theme-picker", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.within("popup-menu").click(1usize, cx);
            assert!(!view.read(cx).arcubic);
            assert!(!cx.theme().theme_name().contains(ARCUBIC_LABEL));
            assert!(!view.read(cx).remember);
        })
        .unwrap();
    }
    #[gpui_kit::test]
    fn closes_dialog_with_escape_and_keeps_controls_visible_when_resized(cx: &mut TestAppContext) {
        let (window, _) = setup(cx);
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click("info", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find_all_by_role(Role::Dialog).len(), 1);
            window.press("escape", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert!(window.find_all_by_role(Role::Dialog).is_empty());
        })
        .unwrap();
        cx.simulate_window_resize(window, size(px(MIN_WINDOW_SIZE.0), px(MIN_WINDOW_SIZE.1)));
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            for id in [
                "project-name",
                "save",
                "reset",
                "remember",
                "progress-slider",
                "reduce-motion",
            ] {
                let element = window.find(id);
                assert!(
                    element.visible(),
                    "{id} must remain visible at minimum window size"
                );
                assert!(element.bounds().right() <= px(MIN_WINDOW_SIZE.0));
                assert!(element.bounds().bottom() <= px(MIN_WINDOW_SIZE.1));
            }
        })
        .unwrap();
        cx.update(|cx| Theme::update(cx, |theme| theme.font_size = px(16.)));
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            for _ in 0..24 {
                if window.find("reduce-motion").focused() == Some(true) {
                    break;
                }
                window.press("tab", cx);
            }
            assert_eq!(window.find("reduce-motion").focused(), Some(true));
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            assert!(
                window.find("reduce-motion").visible(),
                "Keyboard traversal must reveal controls at larger font sizes"
            );
        })
        .unwrap();
    }
}
