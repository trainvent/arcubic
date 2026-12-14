use arcubic_gpui::{Button, Progress, Theme};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _, TestAppContext,
    Window, div, px, size,
};
use std::{cell::Cell, rc::Rc};

struct Controls {
    theme: Theme,
    value: Rc<Cell<f32>>,
    loading: Rc<Cell<bool>>,
    clicks: Rc<Cell<usize>>,
}
impl Render for Controls {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        div()
            .w(px(200.))
            .flex()
            .flex_col()
            .gap_4()
            .child(
                Button::new("save", self.theme.clone())
                    .label("Save")
                    .loading(self.loading.get())
                    .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
            )
            .child(
                Progress::new("progress", self.theme.clone())
                    .bar()
                    .value(self.value.get())
                    .loading(self.loading.get())
                    .accessibility_label("Download"),
            )
    }
}

#[gpui_kit::test]
fn controlled_progress_keeps_numeric_accessibility_when_motion_is_reduced(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.set_reduce_motion(true);
    });
    let value = Rc::new(Cell::new(0.));
    let loading = Rc::new(Cell::new(false));
    let mut view = None;
    let window = cx.open_window(size(px(400.), px(240.)), |window, cx| {
        let controls = cx.new(|_| Controls {
            theme: Theme::bundled().remove(0),
            value: value.clone(),
            loading: loading.clone(),
            clicks: Rc::new(Cell::new(0)),
        });
        view = Some(controls.clone());
        gpui_kit::base::Root::new(controls, window, cx)
    });
    let view = view.unwrap();
    for (input, expected, busy) in [
        (0., Some(0.), false),
        (37., Some(37.), false),
        (100., Some(100.), false),
        (f32::NAN, Some(0.), false),
        (f32::INFINITY, Some(100.), false),
        (42., None, true),
    ] {
        value.set(input);
        loading.set(busy);
        cx.update_window(window.into(), |_, window, cx| {
            view.update(cx, |_, cx| cx.notify());
            window.render_frame(cx);
            let progress = window.find("progress");
            assert_eq!(progress.role(), Some(gpui_kit::Role::ProgressIndicator));
            assert_eq!(progress.label(), Some("Download"));
            assert_eq!(progress.numeric_value(), expected);
            assert_eq!(progress.bounds().size.width, px(200.));
        })
        .unwrap();
    }
}

#[gpui_kit::test]
fn base_button_activates_from_pointer_and_keyboard_and_blocks_loading(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.set_reduce_motion(true);
    });
    let clicks = Rc::new(Cell::new(0));
    let loading = Rc::new(Cell::new(false));
    let mut view = None;
    let window = cx.open_window(size(px(400.), px(240.)), |window, cx| {
        let controls = cx.new(|_| Controls {
            theme: Theme::bundled().remove(1),
            value: Rc::new(Cell::new(50.)),
            loading: loading.clone(),
            clicks: clicks.clone(),
        });
        view = Some(controls.clone());
        gpui_kit::base::Root::new(controls, window, cx)
    });
    let view = view.unwrap();
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("save", cx);
        assert_eq!(clicks.get(), 1);
        window.press("tab", cx);
        window.press("space", cx);
        assert_eq!(clicks.get(), 2);
        loading.set(true);
        view.update(cx, |_, cx| cx.notify());
        window.render_frame(cx);
        assert_eq!(window.find("save").label(), Some("Save"));
        assert_eq!(window.find("save").disabled(), Some(true));
        window.click("save", cx);
        window.press("enter", cx);
        assert_eq!(clicks.get(), 2);
    })
    .unwrap();
}

#[test]
fn invalid_theme_input_is_reported() {
    let source = include_str!("../assets/arcubic.json");
    let mut data: serde_json::Value = serde_json::from_str(source).unwrap();
    data["themes"][0]["arcubic"]["refresh"]["route_svg"] = "broken path".into();
    assert!(Theme::from_json(&data.to_string()).is_err());
}
