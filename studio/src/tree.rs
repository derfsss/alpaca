//! The decision tree: a row for each level of the installer, level 1 at the top, and in it a box for each thing that can happen.
use crate::Studio;
use crate::react;
use alpaca::flow::Then;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Role, Sense, Shape, Stroke, WidgetInfo, pos2, vec2};

const BOX: egui::Vec2 = vec2(178.0, 46.0);
const GAP: f32 = 14.0;
const LEFT: f32 = 74.0;
const LINE: Color32 = Color32::from_rgb(0x42, 0x41, 0x5a);

/// Words in the middle of a box, on as many lines as they need.
fn words(p: &egui::Painter, r: Rect, t: &str, size: f32, c: Color32) {
    let mut job = egui::text::LayoutJob::simple(t.into(), FontId::proportional(size), c, r.width());
    job.halign = egui::Align::Center;
    job.wrap.max_rows = 2;
    let g = p.layout_job(job);
    p.galley(pos2(r.center().x, r.center().y - g.size().y / 2.0), g, c);
}
fn tip(p: &egui::Painter, at: Pos2) { p.add(Shape::convex_polygon(vec![at, at + vec2(-4.5, -7.0), at + vec2(4.5, -7.0)], LINE, Stroke::NONE)); }

impl Studio {
    pub fn tree(&mut self, ui: &mut egui::Ui) {
        let Some(p) = &self.project else { return };
        let levels = &p.preview.levels;
        react::title(ui, "Decision tree");
        // Sideways only the boxes move: which level it is can always be read.
        let most = levels.iter().map(|l| l.cases.len()).max().unwrap_or(1) as f32;
        let hidden = (LEFT + most * (BOX.x + GAP) + 24.0 - ui.available_width()).max(0.0);
        let id = ui.scope_id().with("sideways");
        let mut x = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0) - ui.input(|i| i.smooth_scroll_delta().x);
        ui.horizontal(|ui| {
            let r = ui.available_rect_before_wrap();
            let side = if hidden > 0.0 { 80.0 } else { 0.0 };
            react::at(ui, Rect::from_min_size(r.min + vec2(0.0, 3.0), vec2(r.width() - 128.0 - side, react::HIGH)), "about the tree", |ui| ui.add(egui::Label::new(egui::RichText::new("Everything that can happen in the installer. Point at a box to read about it, and click it to see the page.").weak()).truncate()));
            react::at(ui, Rect::from_min_size(pos2(r.right() - 118.0, r.top()), vec2(118.0, react::HIGH)), "close the tree", |ui| if react::press(ui, vec2(118.0, react::HIGH), "Close _tree", "", true).clicked() { self.viewing = false });
            if hidden > 0.0 {
                react::at(ui, Rect::from_min_size(pos2(r.right() - 198.0, r.top()), vec2(76.0, react::HIGH)), "sideways", |ui| ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for (t, name, step) in [("<", "More at the left", -1.0), (">", "More at the right", 1.0)] {
                        let on = if step < 0.0 { x > 0.0 } else { x < hidden };
                        if react::press(ui, vec2(36.0, react::HIGH), t, name, on).clicked() { x += step * (BOX.x + GAP) }
                    }
                }));
            }
            ui.allocate_space(vec2(r.width(), react::HIGH));
        });
        ui.add_space(4.0);
        let x = x.clamp(0.0, hidden);
        ui.data_mut(|d| d.insert_temp(id, x));
        let mut hit = None;
        let now = (self.step, if self.case.0 == self.step { self.case.1 } else { 0 });
        react::scroll(ui, "tree", true, false, |ui| {
            let stroke = Stroke::new(1.2, LINE);
            let high: f32 = levels.iter().map(|l| if l.question.is_empty() { 82.0 } else { 146.0 }).sum::<f32>() + 10.0;
            let (all, _) = ui.allocate_exact_size(vec2(ui.available_width(), high), Sense::hover());
            let seen = ui.clip_rect();
            let boxes = Rect::from_min_max(pos2(all.left() + LEFT - 4.0, seen.top()), seen.max);
            let main = all.left() - x + LEFT + BOX.x / 2.0;
            let mut y = all.top() + 6.0;
            for (n, l) in levels.iter().enumerate() {
                let top = y;
                ui.set_clip_rect(boxes);
                let place = |i: usize, y: f32| Rect::from_min_size(pos2(all.left() - x + LEFT + i as f32 * (BOX.x + GAP), y), BOX);
                if !l.question.is_empty() {
                    // What decides, and from there a line to each case.
                    let r = Rect::from_min_size(pos2(main - BOX.x / 2.0, y), vec2(BOX.x, 42.0));
                    let e = 14.0;
                    let shape = vec![r.left_center(), r.left_top() + vec2(e, 0.0), r.right_top() - vec2(e, 0.0), r.right_center(), r.right_bottom() - vec2(e, 0.0), r.left_bottom() + vec2(e, 0.0)];
                    ui.painter().add(Shape::convex_polygon(shape, Color32::from_rgb(0xff, 0xe8, 0xa8), stroke));
                    words(ui.painter(), r.shrink2(vec2(e, 1.0)), &l.question, react::SIZE - 0.7, react::TEXT);
                    let a = ui.interact(r, ui.scope_id().with(("question", n)), Sense::hover());
                    a.widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("Level {} asks: {}", n + 1, l.question)));
                    a.on_hover_ui(|ui| { ui.set_max_width(330.0); ui.label(egui::RichText::new(format!("Level {}, {}: {}", n + 1, l.title, l.question)).color(react::RED)); for c in &l.cases { ui.label(format!("- {}", c.name)); } });
                    y += 64.0;
                    let bar = y - 11.0;
                    ui.painter().vline(main, r.bottom()..=y, stroke);
                    ui.painter().hline(main..=place(l.cases.len() - 1, y).center().x, bar, stroke);
                    for i in 0..l.cases.len() { let x = place(i, y).center().x; ui.painter().vline(x, bar..=y - 5.0, stroke); tip(ui.painter(), pos2(x, y)) }
                }
                for (i, c) in l.cases.iter().enumerate() {
                    let r = place(i, y);
                    let a = ui.interact(r, ui.scope_id().with(("case", n, i)), Sense::click());
                    a.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("Level {}, {}: {}", n + 1, l.title, c.name)));
                    let fill = if !c.shown { react::WELL } else if (c.then == Then::End || c.then == Then::Back) && n + 1 < levels.len() { Color32::from_rgb(0xf4, 0xc8, 0xc0) } else if i == 0 { Color32::from_rgb(0xc4, 0xd8, 0xf6) } else { Color32::WHITE };
                    ui.painter().rect(r, 0.0, fill, if (n, i) == now || a.hovered() || a.has_focus() { Stroke::new(2.5, react::FILL) } else { stroke }, egui::StrokeKind::Inside);
                    let last = n + 1 == levels.len();
                    let then = match c.then { Then::Next if !c.shown => format!("left out, goes on with level {}", n + 2), Then::Next => format!("goes on with level {}", n + 2), Then::End if last => "the end".into(), Then::End => "the installer ends".into(), Then::Stay => "the same page again".into(), Then::Back => "back, or the installer ends".into() };
                    let name = if l.cases.len() == 1 { &l.title } else { &c.name };
                    words(ui.painter(), Rect::from_min_max(r.min + vec2(4.0, 2.0), r.max - vec2(4.0, 16.0)), name, react::SIZE, react::TEXT);
                    ui.painter().text(pos2(r.center().x, r.bottom() - 9.5), Align2::CENTER_CENTER, &then, FontId::proportional(10.5), Color32::from_gray(0x50));
                    let a = a.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_ui(|ui| {
                        ui.set_max_width(330.0);
                        ui.label(egui::RichText::new(format!("Level {}, {}: {}", n + 1, l.title, c.name)).color(react::RED));
                        ui.label(&c.about);
                        ui.label(egui::RichText::new(format!("Then: {then}.")).weak());
                    });
                    if a.clicked() { hit = Some((n, i)) }
                }
                ui.set_clip_rect(seen);
                ui.painter().text(pos2(all.left() + 2.0, top + 4.0), Align2::LEFT_TOP, format!("Level {}", n + 1), FontId::proportional(react::SIZE), react::RED);
                // Its title, as the user sees it, if the box has another name.
                if l.cases.len() > 1 { let r = Rect::from_min_size(pos2(all.left(), top + 20.0), vec2(LEFT - 6.0, 30.0)); let g = ui.painter().layout(l.title.clone(), FontId::proportional(react::SIZE - 1.0), react::TEXT, r.width()); ui.painter().galley(r.min + vec2(2.0, 0.0), g, react::TEXT); }
                y += BOX.y;
                ui.set_clip_rect(boxes);
                if n + 1 < levels.len() { ui.painter().vline(main, y..=y + 31.0, stroke); tip(ui.painter(), pos2(main, y + 36.0)) }
                y += 36.0;
            }
        });
        if let Some((n, i)) = hit { self.step = n; self.case = (n, i); self.scroll = 0.0; self.tree = false }
    }
}
