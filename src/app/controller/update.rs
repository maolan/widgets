use super::*;

impl<S: AppState> Program<Message> for ControllerRollInteraction<S> {
    type State = ControllerRollInteractionState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<CanvasAction<Message>> {
        let app_state = self.state.controller_snapshot();
        let roll = app_state.roll.as_ref()?;
        let lane = app_state.lane;
        let selected_row = match lane {
            PianoControllerLane::Controller => Some(usize::from(
                127_u8.saturating_sub(app_state.controller_kind),
            )),
            PianoControllerLane::Rpn => PIANO_RPN_KIND_ALL
                .iter()
                .position(|kind| *kind == app_state.rpn_kind),
            PianoControllerLane::Nrpn => PIANO_NRPN_KIND_ALL
                .iter()
                .position(|kind| *kind == app_state.nrpn_kind),
            PianoControllerLane::Velocity => None,
            PianoControllerLane::SysEx => None,
            PianoControllerLane::MpePitchBend
            | PianoControllerLane::MpePressure
            | PianoControllerLane::MpeTimbre => None,
        };
        let controllers = &roll.controllers;
        let sysexes = &roll.sysexes;
        let notes = &roll.notes;
        let clip_len = roll.clip_length_samples;
        let zoom_x = app_state.zoom_x;
        let pps = (self.pixels_per_sample * zoom_x).max(0.0001);
        let row_h = (bounds.height / controller_lane_line_count(lane).max(1) as f32).max(1.0);

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if !(cfg!(target_os = "macos") && (app_state.control || app_state.alt)) =>
            {
                let position = cursor.position_in(bounds)?;
                if matches!(lane, PianoControllerLane::SysEx) {
                    if let Some(index) = self.sysex_at_position(position, pps, sysexes) {
                        let now = Instant::now();
                        let double_click = state
                            .last_sysex_click
                            .map(|(last_idx, last_time)| {
                                last_idx == index
                                    && now.duration_since(last_time) <= Duration::from_millis(350)
                            })
                            .unwrap_or(false);
                        state.last_sysex_click = Some((index, now));
                        if double_click {
                            state.mode = ControllerDragMode::None;
                            return Some(
                                CanvasAction::publish(Message::PianoSysExOpenEditor(Some(index)))
                                    .and_capture(),
                            );
                        }
                        let original_sample = sysexes.get(index).map(|s| s.sample).unwrap_or(0);
                        state.mode = ControllerDragMode::DraggingSysEx {
                            index,
                            original_sample,
                            start_x: position.x,
                            current_x: position.x,
                        };
                        return Some(
                            CanvasAction::publish(Message::PianoSysExSelect(Some(index)))
                                .and_capture(),
                        );
                    }
                    state.last_sysex_click = None;
                }
                let target: Option<(ControllerAdjustTarget, u16)> =
                    if matches!(lane, PianoControllerLane::Velocity) {
                        self.velocity_note_at_position(position, row_h, pps, notes)
                            .and_then(|idx| notes.get(idx).map(|n| (idx, n.velocity)))
                            .map(|(idx, velocity)| {
                                (ControllerAdjustTarget::Velocity(idx), u16::from(velocity))
                            })
                    } else if matches!(
                        lane,
                        PianoControllerLane::MpePitchBend
                            | PianoControllerLane::MpePressure
                            | PianoControllerLane::MpeTimbre
                    ) {
                        let selected: std::collections::HashSet<usize> =
                            app_state.selected_notes.iter().copied().collect();
                        self.mpe_point_at_position(
                            position,
                            bounds.height,
                            pps,
                            lane,
                            notes,
                            &selected,
                        )
                        .map(|(note_index, point_index, value)| {
                            (
                                ControllerAdjustTarget::Mpe {
                                    note_index,
                                    point_index,
                                    lane,
                                },
                                value,
                            )
                        })
                    } else {
                        self.controller_at_position(
                            position,
                            ControllerHitTest {
                                lane,
                                pane_h: bounds.height,
                                pps,
                                selected_row,
                                controllers,
                            },
                        )
                        .and_then(|idx| controllers.get(idx).map(|c| (idx, c.value)))
                        .map(|(idx, value)| {
                            (ControllerAdjustTarget::Controller(idx), u16::from(value))
                        })
                    };
                if let Some((target, start_value)) = target {
                    state.mode = ControllerDragMode::Adjusting {
                        target,
                        start_y: position.y,
                        start_value,
                        current_y: position.y,
                    };
                    return Some(CanvasAction::request_redraw().and_capture());
                }
                None
            }
            Event::Mouse(mouse::Event::ButtonPressed(button))
                if *button == mouse::Button::Middle
                    || (cfg!(target_os = "macos")
                        && *button == mouse::Button::Left
                        && app_state.alt) =>
            {
                let position = cursor.position_in(bounds)?;
                if matches!(lane, PianoControllerLane::SysEx) {
                    return None;
                }
                let target = if matches!(lane, PianoControllerLane::Velocity) {
                    self.velocity_note_at_position(position, row_h, pps, notes)
                        .map(ControllerEraseTarget::Velocity)
                } else if matches!(
                    lane,
                    PianoControllerLane::MpePitchBend
                        | PianoControllerLane::MpePressure
                        | PianoControllerLane::MpeTimbre
                ) {
                    let selected: std::collections::HashSet<usize> =
                        app_state.selected_notes.iter().copied().collect();
                    self.mpe_point_at_position(position, bounds.height, pps, lane, notes, &selected)
                        .map(|(note_index, point_index, _)| ControllerEraseTarget::Mpe {
                            note_index,
                            point_index,
                            lane,
                        })
                        .or_else(|| {
                            self.mpe_note_at_position(position, pps, notes, &selected)
                                .map(|note_index| ControllerEraseTarget::MpeRange {
                                    note_index,
                                    lane,
                                })
                        })
                } else {
                    self.controller_at_position(
                        position,
                        ControllerHitTest {
                            lane,
                            pane_h: bounds.height,
                            pps,
                            selected_row,
                            controllers,
                        },
                    )
                    .map(ControllerEraseTarget::Controller)
                    .or(Some(ControllerEraseTarget::ControllerRange))
                };
                if let Some(target) = target {
                    state.mode = ControllerDragMode::Erasing {
                        start: position,
                        current: position,
                        target,
                    };
                    return Some(CanvasAction::request_redraw().and_capture());
                }
                None
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                if matches!(lane, PianoControllerLane::Velocity) {
                    return None;
                }
                let position = cursor.position_in(bounds)?;
                let controller_index = self.controller_at_position(
                    position,
                    ControllerHitTest {
                        lane,
                        pane_h: bounds.height,
                        pps,
                        selected_row,
                        controllers,
                    },
                )?;
                let value_delta = crate::app::piano::velocity_delta_from_scroll(delta);
                if value_delta == 0 {
                    return None;
                }
                Some(
                    CanvasAction::publish(Message::PianoAdjustController {
                        controller_index,
                        delta: value_delta,
                    })
                    .and_capture(),
                )
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if let Some(position) = cursor.position_in(bounds)
                    && let ControllerDragMode::Erasing { start, target, .. } = state.mode
                {
                    state.mode = ControllerDragMode::Erasing {
                        start,
                        current: position,
                        target,
                    };
                    return Some(CanvasAction::request_redraw().and_capture());
                }
                if let Some(position) = cursor.position_in(bounds)
                    && let ControllerDragMode::Adjusting {
                        target,
                        start_y,
                        start_value,
                        ..
                    } = state.mode
                {
                    state.mode = ControllerDragMode::Adjusting {
                        target,
                        start_y,
                        start_value,
                        current_y: position.y,
                    };
                    return Some(CanvasAction::request_redraw().and_capture());
                }
                if let Some(position) = cursor.position_in(bounds)
                    && let ControllerDragMode::Drawing { start, .. } = state.mode
                {
                    state.mode = ControllerDragMode::Drawing {
                        start,
                        current: position,
                    };
                    return Some(CanvasAction::request_redraw().and_capture());
                }
                if let Some(position) = cursor.position_in(bounds)
                    && let ControllerDragMode::DraggingSysEx {
                        index,
                        original_sample,
                        start_x,
                        ..
                    } = state.mode
                {
                    state.mode = ControllerDragMode::DraggingSysEx {
                        index,
                        original_sample,
                        start_x,
                        current_x: position.x,
                    };
                    return Some(CanvasAction::request_redraw().and_capture());
                }
                None
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if let ControllerDragMode::Adjusting {
                    target,
                    start_y,
                    start_value,
                    mut current_y,
                } = state.mode
                {
                    state.mode = ControllerDragMode::None;
                    if let Some(position) = cursor.position_in(bounds) {
                        current_y = position.y;
                    }
                    let delta = ((start_y - current_y) / 4.0).round() as i16;
                    let msg = match target {
                        ControllerAdjustTarget::Controller(controller_index) => {
                            let value =
                                (i32::from(start_value) + i32::from(delta)).clamp(0, 127) as u8;
                            Message::PianoSetControllerValue {
                                controller_index,
                                value,
                            }
                        }
                        ControllerAdjustTarget::Velocity(note_index) => {
                            let velocity =
                                (i32::from(start_value) + i32::from(delta)).clamp(0, 127) as u8;
                            Message::PianoSetVelocity {
                                note_index,
                                velocity,
                            }
                        }
                        ControllerAdjustTarget::Mpe {
                            note_index,
                            point_index,
                            lane,
                        } => {
                            let (min, max) = if matches!(lane, PianoControllerLane::MpePitchBend) {
                                (0, 16383)
                            } else {
                                (0, 127)
                            };
                            let value =
                                (i32::from(start_value) + i32::from(delta)).clamp(min, max) as u16;
                            Message::PianoSetMpeValue {
                                note_index,
                                lane,
                                point_index,
                                value,
                            }
                        }
                    };
                    return Some(CanvasAction::publish(msg).and_capture());
                }
                if let ControllerDragMode::DraggingSysEx {
                    index,
                    original_sample,
                    start_x,
                    mut current_x,
                } = state.mode
                {
                    state.mode = ControllerDragMode::None;
                    if let Some(position) = cursor.position_in(bounds) {
                        current_x = position.x;
                    }
                    let delta_samples = ((current_x - start_x) / pps)
                        .round()
                        .max(-(original_sample as f32))
                        as isize;
                    let new_sample = (original_sample as isize + delta_samples).max(0) as usize;
                    return Some(
                        CanvasAction::publish(Message::PianoSysExMove {
                            index,
                            sample: new_sample.min(clip_len.saturating_sub(1)),
                        })
                        .and_capture(),
                    );
                }
                None
            }
            Event::Mouse(mouse::Event::ButtonReleased(button))
                if *button == mouse::Button::Middle
                    || (cfg!(target_os = "macos")
                        && *button == mouse::Button::Left
                        && matches!(&state.mode, ControllerDragMode::Erasing { .. })) =>
            {
                if let ControllerDragMode::Erasing {
                    start,
                    mut current,
                    target,
                } = state.mode
                {
                    state.mode = ControllerDragMode::None;
                    if let Some(position) = cursor.position_in(bounds) {
                        current = position;
                    }
                    let drag_delta = (current.x - start.x).abs().max((current.y - start.y).abs());
                    let msg = match target {
                        ControllerEraseTarget::Velocity(note_index) => Message::PianoDeleteNotes {
                            note_indices: vec![note_index],
                        },
                        ControllerEraseTarget::Controller(controller_index) if drag_delta < 3.0 => {
                            Message::PianoDeleteControllers {
                                controller_indices: vec![controller_index],
                            }
                        }
                        ControllerEraseTarget::Controller(_) => {
                            let controller_indices = self.controller_indices_in_sample_range(
                                start.x,
                                current.x,
                                pps,
                                ControllerHitTest {
                                    lane,
                                    pane_h: bounds.height,
                                    pps,
                                    selected_row: None,
                                    controllers,
                                },
                            );
                            if controller_indices.is_empty() {
                                return Some(CanvasAction::capture());
                            }
                            Message::PianoDeleteControllers { controller_indices }
                        }
                        ControllerEraseTarget::ControllerRange if drag_delta < 3.0 => {
                            return Some(CanvasAction::capture());
                        }
                        ControllerEraseTarget::ControllerRange => {
                            let controller_indices = self.controller_indices_in_sample_range(
                                start.x,
                                current.x,
                                pps,
                                ControllerHitTest {
                                    lane,
                                    pane_h: bounds.height,
                                    pps,
                                    selected_row: None,
                                    controllers,
                                },
                            );
                            if controller_indices.is_empty() {
                                return Some(CanvasAction::capture());
                            }
                            Message::PianoDeleteControllers { controller_indices }
                        }
                        ControllerEraseTarget::Mpe {
                            note_index,
                            point_index,
                            lane,
                        } if drag_delta < 3.0 => Message::PianoDeleteMpePoints {
                            note_index,
                            lane,
                            point_indices: vec![point_index],
                        },
                        ControllerEraseTarget::Mpe {
                            note_index, lane, ..
                        }
                        | ControllerEraseTarget::MpeRange { note_index, lane } => {
                            let note = match notes.get(note_index) {
                                Some(n) => n,
                                None => return Some(CanvasAction::capture()),
                            };
                            let point_indices = self.mpe_point_indices_in_sample_range(
                                start.x, current.x, pps, lane, note,
                            );
                            if point_indices.is_empty() {
                                return Some(CanvasAction::capture());
                            }
                            Message::PianoDeleteMpePoints {
                                note_index,
                                lane,
                                point_indices,
                            }
                        }
                    };
                    return Some(CanvasAction::publish(msg).and_capture());
                }
                None
            }
            Event::Mouse(mouse::Event::ButtonPressed(button))
                if *button == mouse::Button::Right
                    || (cfg!(target_os = "macos")
                        && *button == mouse::Button::Left
                        && app_state.control) =>
            {
                if matches!(
                    lane,
                    PianoControllerLane::Velocity | PianoControllerLane::SysEx
                ) {
                    return None;
                }
                if let Some(position) = cursor.position_in(bounds) {
                    state.mode = ControllerDragMode::Drawing {
                        start: position,
                        current: position,
                    };
                    return Some(CanvasAction::request_redraw().and_capture());
                }
                None
            }
            Event::Mouse(mouse::Event::ButtonReleased(button))
                if *button == mouse::Button::Right
                    || (cfg!(target_os = "macos")
                        && *button == mouse::Button::Left
                        && matches!(&state.mode, ControllerDragMode::Drawing { .. })) =>
            {
                if let ControllerDragMode::Drawing { start, current } = state.mode {
                    state.mode = ControllerDragMode::None;
                    let lane_cfg = match lane {
                        PianoControllerLane::Controller => {
                            controllers_lane::LaneConfig::Controller(
                                127_u8.saturating_sub(selected_row.unwrap_or(126) as u8),
                            )
                        }
                        PianoControllerLane::Rpn => {
                            controllers_lane::LaneConfig::Rpn(selected_row.unwrap_or(0))
                        }
                        PianoControllerLane::Nrpn => {
                            controllers_lane::LaneConfig::Nrpn(selected_row.unwrap_or(0))
                        }
                        PianoControllerLane::Velocity | PianoControllerLane::SysEx => {
                            return Some(CanvasAction::capture());
                        }
                        PianoControllerLane::MpePitchBend
                        | PianoControllerLane::MpePressure
                        | PianoControllerLane::MpeTimbre => {
                            let selected: std::collections::HashSet<usize> =
                                app_state.selected_notes.iter().copied().collect();
                            let Some(note_index) =
                                self.mpe_note_at_position(start, pps, notes, &selected)
                            else {
                                return Some(CanvasAction::capture());
                            };
                            let note = match notes.get(note_index) {
                                Some(n) => n,
                                None => return Some(CanvasAction::capture()),
                            };
                            let value_max = if matches!(lane, PianoControllerLane::MpePitchBend) {
                                16383.0
                            } else {
                                127.0
                            };
                            let value_from_y = |y: f32| -> u16 {
                                if bounds.height <= f32::EPSILON {
                                    return (value_max / 2.0) as u16;
                                }
                                let t = (1.0 - (y / bounds.height)).clamp(0.0, 1.0);
                                (t * value_max).round() as u16
                            };
                            let sample_from_x = |x: f32| -> usize {
                                ((x / pps).round().max(0.0) as usize)
                                    .min(note.start_sample.saturating_add(note.length_samples))
                            };
                            let mut points: Vec<MpeExpressionPoint> = Vec::new();
                            let dx = current.x - start.x;
                            let steps = (dx.abs() / 8.0).ceil().max(1.0) as usize;
                            for step in 0..=steps {
                                let t = if steps == 0 {
                                    0.0
                                } else {
                                    step as f32 / steps as f32
                                };
                                let x = start.x + dx * t;
                                let y = start.y + (current.y - start.y) * t;
                                let sample = sample_from_x(x);
                                let sample_offset = sample.saturating_sub(note.start_sample);
                                points.push(MpeExpressionPoint {
                                    sample_offset,
                                    value: value_from_y(y),
                                });
                            }
                            points.sort_unstable_by_key(|p| p.sample_offset);
                            points.dedup_by_key(|p| p.sample_offset);
                            if points.is_empty() {
                                return Some(CanvasAction::request_redraw().and_capture());
                            }
                            return Some(
                                CanvasAction::publish(Message::PianoInsertMpePoints {
                                    note_index,
                                    lane,
                                    points,
                                })
                                .and_capture(),
                            );
                        }
                    };
                    let new_controllers = controllers_lane::build_drawn_controllers(
                        start,
                        current,
                        controllers_lane::DrawContext {
                            bounds,
                            pps,
                            sample_rate_hz: self.sample_rate_hz,
                            samples_per_bar: self.samples_per_bar,
                            clip_len,
                        },
                        lane_cfg,
                    );
                    if new_controllers.is_empty() {
                        return Some(CanvasAction::request_redraw().and_capture());
                    }
                    return Some(
                        CanvasAction::publish(Message::PianoInsertControllers {
                            controllers: new_controllers,
                        })
                        .and_capture(),
                    );
                }
                None
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        self.draw_canvas(state, renderer, theme, bounds, cursor)
    }
}
