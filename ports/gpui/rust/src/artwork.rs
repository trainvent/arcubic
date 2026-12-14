use super::*;
fn length(route: &[Point<f32>]) -> f32 {
    route
        .windows(2)
        .map(|p| (p[1].x - p[0].x).hypot(p[1].y - p[0].y))
        .sum()
}
pub(super) fn segment(route: &[Point<f32>], from: f32, to: f32) -> Vec<Point<f32>> {
    let mut result = Vec::new();
    let mut traveled = 0.;
    for pair in route.windows(2).cycle().take((route.len() - 1) * 2) {
        let distance = (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y);
        let end = traveled + distance;
        if end > from && traveled < to && distance > 0. {
            let at = |v: f32| {
                let t = ((v - traveled) / distance).clamp(0., 1.);
                point(
                    pair[0].x + (pair[1].x - pair[0].x) * t,
                    pair[0].y + (pair[1].y - pair[0].y) * t,
                )
            };
            if result.is_empty() {
                result.push(at(from));
            }
            result.push(at(to));
        }
        traveled = end;
        if traveled >= to {
            break;
        }
    }
    result
}
pub(super) fn svg_route(svg: &str) -> Result<Vec<Point<f32>>, serde_json::Error> {
    let mut points = Vec::new();
    let mut current = point(0., 0.);
    for part in svgtypes::SimplifyingPathParser::from(svg) {
        use svgtypes::SimplePathSegment::*;
        match part.map_err(|error| {
            serde_json::Error::io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                error.to_string(),
            ))
        })? {
            MoveTo { x, y } | LineTo { x, y } => {
                current = point(x as f32, y as f32);
                points.push(current);
            }
            CurveTo {
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => {
                let start = current;
                for step in 1..=CURVE_SAMPLES {
                    let t = step as f32 / CURVE_SAMPLES as f32;
                    let u = 1. - t;
                    points.push(point(
                        u * u * u * start.x
                            + 3. * u * u * t * x1 as f32
                            + 3. * u * t * t * x2 as f32
                            + t * t * t * x as f32,
                        u * u * u * start.y
                            + 3. * u * u * t * y1 as f32
                            + 3. * u * t * t * y2 as f32
                            + t * t * t * y as f32,
                    ));
                }
                current = point(x as f32, y as f32);
            }
            _ => {
                return Err(serde_json::Error::io(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "unsupported Arcubic segment",
                )));
            }
        }
    }
    Ok(points)
}
fn stroke(points: &[Point<f32>], width: f32, color: Hsla, window: &mut Window) {
    let Some((first, rest)) = points.split_first() else {
        return;
    };
    let mut path = PathBuilder::default().with_style(PathStyle::Stroke(StrokeOptions {
        line_width: width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    }));
    path.move_to(point(px(first.x), px(first.y)));
    for p in rest {
        path.line_to(point(px(p.x), px(p.y)));
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
#[derive(Clone, Copy)]
pub(super) enum Artwork {
    Spinner,
    Progress(f32),
    Refresh,
}
#[derive(IntoElement)]
pub(super) struct Trace {
    pub(super) style: Rc<Style>,
    pub(super) route: Rc<Vec<Point<f32>>>,
    pub(super) kind: Artwork,
    pub(super) color: Option<Hsla>,
    pub(super) size: Option<Size>,
}
impl Trace {
    fn canvas(&self, phase: f32, reduced: bool) -> impl IntoElement {
        let style = self.style.clone();
        let route = self.route.clone();
        let kind = self.kind;
        let color = self.color;
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let view = match kind {
                    Artwork::Spinner => style.loader.view_box,
                    Artwork::Progress(_) => style.fuse_progress.view_box,
                    Artwork::Refresh => style.refresh.view_box,
                };
                let scale = (bounds.size.width.as_f32() / view[2])
                    .min(bounds.size.height.as_f32() / view[3]);
                let offset = point(
                    bounds.origin.x.as_f32() + (bounds.size.width.as_f32() - view[2] * scale) / 2.,
                    bounds.origin.y.as_f32() + (bounds.size.height.as_f32() - view[3] * scale) / 2.,
                );
                let place = |p: Point<f32>| {
                    point(
                        offset.x + (p.x - view[0]) * scale,
                        offset.y + (p.y - view[1]) * scale,
                    )
                };
                let draw =
                    |points: Vec<Point<f32>>, width: f32, color: Hsla, window: &mut Window| {
                        stroke(
                            &points.into_iter().map(place).collect::<Vec<_>>(),
                            width * scale,
                            color,
                            window,
                        )
                    };
                let color = color.unwrap_or(window.text_style().color);
                let total = length(&route);
                match kind {
                    Artwork::Spinner => {
                        let start = phase * total;
                        draw(
                            segment(&route, start, start + style.loader.fuse_ratio * total),
                            style.loader.stroke_width,
                            color,
                            window,
                        );
                    }
                    Artwork::Progress(value) => {
                        let end = value / 100. * total;
                        let fuse = &style.fuse_progress;
                        draw(segment(&route, 0., end), fuse.stroke_width, color, window);
                        if value > 0. && value < 100. {
                            for (ratio, color, duration, reverse) in [
                                (1., fuse.sizzle_color, fuse.sizzle_duration, false),
                                (0.5, fuse.tip_color, fuse.tip_duration, true),
                            ] {
                                let time = (phase * sizzle_period(fuse) / duration).fract();
                                let time = if reverse { 1. - time } else { time };
                                let frame = fuse
                                    .frames
                                    .iter()
                                    .rev()
                                    .find(|f| f.at <= time)
                                    .unwrap_or(&fuse.frames[0]);
                                let width = if reduced {
                                    fuse.stroke_width
                                } else {
                                    frame.width
                                };
                                let opacity = if reduced {
                                    fuse.reduced_opacity
                                } else {
                                    frame.opacity
                                };
                                draw(
                                    segment(
                                        &route,
                                        (end - fuse.sizzle_length * total * ratio).max(0.),
                                        end,
                                    ),
                                    width,
                                    color.opacity(opacity),
                                    window,
                                );
                            }
                        }
                    }
                    Artwork::Refresh => {
                        let refresh = &style.refresh;
                        let start = phase * total;
                        let end = start + refresh.fuse_ratio * total;
                        draw(
                            segment(&route, start, end),
                            refresh.stroke_width,
                            color,
                            window,
                        );
                        let tip = segment(&route, (end % total - 1.).max(0.), end % total);
                        if let Some((last, rest)) = tip.split_last()
                            && let Some(before) = rest.last()
                        {
                            let angle = (last.y - before.y).atan2(last.x - before.x);
                            let (sin, cos) = angle.sin_cos();
                            let points: Vec<_> = refresh
                                .arrow
                                .as_chunks::<2>()
                                .0
                                .iter()
                                .map(|p| {
                                    place(point(
                                        last.x + p[0] * cos - p[1] * sin,
                                        last.y + p[0] * sin + p[1] * cos,
                                    ))
                                })
                                .collect();
                            if let Some(first) = points.first() {
                                let mut path = PathBuilder::fill();
                                path.move_to(point(px(first.x), px(first.y)));
                                for p in &points[1..] {
                                    path.line_to(point(px(p.x), px(p.y)));
                                }
                                path.close();
                                if let Ok(path) = path.build() {
                                    window.paint_path(path, color);
                                }
                            }
                        }
                    }
                }
            },
        )
        .size_full()
    }
}
fn sizzle_period(fuse: &FuseStyle) -> f32 {
    let a = (fuse.sizzle_duration * 1000.).round() as u64;
    let b = (fuse.tip_duration * 1000.).round() as u64;
    let (mut x, mut y) = (a, b);
    while y != 0 {
        (x, y) = (y, x % y);
    }
    (a / x * b) as f32 / 1000.
}
pub(super) fn pixels(size: Size) -> Pixels {
    match size {
        Size::XSmall => px(12.),
        Size::Small => px(14.),
        Size::Medium => px(16.),
        Size::Large => px(24.),
        Size::Size(s) => s,
    }
}
impl RenderOnce for Trace {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let reduced = cx.reduce_motion();
        let mut frame = div().flex_shrink_0().size_full();
        if let Some(size) = self.size {
            frame = frame.size(pixels(size));
        }
        let duration = match self.kind {
            Artwork::Spinner => self.style.loader.duration,
            Artwork::Refresh => self.style.refresh.duration,
            Artwork::Progress(_) => sizzle_period(&self.style.fuse_progress),
        };
        let animate = !reduced && !matches!(self.kind,Artwork::Progress(v) if v<=0. || v>=100.);
        if animate {
            frame
                .with_animation(
                    "arcubic-trace",
                    Animation::new(Duration::from_secs_f32(duration)).repeat(),
                    move |frame, phase| frame.child(self.canvas(phase, false)),
                )
                .into_any_element()
        } else {
            frame.child(self.canvas(0., reduced)).into_any_element()
        }
    }
}
pub(super) fn bar(
    style: Rc<Style>,
    value: Option<f32>,
    color: Hsla,
    rtl: bool,
    reduced: bool,
) -> AnyElement {
    let duration = style.loader.duration;
    let render = move |phase: f32| {
        let style = style.clone();
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let b = &style.progress_bar;
                let border = px(b.border_width);
                window.paint_quad(fill(bounds, b.background));
                window.paint_quad(fill(
                    Bounds::new(bounds.origin, size(bounds.size.width, border)),
                    b.border_high,
                ));
                window.paint_quad(fill(
                    Bounds::new(bounds.origin, size(border, bounds.size.height)),
                    b.border_high,
                ));
                window.paint_quad(fill(
                    Bounds::new(
                        point(bounds.left(), bounds.bottom() - border),
                        size(bounds.size.width, border),
                    ),
                    b.border_low,
                ));
                window.paint_quad(fill(
                    Bounds::new(
                        point(bounds.right() - border, bounds.top()),
                        size(border, bounds.size.height),
                    ),
                    b.border_low,
                ));
                let inner = bounds.size.width - border * 2.;
                let (start, share) = match value {
                    Some(v) => (0., v / 100.),
                    None if reduced => (0.325, 0.35),
                    None => (phase * 1.35 - 0.35, 0.35),
                };
                let left = start.clamp(0., 1.);
                let right = (start + share).clamp(0., 1.);
                let x = if rtl { 1. - right } else { left };
                window.paint_quad(fill(
                    Bounds::new(
                        point(bounds.left() + border + inner * x, bounds.top() + border),
                        size(
                            inner * (right - left),
                            (bounds.size.height - border * 2.).max(px(0.)),
                        ),
                    ),
                    color,
                ));
            },
        )
        .size_full()
    };
    if value.is_none() && !reduced {
        div()
            .size_full()
            .with_animation(
                "arcubic-bar",
                Animation::new(Duration::from_secs_f32(duration)).repeat(),
                move |frame, phase| frame.child(render(phase)),
            )
            .into_any_element()
    } else {
        render(0.).into_any_element()
    }
}
