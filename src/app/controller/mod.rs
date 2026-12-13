mod draw;
mod update;
use crate::app::controllers_lane;
use crate::iced::{
    Color, Event, Point, Rectangle, Renderer, Size, Theme, mouse,
    widget::canvas::{self, Action as CanvasAction, Frame, Geometry, Path, Program},
};
use crate::{
    app::curve::CurvePoint,
    app::message::AppMessage as Message,
    app::state::AppState,
    controller::{
        controller_lane_line_count, lane_controller_events, nrpn_row_for_param, rpn_row_for_param,
    },
    midi::{
        MIDI_CHANNELS, MpeExpressionPoint, PIANO_NRPN_KIND_ALL, PIANO_RPN_KIND_ALL,
        PianoControllerLane, PianoControllerPoint, PianoNote, PianoNrpnKind, PianoRpnKind,
        PianoSysExPoint,
    },
};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy)]
pub struct ControllerHitTest<'a> {
    pub lane: PianoControllerLane,
    pub pane_h: f32,
    pub pps: f32,
    pub selected_row: Option<usize>,
    pub controllers: &'a [PianoControllerPoint],
}

#[derive(Debug, Clone, Copy)]
pub enum ControllerAdjustTarget {
    Controller(usize),
    Velocity(usize),
    Mpe {
        note_index: usize,
        point_index: usize,
        lane: PianoControllerLane,
    },
}

#[derive(Debug, Clone, Copy)]
pub enum ControllerEraseTarget {
    Controller(usize),
    Velocity(usize),
    ControllerRange,
    Mpe {
        note_index: usize,
        point_index: usize,
        lane: PianoControllerLane,
    },
    MpeRange {
        note_index: usize,
        lane: PianoControllerLane,
    },
}

#[derive(Default, Debug)]
pub struct ControllerRollInteractionState {
    pub mode: ControllerDragMode,
    pub last_sysex_click: Option<(usize, Instant)>,
}

#[derive(Default, Debug, Clone, Copy)]
pub enum ControllerDragMode {
    #[default]
    None,
    Adjusting {
        target: ControllerAdjustTarget,
        start_y: f32,
        start_value: u16,
        current_y: f32,
    },
    Drawing {
        start: Point,
        current: Point,
    },
    DraggingSysEx {
        index: usize,
        original_sample: usize,
        start_x: f32,
        current_x: f32,
    },
    Erasing {
        start: Point,
        current: Point,
        target: ControllerEraseTarget,
    },
}

pub struct ControllerRollInteraction<S: AppState> {
    pub state: S,
    pub pixels_per_sample: f32,
    pub sample_rate_hz: f64,
    pub samples_per_bar: f32,
}

impl<S: AppState> ControllerRollInteraction<S> {
    pub fn new(
        state: S,
        pixels_per_sample: f32,
        sample_rate_hz: f64,
        samples_per_bar: f32,
    ) -> Self {
        Self {
            state,
            pixels_per_sample,
            sample_rate_hz,
            samples_per_bar,
        }
    }

