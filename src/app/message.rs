use crate::app::options::*;
use crate::midi::{MpeExpressionPoint, PianoControllerLane, PianoNrpnKind, PianoRpnKind};
use iced::Point;

#[derive(Debug, Clone)]
pub struct PianoControllerEditData {
    pub sample: usize,
    pub controller: u8,
    pub value: u8,
    pub channel: u8,
}

#[derive(Debug, Clone)]
pub enum AppMessage {
    None,

    PianoZoomXChanged(f32),

    PianoZoomYChanged(f32),

    PianoScrollChanged {
        x: f32,
        y: f32,
    },

    PianoScrollXChanged(f32),

    PianoScrollYChanged(f32),

    PianoSysExScrollYChanged(f32),

    PianoKeyPressed(u8, u8),

    PianoKeyReleased(u8),

    PianoKeyHover(Option<(u8, u8)>),

    PianoNoteClick {
        note_index: usize,
        position: Point,
    },

    PianoNotesDrag {
        position: Point,
        note_index: Option<usize>,
    },

    PianoNotesEndDrag,

    PitchCorrectionPointClick {
        point_index: usize,
        position: Point,
    },

    PitchCorrectionSnapToNearest {
        point_index: usize,
    },

    PitchCorrectionPointsDrag {
        position: Point,
    },

    PitchCorrectionPointsEndDrag,

    PitchCorrectionSelectRectStart {
        position: Point,
    },

    PitchCorrectionSelectRectDrag {
        position: Point,
    },

    PitchCorrectionSelectRectEnd,

    PitchCorrectionClearSelection,
    PitchCorrectionLayerSelected(String),
    PitchCorrectionVibratoDepthChanged(f32),
    PitchCorrectionCopyHarmony,
    PitchCorrectionDrawNote {
        position: Point,
    },
    PitchCorrectionLayerMuteChanged {
        layer_id: String,
        muted: bool,
    },
    PitchCorrectionLayerSoloChanged {
        layer_id: String,
        solo: bool,
    },

    PitchCorrectionFrameLikenessChanged(f32),

    PitchCorrectionInertiaChanged(u16),

    PitchCorrectionFormantCompensationChanged(bool),

    PitchCorrectionContentKindChanged(crate::app::options::PitchContentKind),

    PitchCorrectionDetectorChanged(crate::app::options::PitchCorrectionDetector),

    PitchCorrectionModeChanged(crate::app::options::PitchCorrectionMode),

    PianoNoteResizeStart {
        note_index: usize,
        position: Point,
        resize_start: bool,
    },

    PianoNoteResizeDrag {
        position: Point,
    },

    PianoNoteResizeEnd,

    PianoSelectRectStart {
        position: Point,
    },

    PianoSelectRectDrag {
        position: Point,
    },

    PianoSelectRectEnd,

    PianoCreateNoteStart {
        position: Point,
        repeat: bool,
    },

    PianoCreateNoteDrag {
        position: Point,
    },

    PianoCreateNoteEnd {
        position: Point,
    },

    PianoAdjustVelocity {
        note_index: usize,
        delta: i8,
    },

    PianoSetVelocity {
        note_index: usize,
        velocity: u8,
    },

    PianoAdjustController {
        controller_index: usize,
        delta: i8,
    },

    PianoSetControllerValue {
        controller_index: usize,
        value: u8,
    },

    PianoInsertControllers {
        controllers: Vec<PianoControllerEditData>,
    },

    PianoSysExSelect(Option<usize>),

    PianoSysExOpenEditor(Option<usize>),

    PianoSysExCloseEditor,

    PianoSysExHexInput(String),

    PianoSysExAdd,

    PianoSysExUpdate,

    PianoSysExDelete,

    PianoSysExMove {
        index: usize,
        sample: usize,
    },

    DrumNoteSelected(usize),

    DrumNoteDragHover {
        note_index: Option<usize>,
    },

    DrumNoteDragEnd,

    DrumNoteCreate {
        start_sample: usize,
        end_sample: usize,
        pitch: u8,
        repeat: bool,
    },

    DrumNoteDelete(usize),

    DrumNoteMove {
        note_index: usize,
        delta_samples: i64,
        target_pitch: u8,
    },

    DrumSelectRectStart {
        position: Point,
    },

    DrumSelectRectDrag {
        position: Point,
    },

    DrumSelectRectEnd,

    PianoControllerLaneSelected(PianoControllerLane),

    PianoControllerLaneFullHeightToggled,

    MidiEditorViewModeSelected(MidiEditorViewMode),

    PianoControllerKindSelected(u8),

    PianoVelocityKindSelected(PianoVelocityKind),

    PianoRpnKindSelected(PianoRpnKind),

    PianoNrpnKindSelected(PianoNrpnKind),

    PianoScaleSelectedNotes,

    PianoScaleRootSelected(PianoScaleRoot),

    PianoHideOutOfScale(bool),

    PianoShowNoteNames(bool),

    PianoChordSelectedNotes,

    PianoScaleChordSelected(PianoScaleChordSelection),

    PianoLegatoSelectedNotes,

    PianoVelocityShapeSelectedNotes,

    PianoVelocityShapeAmountChanged(f32),

    PianoQuantizeSelectedNotes,

    PianoHumanizeSelectedNotes,

    PianoGrooveSelectedNotes,

    PianoHumanizeTimeAmountChanged(f32),

    PianoHumanizeVelocityAmountChanged(f32),

    PianoGrooveAmountChanged(f32),

    PianoDeleteNotes {
        note_indices: Vec<usize>,
    },

    PianoDeleteControllers {
        controller_indices: Vec<usize>,
    },

    PianoSetMpeValue {
        note_index: usize,
        lane: PianoControllerLane,
        point_index: usize,
        value: u16,
    },

    PianoInsertMpePoints {
        note_index: usize,
        lane: PianoControllerLane,
        points: Vec<MpeExpressionPoint>,
    },

    PianoDeleteMpePoints {
        note_index: usize,
        lane: PianoControllerLane,
        point_indices: Vec<usize>,
    },

    ClipExportPitchCorrectionMidi {
        track_idx: String,
        clip_idx: usize,
    },
}
