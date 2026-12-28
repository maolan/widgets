use crate::{
    app::options::{
        MidiEditorViewMode, PianoScale, PianoScaleChordSelection, PianoScaleRoot,
        PianoVelocityKind, PitchContentKind, PitchCorrectionDetector, PitchCorrectionMode,
    },
    midi::{
        PianoControllerLane, PianoControllerPoint, PianoNote, PianoNrpnKind, PianoRpnKind,
        PianoSysExPoint,
    },
    piano_roll::PitchRows,
};
use iced::Point;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct PianoData {
    pub track_idx: String,
    pub clip_index: usize,
    pub clip_start_samples: usize,
    pub clip_length_samples: usize,
    pub notes: Vec<PianoNote>,
    pub controllers: Vec<PianoControllerPoint>,
    pub sysexes: Vec<PianoSysExPoint>,
    pub midnam_note_names: HashMap<u8, String>,
}

#[derive(Debug, Clone)]
pub struct PitchCorrectionLayer {
    pub id: String,
    pub name: String,
    pub color: Option<u32>,
    pub generated: bool,
    pub source_layer_id: Option<String>,
    pub muted: bool,
    pub solo: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PitchCorrectionPoint {
    #[serde(default)]
    pub layer_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note_id: Option<u64>,
    pub start_sample: usize,
    pub length_samples: usize,
    pub detected_midi_pitch: f32,
    pub target_midi_pitch: f32,
    pub clarity: f32,
}

#[derive(Debug, Clone)]
pub struct PitchCorrectionData {
    pub track_idx: String,
    pub clip_index: usize,
    pub clip_name: String,
    pub clip_length_samples: usize,
    pub frame_likeness: f32,
    pub raw_points: Vec<PitchCorrectionPoint>,
    pub points: Vec<PitchCorrectionPoint>,
}

#[derive(Debug, Clone)]
pub struct DraggingPitchCorrectionPoints {
    pub point_indices: Vec<usize>,
    pub start_point: Point,
    pub current_point: Point,
    pub original_points: Vec<PitchCorrectionPoint>,
}

#[derive(Debug, Clone)]
pub struct DraggingNotes {
    pub note_indices: Vec<usize>,
    pub start_point: Point,
    pub current_point: Point,
    pub original_notes: Vec<PianoNote>,
}

#[derive(Debug, Clone)]
pub struct ResizingNote {
    pub note_index: usize,
    pub resize_start: bool,
    pub start_point: Point,
    pub current_point: Point,
    pub original_note: PianoNote,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PaintedMidiNoteKey {
    pub start_sample: usize,
    pub pitch: u8,
}

#[derive(Debug, Clone, Copy)]
pub struct CreatingPianoNote {
    pub start_point: Point,
    pub current_point: Point,
    pub repeat: bool,
}

pub const MIN_PITCH_CORRECTION_FRAME_LIKENESS: f32 = 0.05;
pub const DEFAULT_PITCH_CORRECTION_FRAME_LIKENESS: f32 = MIN_PITCH_CORRECTION_FRAME_LIKENESS;
pub const DEFAULT_PITCH_CORRECTION_INERTIA_MS: u16 = 100;
pub const DEFAULT_PITCH_CORRECTION_FORMANT_COMPENSATION: bool = true;

#[derive(Debug, Clone)]
pub struct PianoSnapshot {
    pub roll: Option<PianoData>,
    pub zoom_x: f32,
    pub zoom_y: f32,
    pub control: bool,
    pub alt: bool,
    pub shift: bool,
    pub scale_root: PianoScaleRoot,
    pub scale: PianoScale,
    pub hide_out_of_scale: bool,
    pub pitch_rows: PitchRows,
    pub drag_hovered_note: Option<usize>,
    pub drag_highlight_active: bool,
    pub selected_notes: HashSet<usize>,
    pub selecting_rect: Option<(Point, Point)>,
    pub dragging_notes: Option<DraggingNotes>,
    pub resizing_note: Option<ResizingNote>,
    pub creating_note: Option<CreatingPianoNote>,
}

#[derive(Debug, Clone)]
pub struct ControllerSnapshot {
    pub roll: Option<PianoData>,
    pub lane: PianoControllerLane,
    pub controller_kind: u8,
    pub rpn_kind: PianoRpnKind,
    pub nrpn_kind: PianoNrpnKind,
    pub zoom_x: f32,
    pub control: bool,
    pub alt: bool,
    pub selected_notes: HashSet<usize>,
}

#[derive(Debug, Clone)]
pub struct MidiEditSnapshot {
    pub roll: Option<PianoData>,
    pub editor_view_mode: MidiEditorViewMode,
    pub zoom_x: f32,
    pub zoom_y: f32,
    pub humanize_time_amount: f32,
    pub humanize_velocity_amount: f32,
    pub groove_amount: f32,
    pub scale_chord_selection: PianoScaleChordSelection,
    pub velocity_shape_amount: f32,
    pub velocity_kind: PianoVelocityKind,
    pub controller_lane: PianoControllerLane,
    pub controller_lane_full_height: bool,
    pub controller_kind: u8,
    pub rpn_kind: PianoRpnKind,
    pub nrpn_kind: PianoNrpnKind,
    pub scale_root: PianoScaleRoot,
    pub scale: PianoScale,
    pub hide_out_of_scale: bool,
    pub pitch_rows: PitchRows,
    pub show_note_names: bool,
    pub scroll_x: f32,
    pub scroll_y: f32,
    pub selected_notes: HashSet<usize>,
    pub selecting_rect: Option<(Point, Point)>,
    pub drag_hovered_note: Option<usize>,
    pub drag_highlight_active: bool,
    pub selected_sysex: Option<usize>,
    pub sysex_hex_input: String,
    pub sysex_panel_open: bool,
    pub sysex_scroll_y: f32,
    pub tempo: f32,
    pub shift: bool,
    pub drag_audition_note: Option<u8>,
}

#[derive(Debug, Clone)]
pub struct PitchCorrectionSnapshot {
    pub zoom_x: f32,
    pub zoom_y: f32,
    pub scroll_x: f32,
    pub scroll_y: f32,
    pub roll: Option<PitchCorrectionData>,
    pub selected_points: HashSet<usize>,
    pub dragging_points: Option<DraggingPitchCorrectionPoints>,
    pub selecting_rect: Option<(Point, Point)>,
    pub frame_likeness: f32,
    pub inertia_ms: u16,
    pub formant_compensation: bool,
    pub vibrato_depth: f32,
    pub content_kind: PitchContentKind,
    pub detector: PitchCorrectionDetector,
    pub mode: PitchCorrectionMode,
    pub layers: Vec<PitchCorrectionLayer>,
    pub active_layers: Option<std::collections::HashSet<String>>,
    pub primary_layer: Option<String>,
    pub drag_audition_note: Option<u8>,
}

pub trait AppState: Clone {
    fn piano_snapshot(&self) -> PianoSnapshot;
    fn controller_snapshot(&self) -> ControllerSnapshot;
    fn midi_edit_snapshot(&self) -> MidiEditSnapshot;
    fn pitch_correction_snapshot(&self) -> PitchCorrectionSnapshot;
}

#[derive(Clone)]
pub struct WidgetState {
    pub piano: PianoSnapshot,
    pub controller: ControllerSnapshot,
    pub midi_edit: MidiEditSnapshot,
    pub pitch_correction: PitchCorrectionSnapshot,
}

impl Default for WidgetState {
    fn default() -> Self {
        let scale_root = PianoScaleRoot::C;
        let scale = PianoScale::Major;
        let pitch_rows = crate::piano_roll::PitchRows::new(None);
        Self {
            piano: PianoSnapshot {
                roll: None,
                zoom_x: 1.0,
                zoom_y: 1.0,
                control: false,
                alt: false,
                shift: false,
                scale_root,
                scale,
                hide_out_of_scale: false,
                pitch_rows: pitch_rows.clone(),
                drag_hovered_note: None,
                drag_highlight_active: false,
                selected_notes: Default::default(),
                selecting_rect: None,
                dragging_notes: None,
                resizing_note: None,
                creating_note: None,
            },
            controller: ControllerSnapshot {
                roll: None,
                lane: PianoControllerLane::Controller,
                controller_kind: 0,
                rpn_kind: PianoRpnKind::PitchBendSensitivity,
                nrpn_kind: PianoNrpnKind::Brightness,
                zoom_x: 1.0,
                control: false,
                alt: false,
                selected_notes: Default::default(),
            },
            midi_edit: MidiEditSnapshot {
                roll: None,
                editor_view_mode: MidiEditorViewMode::PianoRoll,
                zoom_x: 1.0,
                zoom_y: 1.0,
                humanize_time_amount: 0.0,
                humanize_velocity_amount: 0.0,
                groove_amount: 0.0,
                scale_chord_selection: PianoScaleChordSelection::Scale(scale),
                velocity_shape_amount: 0.0,
                velocity_kind: crate::app::options::PianoVelocityKind::NoteVelocity,
                controller_lane: PianoControllerLane::Controller,
                controller_lane_full_height: false,
                controller_kind: 0,
                rpn_kind: PianoRpnKind::PitchBendSensitivity,
                nrpn_kind: PianoNrpnKind::Brightness,
                scale_root,
                scale,
                hide_out_of_scale: false,
                pitch_rows,
                show_note_names: false,
                scroll_x: 0.0,
                scroll_y: 0.0,
                selected_notes: Default::default(),
                selecting_rect: None,
                drag_hovered_note: None,
                drag_highlight_active: false,
                selected_sysex: None,
                sysex_hex_input: String::new(),
                sysex_panel_open: false,
                sysex_scroll_y: 0.0,
                tempo: 120.0,
                shift: false,
                drag_audition_note: None,
            },
            pitch_correction: PitchCorrectionSnapshot {
                zoom_x: 1.0,
                zoom_y: 1.0,
                scroll_x: 0.0,
                scroll_y: 0.0,
                roll: None,
                selected_points: Default::default(),
                dragging_points: None,
                selecting_rect: None,
                frame_likeness: MIN_PITCH_CORRECTION_FRAME_LIKENESS,
                inertia_ms: DEFAULT_PITCH_CORRECTION_INERTIA_MS,
                formant_compensation: DEFAULT_PITCH_CORRECTION_FORMANT_COMPENSATION,
                vibrato_depth: 1.0,
                content_kind: crate::app::options::PitchContentKind::Instrument,
                detector: crate::app::options::PitchCorrectionDetector::Neural,
                mode: crate::app::options::PitchCorrectionMode::Resynth,
                layers: Vec::new(),
                active_layers: None,
                primary_layer: None,
                drag_audition_note: None,
            },
        }
    }
}

impl AppState for WidgetState {
    fn piano_snapshot(&self) -> PianoSnapshot {
        self.piano.clone()
    }

    fn controller_snapshot(&self) -> ControllerSnapshot {
        self.controller.clone()
    }

    fn midi_edit_snapshot(&self) -> MidiEditSnapshot {
        self.midi_edit.clone()
    }

    fn pitch_correction_snapshot(&self) -> PitchCorrectionSnapshot {
        self.pitch_correction.clone()
    }
}
