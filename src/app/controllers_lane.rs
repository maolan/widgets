use crate::iced::{Point, Rectangle};

use crate::controller::{nrpn_param, rpn_param};
use crate::midi::{PIANO_NRPN_KIND_ALL, PIANO_RPN_KIND_ALL};
use crate::{
    app::message::PianoControllerEditData,
    midi::{PianoNrpnKind, PianoRpnKind},
};

#[derive(Debug, Clone, Copy)]
pub struct DrawContext {
    pub bounds: Rectangle,
    pub pps: f32,
    pub sample_rate_hz: f64,
    pub samples_per_bar: f32,
    pub clip_len: usize,
}

fn max_points_for_rate(
    start_sample: usize,
    end_sample: usize,
    sample_rate_hz: f64,
    bytes_per_point: f64,
    fixed_bytes: f64,
) -> usize {
    let span_samples = end_sample.saturating_sub(start_sample).max(1) as f64;
    let duration_sec = span_samples / sample_rate_hz.max(1.0);
    let bytes_budget = (duration_sec * crate::midi::MIDI_DIN_BYTES_PER_SEC - fixed_bytes).max(0.0);
    let point_budget = (bytes_budget / bytes_per_point).floor() as usize;
    point_budget.saturating_add(1).max(2)
}

fn max_points_for_1_128(start_sample: usize, end_sample: usize, samples_per_bar: f32) -> usize {
    let span_samples = end_sample.saturating_sub(start_sample).max(1);
    let min_step = (samples_per_bar.max(1.0) / 128.0).round().max(1.0) as usize;
    span_samples / min_step + 1
}

pub enum LaneConfig {
    Controller(u8),
    Rpn(usize),
    Nrpn(usize),
}

fn y_to_value7(y: f32, bounds: Rectangle) -> u8 {
    if bounds.height <= f32::EPSILON {
        return 64;
    }
    let t = (1.0 - (y / bounds.height)).clamp(0.0, 1.0);
    (t * 127.0).round().clamp(0.0, 127.0) as u8
}

fn y_to_value14(y: f32, bounds: Rectangle) -> u16 {
    if bounds.height <= f32::EPSILON {
        return 8192;
    }
    let t = (1.0 - (y / bounds.height)).clamp(0.0, 1.0);
    (t * 16383.0).round().clamp(0.0, 16383.0) as u16
}

