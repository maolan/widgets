use super::*;

impl<S: AppState> ControllerRollInteraction<S> {
    pub(super) fn draw_canvas(
        &self,
        state: &ControllerRollInteractionState,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        match state.mode {
            ControllerDragMode::None => return vec![],
            ControllerDragMode::Erasing { start, current, .. } => {
                let line = Path::line(start, current);
                frame.stroke(
                    &line,
                    canvas::Stroke::default()
                        .with_width(2.0)
                        .with_color(Color::from_rgba(1.0, 0.35, 0.28, 0.95)),
                );
            }
            ControllerDragMode::Drawing { start, current } => {
                let line = Path::line(start, current);
                frame.stroke(
                    &line,
                    canvas::Stroke::default()
                        .with_width(2.0)
                        .with_color(Color::from_rgba(0.98, 0.94, 0.2, 0.95)),
                );

                let lane = self.state.controller_snapshot().lane;
                let value_from_y = |y: f32| -> u16 {
                    if bounds.height <= f32::EPSILON {
                        return if matches!(
                            lane,
                            PianoControllerLane::Rpn | PianoControllerLane::Nrpn
                        ) {
                            8192
                        } else {
                            64
                        };
                    }
                    let t = (1.0 - (y / bounds.height)).clamp(0.0, 1.0);
                    match lane {
                        PianoControllerLane::Rpn | PianoControllerLane::Nrpn => {
                            (t * 16383.0).round().clamp(0.0, 16383.0) as u16
                        }
                        PianoControllerLane::MpePitchBend => {
                            (t * 16383.0).round().clamp(0.0, 16383.0) as u16
                        }
                        _ => (t * 127.0).round().clamp(0.0, 127.0) as u16,
                    }
                };
                let start_value = value_from_y(start.y);
                let current_value = value_from_y(current.y);
                let drag_right = current.x >= start.x;
                let x_offset = if drag_right { -24.0 } else { 8.0 };

                use crate::iced::widget::canvas::Text;
                frame.fill_text(Text {
                    content: start_value.to_string(),
                    position: Point::new(start.x + x_offset, (start.y - 6.0).max(0.0)),
                    color: Color::from_rgba(1.0, 0.96, 0.45, 0.95),
                    size: 11.0.into(),
                    ..Text::default()
                });
                frame.fill_text(Text {
                    content: current_value.to_string(),
                    position: Point::new(current.x + x_offset, (current.y - 6.0).max(0.0)),
                    color: Color::from_rgba(1.0, 0.96, 0.45, 0.95),
                    size: 11.0.into(),
                    ..Text::default()
                });
            }
            ControllerDragMode::Adjusting {
                target,
                start_y,
                start_value,
                current_y,
            } => {
                let app_state = self.state.controller_snapshot();
                let Some(roll) = app_state.roll.as_ref() else {
                    return vec![];
                };
                let pps = (self.pixels_per_sample * app_state.zoom_x).max(0.0001);
                let delta = ((start_y - current_y) / 4.0).round() as i16;
                let (preview_value, value_max, x) = match target {
                    ControllerAdjustTarget::Controller(idx) => {
                        let value =
                            (i32::from(start_value) + i32::from(delta)).clamp(0, 127) as u16;
                        let x = roll.controllers.get(idx).map(|c| c.sample as f32 * pps);
                        (value, 127.0, x)
                    }
                    ControllerAdjustTarget::Velocity(idx) => {
                        let value =
                            (i32::from(start_value) + i32::from(delta)).clamp(0, 127) as u16;
                        let x = roll.notes.get(idx).map(|n| n.start_sample as f32 * pps);
                        (value, 127.0, x)
                    }
                    ControllerAdjustTarget::Mpe {
                        note_index,
                        point_index,
                        lane,
                    } => {
                        let value_max = if matches!(lane, PianoControllerLane::MpePitchBend) {
                            16383
                        } else {
                            127
                        };
                        let value =
                            (i32::from(start_value) + i32::from(delta)).clamp(0, value_max) as u16;
                        let x = roll.notes.get(note_index).and_then(|n| {
                            let curve = match lane {
                                PianoControllerLane::MpePitchBend => &n.mpe.pitch_bend,
                                PianoControllerLane::MpePressure => &n.mpe.pressure,
                                PianoControllerLane::MpeTimbre => &n.mpe.timbre,
                                _ => return None,
                            };
                            curve.points.get(point_index).map(|p| {
                                (n.start_sample.saturating_add(p.sample_offset)) as f32 * pps
                            })
                        });
                        (value, value_max as f32, x)
                    }
                };
                let Some(x) = x else {
                    return vec![];
                };
                let old_stem_h = (bounds.height * (start_value as f32 / value_max)).max(1.0);
                let old_stem_y = bounds.height - old_stem_h;
                let erase_rect = Path::rectangle(
                    Point::new((x - 1.0).max(0.0), old_stem_y),
                    Size::new(5.0, old_stem_h),
                );
                frame.fill(&erase_rect, Color::from_rgba(0.16, 0.16, 0.18, 1.0));

                let stem_h = (bounds.height * (preview_value as f32 / value_max)).max(1.0);
                let stem_y = bounds.height - stem_h;
                let rect = Path::rectangle(Point::new(x, stem_y), Size::new(3.0, stem_h));
                frame.fill(&rect, Color::from_rgba(1.0, 0.85, 0.2, 0.95));

                use crate::iced::widget::canvas::Text;
                frame.fill_text(Text {
                    content: preview_value.to_string(),
                    position: Point::new(x + 6.0, (stem_y - 6.0).max(0.0)),
                    color: Color::from_rgba(1.0, 0.96, 0.45, 1.0),
                    size: 11.0.into(),
                    ..Text::default()
                });
            }
            ControllerDragMode::DraggingSysEx { current_x, .. } => {
                let line = Path::line(
                    Point::new(current_x.max(0.0), 0.0),
                    Point::new(current_x.max(0.0), bounds.height),
                );
                frame.stroke(
                    &line,
                    canvas::Stroke::default()
                        .with_width(2.0)
                        .with_color(Color::from_rgba(1.0, 0.5, 0.2, 0.95)),
                );
            }
        }
        vec![frame.into_geometry()]
    }
}