    fn controller_at_position(&self, position: Point, hit: ControllerHitTest<'_>) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for (idx, row) in lane_controller_events(hit.lane, hit.controllers) {
            if let Some(selected_row) = hit.selected_row
                && row != selected_row
            {
                continue;
            }
            let ctrl = &hit.controllers[idx];
            let stem_h = (hit.pane_h * (ctrl.value as f32 / 127.0)).max(1.0);
            let stem_y = hit.pane_h - stem_h;
            if position.y < stem_y || position.y > hit.pane_h {
                continue;
            }
            let x = ctrl.sample as f32 * hit.pps;
            let dx = (position.x - x).abs();
            if dx > 4.0 {
                continue;
            }
            match best {
                Some((_, best_dx)) if dx >= best_dx => {}
                _ => best = Some((idx, dx)),
            }
        }
        best.map(|(idx, _)| idx)
    }

    fn velocity_note_at_position(
        &self,
        position: Point,
        row_h: f32,
        pps: f32,
        notes: &[PianoNote],
    ) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for (idx, note) in notes.iter().enumerate() {
            let row = usize::from(127_u8.saturating_sub(note.velocity));
            let y0 = row as f32 * row_h;
            let y1 = y0 + row_h;
            if position.y < y0 || position.y > y1 {
                continue;
            }
            let x = note.start_sample as f32 * pps;
            let dx = (position.x - x).abs();
            if dx > 5.0 {
                continue;
            }
            match best {
                Some((_, best_dx)) if dx >= best_dx => {}
                _ => best = Some((idx, dx)),
            }
        }
        best.map(|(idx, _)| idx)
    }

    fn sysex_at_position(
        &self,
        position: Point,
        pps: f32,
        sysexes: &[PianoSysExPoint],
    ) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for (idx, ev) in sysexes.iter().enumerate() {
            let x = ev.sample as f32 * pps;
            let dx = (position.x - x).abs();
            if dx > 5.0 {
                continue;
            }
            match best {
                Some((_, best_dx)) if dx >= best_dx => {}
                _ => best = Some((idx, dx)),
            }
        }
        best.map(|(idx, _)| idx)
    }

    fn mpe_point_at_position(
        &self,
        position: Point,
        pane_h: f32,
        pps: f32,
        lane: PianoControllerLane,
        notes: &[PianoNote],
        selected_notes: &std::collections::HashSet<usize>,
    ) -> Option<(usize, usize, u16)> {
        let value_max = if matches!(lane, PianoControllerLane::MpePitchBend) {
            16383.0
        } else {
            127.0
        };
        let mut best: Option<(usize, usize, f32)> = None;
        for &note_idx in selected_notes {
            let note = match notes.get(note_idx) {
                Some(n) => n,
                None => continue,
            };
            let curve = match lane {
                PianoControllerLane::MpePitchBend => &note.mpe.pitch_bend,
                PianoControllerLane::MpePressure => &note.mpe.pressure,
                PianoControllerLane::MpeTimbre => &note.mpe.timbre,
                _ => return None,
            };
            for (point_idx, point) in curve.points.iter().enumerate() {
                let x =
                    (note.start_sample.saturating_add(point.sample_offset) as f32 * pps).max(0.0);
                let normalized = (point.value as f32 / value_max).clamp(0.0, 1.0);
                let y = pane_h - (normalized * pane_h).max(2.0);
                let dx = position.x - x;
                let dy = position.y - y;
                let dist_sq = dx * dx + dy * dy;
                if dist_sq > 25.0 {
                    continue;
                }
                match best {
                    Some((_, _, best_dist)) if dist_sq >= best_dist => {}
                    _ => best = Some((note_idx, point_idx, dist_sq)),
                }
            }
        }
        best.map(|(note_idx, point_idx, _)| {
            let curve = match lane {
                PianoControllerLane::MpePitchBend => &notes[note_idx].mpe.pitch_bend,
                PianoControllerLane::MpePressure => &notes[note_idx].mpe.pressure,
                PianoControllerLane::MpeTimbre => &notes[note_idx].mpe.timbre,
                _ => unreachable!(),
            };
            (note_idx, point_idx, curve.points[point_idx].value)
        })
    }

    fn mpe_note_at_position(
        &self,
        position: Point,
        pps: f32,
        notes: &[PianoNote],
        selected_notes: &std::collections::HashSet<usize>,
    ) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for &note_idx in selected_notes {
            let note = match notes.get(note_idx) {
                Some(n) => n,
                None => continue,
            };
            let start_x = note.start_sample as f32 * pps;
            let end_x = (note.start_sample.saturating_add(note.length_samples)) as f32 * pps;
            if position.x < start_x || position.x > end_x {
                continue;
            }
            let dist = (position.x - start_x).abs();
            match best {
                Some((_, best_dist)) if dist >= best_dist => {}
                _ => best = Some((note_idx, dist)),
            }
        }
        best.map(|(idx, _)| idx)
    }

    fn mpe_point_indices_in_sample_range(
        &self,
        start_x: f32,
        end_x: f32,
        pps: f32,
        lane: PianoControllerLane,
        note: &PianoNote,
    ) -> Vec<usize> {
        let sample_start = ((start_x.min(end_x) / pps).floor().max(0.0)) as usize;
        let sample_end = ((start_x.max(end_x) / pps).ceil().max(0.0)) as usize;
        let curve = match lane {
            PianoControllerLane::MpePitchBend => &note.mpe.pitch_bend,
            PianoControllerLane::MpePressure => &note.mpe.pressure,
            PianoControllerLane::MpeTimbre => &note.mpe.timbre,
            _ => return vec![],
        };
        curve
            .points
            .iter()
            .enumerate()
            .filter(|(_, point)| {
                let sample = note.start_sample.saturating_add(point.sample_offset);
                sample >= sample_start && sample <= sample_end
            })
            .map(|(idx, _)| idx)
            .collect()
    }

    fn controller_indices_in_sample_range(
        &self,
        start_x: f32,
        end_x: f32,
        pps: f32,
        hit: ControllerHitTest<'_>,
    ) -> Vec<usize> {
        let sample_start = ((start_x.min(end_x) / pps).floor().max(0.0)) as usize;
        let sample_end = ((start_x.max(end_x) / pps).ceil().max(0.0)) as usize;
        let mut out = Vec::new();
        for (idx, row) in lane_controller_events(hit.lane, hit.controllers) {
            if let Some(selected_row) = hit.selected_row
                && row != selected_row
            {
                continue;
            }
            let ctrl = &hit.controllers[idx];
            if ctrl.sample >= sample_start && ctrl.sample <= sample_end {
                out.push(idx);
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }
}

/// Build normalized curve points for the currently selected controller lane.
///
/// For CC lanes the curve covers the selected controller number. For RPN/NRPN
/// lanes it covers the selected parameter, reconstructing the 14-bit data-entry
/// value at each sample.
pub fn lane_curve_points(
    lane: PianoControllerLane,
    selected_cc: u8,
    selected_rpn: PianoRpnKind,
    selected_nrpn: PianoNrpnKind,
    controllers: &[PianoControllerPoint],
) -> Vec<CurvePoint> {
    match lane {
        PianoControllerLane::Controller => {
            let mut points: Vec<CurvePoint> = controllers
                .iter()
                .filter(|ctrl| ctrl.controller == selected_cc)
                .map(|ctrl| CurvePoint {
                    sample: ctrl.sample,
                    value: (ctrl.value as f32 / 127.0).clamp(0.0, 1.0),
                })
                .collect();
            points.sort_unstable_by_key(|point| point.sample);
            points
        }
        PianoControllerLane::Rpn => {
            let Some(selected_row) = PIANO_RPN_KIND_ALL
                .iter()
                .position(|kind| *kind == selected_rpn)
            else {
                return vec![];
            };
            let mut ordered: Vec<usize> = (0..controllers.len()).collect();
            ordered.sort_unstable_by(|&a, &b| {
                let ca = &controllers[a];
                let cb = &controllers[b];
                let priority = |ctrl: &PianoControllerPoint| match ctrl.controller {
                    101 | 100 => 0,
                    38 => 1,
                    6 => 2,
                    _ => 3,
                };
                (ca.sample, priority(ca), a).cmp(&(cb.sample, priority(cb), b))
            });
            let mut current_msb: [Option<u8>; MIDI_CHANNELS] = [None; MIDI_CHANNELS];
            let mut current_lsb: [Option<u8>; MIDI_CHANNELS] = [None; MIDI_CHANNELS];
            let mut last_data_lsb: [u8; MIDI_CHANNELS] = [0; MIDI_CHANNELS];
            let mut points = Vec::new();
            for idx in ordered {
                let ctrl = &controllers[idx];
                let channel = usize::from(ctrl.channel.min((MIDI_CHANNELS - 1) as u8));
                match ctrl.controller {
                    101 => current_msb[channel] = Some(ctrl.value),
                    100 => current_lsb[channel] = Some(ctrl.value),
                    38 => last_data_lsb[channel] = ctrl.value,
                    6 => {
                        if let (Some(msb), Some(lsb)) = (current_msb[channel], current_lsb[channel])
                            && rpn_row_for_param(msb, lsb) == Some(selected_row)
                        {
                            let value14 =
                                ((ctrl.value as u16) << 7) | last_data_lsb[channel] as u16;
                            points.push(CurvePoint {
                                sample: ctrl.sample,
                                value: (value14 as f32 / 16383.0).clamp(0.0, 1.0),
                            });
                        }
                    }
                    _ => {}
                }
            }
            points
        }
        PianoControllerLane::Nrpn => {
            let Some(selected_row) = PIANO_NRPN_KIND_ALL
                .iter()
                .position(|kind| *kind == selected_nrpn)
            else {
                return vec![];
            };
            let mut ordered: Vec<usize> = (0..controllers.len()).collect();
            ordered.sort_unstable_by(|&a, &b| {
                let ca = &controllers[a];
                let cb = &controllers[b];
                let priority = |ctrl: &PianoControllerPoint| match ctrl.controller {
                    99 | 98 => 0,
                    38 => 1,
                    6 => 2,
                    _ => 3,
                };
                (ca.sample, priority(ca), a).cmp(&(cb.sample, priority(cb), b))
            });
            let mut current_msb: [Option<u8>; MIDI_CHANNELS] = [None; MIDI_CHANNELS];
            let mut current_lsb: [Option<u8>; MIDI_CHANNELS] = [None; MIDI_CHANNELS];
            let mut last_data_lsb: [u8; MIDI_CHANNELS] = [0; MIDI_CHANNELS];
            let mut points = Vec::new();
            for idx in ordered {
                let ctrl = &controllers[idx];
                let channel = usize::from(ctrl.channel.min((MIDI_CHANNELS - 1) as u8));
                match ctrl.controller {
                    99 => current_msb[channel] = Some(ctrl.value),
                    98 => current_lsb[channel] = Some(ctrl.value),
                    38 => last_data_lsb[channel] = ctrl.value,
                    6 => {
                        if let (Some(msb), Some(lsb)) = (current_msb[channel], current_lsb[channel])
                            && nrpn_row_for_param(msb, lsb) == Some(selected_row)
                        {
                            let value14 =
                                ((ctrl.value as u16) << 7) | last_data_lsb[channel] as u16;
                            points.push(CurvePoint {
                                sample: ctrl.sample,
                                value: (value14 as f32 / 16383.0).clamp(0.0, 1.0),
                            });
                        }
                    }
                    _ => {}
                }
            }
            points
        }
        PianoControllerLane::Velocity
        | PianoControllerLane::SysEx
        | PianoControllerLane::MpePitchBend
        | PianoControllerLane::MpePressure
        | PianoControllerLane::MpeTimbre => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::message::AppMessage;
    use crate::app::state::WidgetState;
    use crate::iced::{Point, Rectangle, Size, event, mouse};
    use std::collections::HashMap;

    fn action_message(action: CanvasAction<Message>) -> (Option<Message>, event::Status) {
        let (message, _redraw, status) = action.into_inner();
        (message, status)
    }

    #[test]
    fn update_double_clicking_sysex_opens_editor() {
        let mut state = WidgetState::default();
        state.controller.lane = PianoControllerLane::SysEx;
        state.controller.roll = Some(crate::app::state::PianoData {
            track_idx: "Track".to_string(),
            clip_index: 0,
            clip_start_samples: 0,
            clip_length_samples: 256,
            notes: Vec::new(),
            controllers: Vec::new(),
            sysexes: vec![PianoSysExPoint {
                sample: 10,
                data: vec![0xF0, 0x7E, 0xF7],
            }],
            midnam_note_names: HashMap::new(),
        });
        let interaction = ControllerRollInteraction::new(state, 1.0, 48_000.0, 192.0);
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(400.0, 120.0));
        let cursor = mouse::Cursor::Available(Point::new(10.0, 20.0));
        let mut interaction_state = ControllerRollInteractionState {
            last_sysex_click: Some((0, Instant::now())),
            ..ControllerRollInteractionState::default()
        };

        let action = interaction
            .update(
                &mut interaction_state,
                &Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                bounds,
                cursor,
            )
            .expect("action");

        let (message, status) = action_message(action);
        match message {
            Some(AppMessage::PianoSysExOpenEditor(Some(index))) => assert_eq!(index, 0),
            other => panic!("unexpected message: {other:?}"),
        }
        assert_eq!(status, event::Status::Captured);
        assert!(matches!(interaction_state.mode, ControllerDragMode::None));
    }

    #[test]
    fn controller_roll_interaction_new_creates_instance() {
        let state = WidgetState::default();
        let interaction = ControllerRollInteraction::new(state, 0.1, 48000.0, 1920.0);
        assert!(interaction.pixels_per_sample > 0.0);
        assert!(interaction.sample_rate_hz > 0.0);
    }

    #[test]
    fn controller_drag_mode_default_is_none() {
        let mode = ControllerDragMode::default();
        assert!(matches!(mode, ControllerDragMode::None));
    }

    #[test]
    fn controller_roll_interaction_state_default() {
        let state = ControllerRollInteractionState::default();
        assert!(matches!(state.mode, ControllerDragMode::None));
        assert!(state.last_sysex_click.is_none());
    }

    #[test]
    fn lane_curve_points_returns_points_for_selected_cc() {
        let controllers = vec![
            PianoControllerPoint {
                sample: 100,
                controller: 1,
                value: 0,
                channel: 0,
            },
            PianoControllerPoint {
                sample: 200,
                controller: 1,
                value: 127,
                channel: 0,
            },
            PianoControllerPoint {
                sample: 300,
                controller: 7,
                value: 64,
                channel: 0,
            },
        ];
        let points = lane_curve_points(
            PianoControllerLane::Controller,
            1,
            crate::midi::PianoRpnKind::PitchBendSensitivity,
            crate::midi::PianoNrpnKind::Brightness,
            &controllers,
        );
        assert_eq!(points.len(), 2);
        assert_eq!(points[0].sample, 100);
        assert_eq!(points[0].value, 0.0);
        assert_eq!(points[1].sample, 200);
        assert_eq!(points[1].value, 1.0);
    }

    #[test]
    fn lane_curve_points_filters_out_other_controllers() {
        let controllers = vec![PianoControllerPoint {
            sample: 100,
            controller: 7,
            value: 64,
            channel: 0,
        }];
        let points = lane_curve_points(
            PianoControllerLane::Controller,
            1,
            crate::midi::PianoRpnKind::PitchBendSensitivity,
            crate::midi::PianoNrpnKind::Brightness,
            &controllers,
        );
        assert!(points.is_empty());
    }
}