pub fn build_drawn_controllers(
    start: Point,
    end: Point,
    ctx: DrawContext,
    lane: LaneConfig,
) -> Vec<PianoControllerEditData> {
    let DrawContext {
        bounds,
        pps,
        sample_rate_hz,
        samples_per_bar,
        clip_len,
    } = ctx;
    if pps <= f32::EPSILON || clip_len == 0 {
        return vec![];
    }
    let x0 = start.x.min(end.x).max(0.0);
    let x1 = start.x.max(end.x).max(0.0);
    let s0 = (x0 / pps).round().max(0.0) as usize;
    let s1 = (x1 / pps).round().max(0.0) as usize;
    let start_sample = s0.min(clip_len.saturating_sub(1));
    let end_sample = s1.min(clip_len.saturating_sub(1)).max(start_sample);

    let mut out = Vec::new();
    match lane {
        LaneConfig::Controller(cc) => {
            let start_value = i16::from(y_to_value7(start.y, bounds));
            let end_value = i16::from(y_to_value7(end.y, bounds));
            let delta = end_value - start_value;
            let value_steps = delta.unsigned_abs() as usize;
            let points_by_rate =
                max_points_for_rate(start_sample, end_sample, sample_rate_hz, 3.0, 0.0);
            let points_by_snap = max_points_for_1_128(start_sample, end_sample, samples_per_bar);
            let points = (value_steps + 1)
                .min(points_by_rate)
                .min(points_by_snap)
                .max(2);
            for i in 0..points {
                let t = if points <= 1 {
                    0.0
                } else {
                    i as f32 / (points - 1) as f32
                };
                let sample = start_sample + ((end_sample - start_sample) as f32 * t) as usize;
                let value = (start_value as f32 + (delta as f32) * t)
                    .round()
                    .clamp(0.0, 127.0) as u8;
                out.push(PianoControllerEditData {
                    sample,
                    controller: cc,
                    value,
                    channel: 0,
                });
            }
        }
        LaneConfig::Rpn(row) => {
            let start_value = i32::from(y_to_value14(start.y, bounds));
            let end_value = i32::from(y_to_value14(end.y, bounds));
            let delta = end_value - start_value;
            let value_steps = delta.unsigned_abs() as usize;
            let mut points = value_steps + 1;
            let max_by_span = end_sample
                .saturating_sub(start_sample)
                .saturating_add(1)
                .max(2);
            let max_by_rate =
                max_points_for_rate(start_sample, end_sample, sample_rate_hz, 6.0, 6.0);
            let max_by_snap = max_points_for_1_128(start_sample, end_sample, samples_per_bar);
            points = points
                .min(max_by_span)
                .min(max_by_rate)
                .min(max_by_snap)
                .min(crate::midi::MAX_RPN_NRPN_POINTS);

            let kind = PIANO_RPN_KIND_ALL
                .get(row)
                .copied()
                .unwrap_or(PianoRpnKind::PitchBendSensitivity);
            let (msb, lsb) = rpn_param(kind);

            out.push(PianoControllerEditData {
                sample: start_sample,
                controller: 101,
                value: msb,
                channel: 0,
            });
            out.push(PianoControllerEditData {
                sample: start_sample,
                controller: 100,
                value: lsb,
                channel: 0,
            });
            for i in 0..points {
                let t = if points <= 1 {
                    0.0
                } else {
                    i as f32 / (points - 1) as f32
                };
                let sample = start_sample + ((end_sample - start_sample) as f32 * t) as usize;
                let value14: u16 = (start_value as f32 + (delta as f32) * t)
                    .round()
                    .clamp(0.0, 16383.0) as u16;
                let value_msb = ((value14 >> 7) & 0x7f) as u8;
                let value_lsb = (value14 & 0x7f) as u8;
                out.push(PianoControllerEditData {
                    sample,
                    controller: 6,
                    value: value_msb,
                    channel: 0,
                });
                out.push(PianoControllerEditData {
                    sample,
                    controller: 38,
                    value: value_lsb,
                    channel: 0,
                });
            }
        }
        LaneConfig::Nrpn(row) => {
            let start_value = i32::from(y_to_value14(start.y, bounds));
            let end_value = i32::from(y_to_value14(end.y, bounds));
            let delta = end_value - start_value;
            let value_steps = delta.unsigned_abs() as usize;
            let mut points = value_steps + 1;
            let max_by_span = end_sample
                .saturating_sub(start_sample)
                .saturating_add(1)
                .max(2);
            let max_by_rate =
                max_points_for_rate(start_sample, end_sample, sample_rate_hz, 6.0, 6.0);
            let max_by_snap = max_points_for_1_128(start_sample, end_sample, samples_per_bar);
            points = points
                .min(max_by_span)
                .min(max_by_rate)
                .min(max_by_snap)
                .min(crate::midi::MAX_RPN_NRPN_POINTS);

            let kind = PIANO_NRPN_KIND_ALL
                .get(row)
                .copied()
                .unwrap_or(PianoNrpnKind::Brightness);
            let (msb, lsb) = nrpn_param(kind);

            out.push(PianoControllerEditData {
                sample: start_sample,
                controller: 99,
                value: msb,
                channel: 0,
            });
            out.push(PianoControllerEditData {
                sample: start_sample,
                controller: 98,
                value: lsb,
                channel: 0,
            });
            for i in 0..points {
                let t = if points <= 1 {
                    0.0
                } else {
                    i as f32 / (points - 1) as f32
                };
                let sample = start_sample + ((end_sample - start_sample) as f32 * t) as usize;
                let value14: u16 = (start_value as f32 + (delta as f32) * t)
                    .round()
                    .clamp(0.0, 16383.0) as u16;
                let value_msb = ((value14 >> 7) & 0x7f) as u8;
                let value_lsb = (value14 & 0x7f) as u8;
                out.push(PianoControllerEditData {
                    sample,
                    controller: 6,
                    value: value_msb,
                    channel: 0,
                });
                out.push(PianoControllerEditData {
                    sample,
                    controller: 38,
                    value: value_lsb,
                    channel: 0,
                });
            }
        }
    }
    out
}
