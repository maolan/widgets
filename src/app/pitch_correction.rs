use crate::iced::{
    Background, Color, Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, mouse,
    widget::{
        Id, button, canvas,
        canvas::{Action as CanvasAction, Frame, Geometry, Path, Program},
        checkbox, column, container, mouse_area, pin, row, slider, text, vertical_slider,
    },
};
use crate::{
    app::message::AppMessage as Message,
    app::piano,
    app::state::{
        AppState, MIN_PITCH_CORRECTION_FRAME_LIKENESS, PitchCorrectionData, PitchCorrectionPoint,
    },
    midi::{
        H_ZOOM_MAX, H_ZOOM_MIN, KEYBOARD_WIDTH, MAIN_SPLIT_SPACING, MIDI_NOTE_COUNT,
        NOTES_PER_OCTAVE, OCTAVES, PITCH_MAX, TOOLS_STRIP_WIDTH, WHITE_KEY_HEIGHT,
        WHITE_KEYS_PER_OCTAVE,
    },
    multi_toggler::{LabelPosition, horizontal_multi_toggler},
};
use crate::{
    note_area::{
        NoteArea, PianoGridScrollCallbacks, PianoGridScrollLayout, PianoGridScrolls,
        piano_grid_scrollers,
    },
    piano::{OctaveKeyboard, Orientation},
};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

const PLAYHEAD_WIDTH_PX: f32 = 1.0;

pub struct PitchCorrection<S: AppState> {
    state: S,
}

impl<S: AppState> PitchCorrection<S> {
    const FRAME_LIKENESS_MIN: f32 = MIN_PITCH_CORRECTION_FRAME_LIKENESS;
    const FRAME_LIKENESS_MAX: f32 = 2.0;

    pub fn new(state: S) -> Self {
        Self { state }
    }

    pub fn zoom_x_to_slider(zoom_x: f32) -> f32 {
        (H_ZOOM_MIN + H_ZOOM_MAX - zoom_x).clamp(H_ZOOM_MIN, H_ZOOM_MAX)
    }

    pub fn slider_to_zoom_x(slider_value: f32) -> f32 {
        (H_ZOOM_MIN + H_ZOOM_MAX - slider_value).clamp(H_ZOOM_MIN, H_ZOOM_MAX)
    }

    pub fn view<'a>(
        &'a self,
        pixels_per_sample: f32,
        samples_per_bar: f32,
        playhead_x: Option<f32>,
    ) -> Element<'a, Message> {
        let (
            zoom_x,
            zoom_y,
            scroll_x,
            scroll_y,
            roll,
            selected_points,
            dragging_points,
            selecting_rect,
            frame_likeness,
            inertia_ms,
            formant_compensation,
            vibrato_depth,
            content_kind,
            detector,
            mode,
            layers,
            active_layers,
            primary_layer,
            drag_audition_note,
        ) = {
            let state = self.state.pitch_correction_snapshot();
            (
                state.zoom_x.max(1.0),
                state.zoom_y.max(1.0),
                state.scroll_x,
                state.scroll_y,
                state.roll.clone(),
                state.selected_points.clone(),
                state.dragging_points.clone(),
                state.selecting_rect,
                state
                    .frame_likeness
                    .clamp(Self::FRAME_LIKENESS_MIN, Self::FRAME_LIKENESS_MAX),
                state.inertia_ms.min(1000),
                state.formant_compensation,
                state.vibrato_depth,
                state.content_kind,
                state.detector,
                state.mode,
                state.layers.clone(),
                state.active_layers.clone(),
                state.primary_layer.clone(),
                state.drag_audition_note,
            )
        };
        let Some(roll) = roll else {
            return container(text("No audio clip selected for pitch correction."))
                .width(Length::Fill)
                .height(Length::Fill)
                .into();
        };

        let row_h = ((WHITE_KEY_HEIGHT * WHITE_KEYS_PER_OCTAVE as f32 / NOTES_PER_OCTAVE as f32)
            * zoom_y)
            .max(1.0);
        let pps = (pixels_per_sample * zoom_x).max(0.0001);
        let notes_w = (roll.clip_length_samples as f32 * pps).max(1.0);
        let notes_h = MIDI_NOTE_COUNT as f32 * row_h;

        let layer_colors = layers
            .iter()
            .filter_map(|layer| layer.color.map(|color| (layer.id.clone(), color)))
            .collect::<HashMap<_, _>>();
        let layer_buttons = layers.iter().fold(column![], |column, layer| {
            let active = active_layers
                .as_ref()
                .is_none_or(|selected| selected.contains(&layer.id));
            let label = if layer.generated {
                format!("  ↳ {}", layer.name)
            } else {
                layer.name.clone()
            };
            let label = if primary_layer.as_deref() == Some(&layer.id) {
                format!("{label} •")
            } else {
                label
            };
            let color = if active {
                Color::WHITE
            } else {
                Color::from_rgba(0.55, 0.55, 0.58, 0.65)
            };
            column.push(
                row![
                    button(text(label).size(11).color(color))
                        .on_press(Message::PitchCorrectionLayerSelected(layer.id.clone())),
                    button(text("M").size(10)).on_press(Message::PitchCorrectionLayerMuteChanged {
                        layer_id: layer.id.clone(),
                        muted: !layer.muted,
                    }),
                    button(text("S").size(10)).on_press(Message::PitchCorrectionLayerSoloChanged {
                        layer_id: layer.id.clone(),
                        solo: !layer.solo,
                    }),
                ]
                .spacing(3),
            )
        });

        let content = vec![
            pin(canvas(
                PitchRollCanvas::new(
                    roll.clone(),
                    selected_points,
                    dragging_points,
                    selecting_rect,
                    pps,
                    row_h,
                    None,
                )
                .with_layer_selection(active_layers, layer_colors)
                .with_vibrato_depth(vibrato_depth),
            )
            .width(Length::Fixed(notes_w))
            .height(Length::Fixed(notes_h)))
            .position(Point::new(0.0, 0.0))
            .into(),
        ];

        let notes_content = NoteArea {
            zoom_x,
            zoom_y,
            pixels_per_sample,
            samples_per_bar: Some(samples_per_bar),
            playhead_x,
            playhead_width: PLAYHEAD_WIDTH_PX,
            clip_length_samples: roll.clip_length_samples,
        }
        .view(content);

        let visible_names = HashMap::new();
        let active_pitch = drag_audition_note;
        let keyboard = (0..OCTAVES).fold(column![], |col, octave_idx| {
            let octave = (OCTAVES - 1 - octave_idx) as u8;
            let octave_h = piano::octave_note_count(octave) as f32 * row_h;
            let names = visible_names.clone();
            col.push(
                mouse_area(
                    container(
                        canvas(
                            OctaveKeyboard::new(
                                octave,
                                names,
                                Message::PianoKeyPressed,
                                Message::PianoKeyReleased,
                            )
                            .with_highlighted_pitch(active_pitch)
                            .with_orientation(Orientation::Degree270),
                        )
                        .width(Length::Fixed(KEYBOARD_WIDTH))
                        .height(Length::Fixed(octave_h)),
                    )
                    .id(Id::from(format!("kb_{octave}_{}", visible_names.len())))
                    .padding(0),
                )
                .on_move(move |position| {
                    let bounds = Rectangle {
                        x: 0.0,
                        y: 0.0,
                        width: KEYBOARD_WIDTH,
                        height: octave_h,
                    };
                    Message::PianoKeyHover(
                        crate::piano::note_at_in_range(
                            position,
                            bounds,
                            Orientation::Degree270,
                            piano::octave_note_count(octave),
                        )
                        .map(|(key, velocity)| (octave * 12 + key, velocity)),
                    )
                }),
            )
        });
        let keyboard = container(
            keyboard
                .width(Length::Fixed(KEYBOARD_WIDTH))
                .height(Length::Shrink),
        )
        .width(Length::Fixed(KEYBOARD_WIDTH))
        .height(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(0.12, 0.12, 0.12, 1.0))),
            ..container::Style::default()
        });
        let PianoGridScrolls {
            keyboard_scroll,
            note_scroll,
            h_scroll,
            v_scroll,
        } = piano_grid_scrollers(
            keyboard.into(),
            notes_content,
            PianoGridScrollLayout {
                notes_h,
                notes_w,
                scroll_x,
                scroll_y,
            },
            PianoGridScrollCallbacks {
                on_scroll_y: Message::PianoScrollYChanged,
                on_scroll_xy: |x, y| Message::PianoScrollChanged { x, y },
            },
        );
        let keyboard_scroll = mouse_area(keyboard_scroll).on_exit(Message::PianoKeyHover(None));

        let detector_controls = row![
            column![
                text("Detector").size(10),
                horizontal_multi_toggler(
                    ["no AI", "AI", "choir"],
                    match detector {
                        crate::app::options::PitchCorrectionDetector::Classic => 0,
                        crate::app::options::PitchCorrectionDetector::Neural => 1,
                        crate::app::options::PitchCorrectionDetector::Vespa => 2,
                    },
                    |index| {
                        Message::PitchCorrectionDetectorChanged(match index {
                            0 => crate::app::options::PitchCorrectionDetector::Classic,
                            1 => crate::app::options::PitchCorrectionDetector::Neural,
                            _ => crate::app::options::PitchCorrectionDetector::Vespa,
                        })
                    },
                )
                .label_position(LabelPosition::Right),
            ]
            .spacing(8)
        ]
        .spacing(2);
        let detector_controls = if matches!(
            detector,
            crate::app::options::PitchCorrectionDetector::Neural
        ) {
            detector_controls.push(
                column![
                    text("Content").size(10),
                    horizontal_multi_toggler(
                        ["instrument", "vocal"],
                        usize::from(matches!(
                            content_kind,
                            crate::app::options::PitchContentKind::Vocal
                        )),
                        |index| {
                            Message::PitchCorrectionContentKindChanged(if index == 0 {
                                crate::app::options::PitchContentKind::Instrument
                            } else {
                                crate::app::options::PitchContentKind::Vocal
                            })
                        },
                    )
                    .label_position(LabelPosition::Right),
                ]
                .spacing(8),
            )
        } else {
            detector_controls
        };

        let info_strip = container(
            column![
                text(format!("Frame likeness: {:.2}", frame_likeness)).size(10),
                slider(
                    Self::FRAME_LIKENESS_MIN..=Self::FRAME_LIKENESS_MAX,
                    frame_likeness,
                    Message::PitchCorrectionFrameLikenessChanged,
                )
                .step(0.05_f32),
                text(format!("Inertia: {} ms", inertia_ms)).size(10),
                slider(0..=1000, inertia_ms, Message::PitchCorrectionInertiaChanged).step(1_u16),
                text(format!("Vibrato depth: {:.0}%", vibrato_depth * 100.0)).size(10),
                slider(
                    0.0..=1.0,
                    vibrato_depth,
                    Message::PitchCorrectionVibratoDepthChanged
                )
                .step(0.01_f32),
                checkbox(formant_compensation)
                    .label("Formant compensation")
                    .on_toggle(Message::PitchCorrectionFormantCompensationChanged),
                detector_controls,
                text("Corrector").size(10),
                horizontal_multi_toggler(
                    ["no AI", "AI"],
                    usize::from(matches!(
                        mode,
                        crate::app::options::PitchCorrectionMode::Resynth
                    )),
                    |index| {
                        Message::PitchCorrectionModeChanged(if index == 0 {
                            crate::app::options::PitchCorrectionMode::Shift
                        } else {
                            crate::app::options::PitchCorrectionMode::Resynth
                        })
                    },
                )
                .label_position(LabelPosition::Right),
                button("Copy Harmony").on_press(Message::PitchCorrectionCopyHarmony),
                button("Export MIDI").on_press(Message::ClipExportPitchCorrectionMidi {
                    track_idx: roll.track_idx.clone(),
                    clip_idx: roll.clip_index,
                }),
                layer_buttons,
            ]
            .spacing(8)
            .width(Length::Fill),
        )
        .width(Length::Fixed(TOOLS_STRIP_WIDTH))
        .height(Length::Fill)
        .padding([8, 8])
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(0.10, 0.10, 0.12, 1.0))),
            ..container::Style::default()
        });

        let layout = row![
            row![
                info_strip,
                column![
                    row![keyboard_scroll, note_scroll]
                        .height(Length::Fill)
                        .width(Length::Fill),
                    row![
                        container("")
                            .width(Length::Fixed(KEYBOARD_WIDTH))
                            .height(Length::Fixed(16.0)),
                        row![
                            h_scroll,
                            slider(
                                H_ZOOM_MIN..=H_ZOOM_MAX,
                                Self::zoom_x_to_slider(zoom_x),
                                |value| Message::PianoZoomXChanged(Self::slider_to_zoom_x(value)),
                            )
                            .step(0.1_f32)
                            .width(Length::Fixed(100.0)),
                        ]
                        .spacing(8)
                        .width(Length::Fill),
                    ]
                ]
                .spacing(3)
                .width(Length::Fill)
                .height(Length::Fill),
            ]
            .spacing(MAIN_SPLIT_SPACING)
            .width(Length::Fill)
            .height(Length::Fill),
            column![
                v_scroll,
                vertical_slider(1.0..=8.0, zoom_y, Message::PianoZoomYChanged)
                    .step(0.1_f32)
                    .height(Length::Fixed(100.0)),
            ]
            .spacing(8)
            .height(Length::Fill),
        ];

        container(layout)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

#[derive(Debug, Clone)]
pub struct PitchRollCanvas {
    pub roll: PitchCorrectionData,
    pub selected_points: std::collections::HashSet<usize>,
    pub dragging_points: Option<crate::app::state::DraggingPitchCorrectionPoints>,
    pub selecting_rect: Option<(Point, Point)>,
    pixels_per_sample: f32,
    pub row_h: f32,
    playhead_x: Option<f32>,
    active_layers: Option<HashSet<String>>,
    layer_colors: HashMap<String, u32>,
    vibrato_depth: f32,
}

impl PitchRollCanvas {
    pub fn new(
        roll: PitchCorrectionData,
        selected_points: std::collections::HashSet<usize>,
        dragging_points: Option<crate::app::state::DraggingPitchCorrectionPoints>,
        selecting_rect: Option<(Point, Point)>,
        pixels_per_sample: f32,
        row_h: f32,
        playhead_x: Option<f32>,
    ) -> Self {
        Self {
            roll,
            selected_points,
            dragging_points,
            selecting_rect,
            pixels_per_sample,
            row_h,
            playhead_x,
            active_layers: None,
            layer_colors: HashMap::new(),
            vibrato_depth: 1.0,
        }
    }

    pub fn with_vibrato_depth(mut self, vibrato_depth: f32) -> Self {
        self.vibrato_depth = vibrato_depth.clamp(0.0, 1.0);
        self
    }

    pub fn with_layer_selection(
        mut self,
        active_layers: Option<HashSet<String>>,
        layer_colors: HashMap<String, u32>,
    ) -> Self {
        self.active_layers = active_layers;
        self.layer_colors = layer_colors;
        self
    }

    fn point_is_active(&self, point: &PitchCorrectionPoint) -> bool {
        match &point.layer_id {
            Some(layer_id) => self
                .active_layers
                .as_ref()
                .is_none_or(|active| active.contains(layer_id)),
            None => true,
        }
    }

    fn color_for_point(&self, point: &PitchCorrectionPoint) -> Color {
        let base = pitch_color(point);
        let Some(layer_id) = &point.layer_id else {
            return base;
        };
        let Some(rgb) = self.layer_colors.get(layer_id) else {
            return base;
        };
        if !self.point_is_active(point) {
            return Color { a: 0.16, ..base };
        }
        Color {
            r: ((rgb >> 16) & 0xff) as f32 / 255.0,
            g: ((rgb >> 8) & 0xff) as f32 / 255.0,
            b: (rgb & 0xff) as f32 / 255.0,
            a: base.a,
        }
    }

    pub fn point_bounds(&self, point: &PitchCorrectionPoint, bounds: Rectangle) -> Rectangle {
        let x = point.start_sample as f32 * self.pixels_per_sample;
        let width = (point.length_samples as f32 * self.pixels_per_sample).max(6.0);
        let y = (f32::from(PITCH_MAX) - point.target_midi_pitch.clamp(0.0, f32::from(PITCH_MAX))
            + 0.5)
            * self.row_h;
        let height = (self.row_h * (0.45 + 0.35 * point.clarity.clamp(0.0, 1.0))).max(6.0);
        Rectangle {
            x,
            y: (y - height * 0.5).clamp(0.0, bounds.height - height.min(bounds.height)),
            width,
            height: height.min(bounds.height.max(1.0)),
        }
    }

    fn draw_pitch_contour(&self, frame: &mut Frame, point: &PitchCorrectionPoint, rect: Rectangle) {
        let center_y =
            (f32::from(PITCH_MAX) - point.target_midi_pitch.clamp(0.0, f32::from(PITCH_MAX)) + 0.5)
                * self.row_h;
        let center = Path::line(
            Point::new(rect.x, center_y),
            Point::new(rect.x + rect.width, center_y),
        );
        frame.stroke(
            &center,
            canvas::Stroke::default()
                .with_width(1.0)
                .with_color(Color::from_rgba(0.95, 0.95, 0.95, 0.45)),
        );

        let mut previous = None;
        let point_end = point.start_sample.saturating_add(point.length_samples);
        for raw in self
            .roll
            .raw_points
            .iter()
            .filter(|raw| raw.layer_id == point.layer_id && raw.note_id == point.note_id)
            .filter(|raw| raw.start_sample >= point.start_sample && raw.start_sample <= point_end)
        {
            if raw.clarity < 0.5 {
                previous = None;
                continue;
            }
            let x = (raw.start_sample as f32 * self.pixels_per_sample)
                .clamp(rect.x, rect.x + rect.width);
            let deviation = raw.detected_midi_pitch - point.detected_midi_pitch;
            let y = (center_y - deviation * self.vibrato_depth * self.row_h)
                .clamp(rect.y, rect.y + rect.height);
            let current = Point::new(x, y);
            if let Some(previous) = previous {
                let line = Path::line(previous, current);
                frame.stroke(
                    &line,
                    canvas::Stroke::default()
                        .with_width(1.25)
                        .with_color(Color::from_rgba(0.98, 0.98, 0.98, 0.9)),
                );
            }
            previous = Some(current);
        }
    }

    fn hit_test(&self, position: Point, bounds: Rectangle) -> Option<usize> {
        self.roll
            .points
            .iter()
            .enumerate()
            .rev()
            .find_map(|(idx, point)| {
                if !self.point_is_active(point) {
                    return None;
                }
                let rect = self.point_bounds(point, bounds);
                (position.x >= rect.x
                    && position.x <= rect.x + rect.width
                    && position.y >= rect.y
                    && position.y <= rect.y + rect.height)
                    .then_some(idx)
            })
    }
}

#[derive(Default)]
pub struct PitchRollCanvasState {
    pub drag_start: Option<Point>,
    pub dragging_mode: PitchDraggingMode,
    pub last_click: Option<(usize, Instant)>,
    pub selection_dragged: bool,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum PitchDraggingMode {
    #[default]
    None,
    DraggingPoints,
    SelectingRect,
}

impl Program<Message> for PitchRollCanvas {
    type State = PitchRollCanvasState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<CanvasAction<Message>> {
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => {
                if let Some(position) = cursor.position_in(bounds) {
                    return Some(
                        CanvasAction::publish(Message::PitchCorrectionDrawNote { position })
                            .and_capture(),
                    );
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(position) = cursor.position_in(bounds) {
                    state.drag_start = Some(position);
                    state.selection_dragged = false;
                    if let Some(point_index) = self.hit_test(position, bounds) {
                        let now = Instant::now();
                        let double_click = state
                            .last_click
                            .map(|(last_idx, last_time)| {
                                last_idx == point_index
                                    && now.duration_since(last_time) <= Duration::from_millis(350)
                            })
                            .unwrap_or(false);
                        state.last_click = Some((point_index, now));
                        if double_click {
                            state.drag_start = None;
                            state.dragging_mode = PitchDraggingMode::None;
                            return Some(
                                CanvasAction::publish(Message::PitchCorrectionSnapToNearest {
                                    point_index,
                                })
                                .and_capture(),
                            );
                        }
                        state.dragging_mode = PitchDraggingMode::DraggingPoints;
                        return Some(
                            CanvasAction::publish(Message::PitchCorrectionPointClick {
                                point_index,
                                position,
                            })
                            .and_capture(),
                        );
                    }
                    state.last_click = None;
                    state.dragging_mode = PitchDraggingMode::SelectingRect;
                    return Some(
                        CanvasAction::publish(Message::PitchCorrectionSelectRectStart { position })
                            .and_capture(),
                    );
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if state.drag_start.is_some()
                    && let Some(position) = cursor.position_in(bounds)
                {
                    match state.dragging_mode {
                        PitchDraggingMode::DraggingPoints => {
                            return Some(
                                CanvasAction::publish(Message::PitchCorrectionPointsDrag {
                                    position,
                                })
                                .and_capture(),
                            );
                        }
                        PitchDraggingMode::SelectingRect => {
                            if let Some(start) = state.drag_start
                                && ((position.x - start.x).abs() > 2.0
                                    || (position.y - start.y).abs() > 2.0)
                            {
                                state.selection_dragged = true;
                            }
                            return Some(
                                CanvasAction::publish(Message::PitchCorrectionSelectRectDrag {
                                    position,
                                })
                                .and_capture(),
                            );
                        }
                        PitchDraggingMode::None => {}
                    }
                }
            }
            Event::Mouse(mouse::Event::WheelScrolled { .. }) if state.drag_start.is_some() => {
                state.drag_start = None;
                state.dragging_mode = PitchDraggingMode::None;
                state.selection_dragged = false;
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                if state.drag_start.is_some() =>
            {
                let mode = state.dragging_mode;
                state.drag_start = None;
                state.dragging_mode = PitchDraggingMode::None;
                return match mode {
                    PitchDraggingMode::DraggingPoints => Some(
                        CanvasAction::publish(Message::PitchCorrectionPointsEndDrag).and_capture(),
                    ),
                    PitchDraggingMode::SelectingRect => {
                        let message = if state.selection_dragged {
                            Message::PitchCorrectionSelectRectEnd
                        } else {
                            Message::PitchCorrectionClearSelection
                        };
                        state.selection_dragged = false;
                        Some(CanvasAction::publish(message).and_capture())
                    }
                    PitchDraggingMode::None => None,
                };
            }
            _ => {}
        }
        None
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let dragging_map = self.dragging_points.as_ref().map(|dragging| {
            let delta_y = dragging.current_point.y - dragging.start_point.y;
            let delta_pitch = -(delta_y / self.row_h.max(1.0));
            dragging
                .point_indices
                .iter()
                .copied()
                .zip(dragging.original_points.iter().cloned())
                .map(|(idx, mut point)| {
                    point.target_midi_pitch = (point.target_midi_pitch + delta_pitch)
                        .clamp(0.0, f32::from(PITCH_MAX) + 0.999);
                    (idx, point)
                })
                .collect::<std::collections::HashMap<usize, PitchCorrectionPoint>>()
        });
        for (idx, point) in self.roll.points.iter().enumerate() {
            let display_point = dragging_map
                .as_ref()
                .and_then(|map| map.get(&idx))
                .unwrap_or(point);
            let rect_bounds = self.point_bounds(display_point, bounds);
            let rect = Path::rounded_rectangle(
                Point::new(rect_bounds.x, rect_bounds.y),
                Size::new(rect_bounds.width, rect_bounds.height),
                crate::iced::border::Radius::from(2.0),
            );
            frame.fill(&rect, self.color_for_point(display_point));
            self.draw_pitch_contour(&mut frame, display_point, rect_bounds);
            if self.selected_points.contains(&idx) {
                frame.stroke(
                    &rect,
                    canvas::Stroke::default()
                        .with_width(2.0)
                        .with_color(Color::from_rgba(1.0, 0.95, 0.72, 0.95)),
                );
            }
        }
        if let Some(playhead_x) = self.playhead_x {
            let line = Path::rectangle(
                Point::new(playhead_x.clamp(0.0, bounds.width), 0.0),
                Size::new(1.0, bounds.height),
            );
            frame.fill(&line, Color::from_rgba(0.95, 0.18, 0.14, 0.95));
        }
        if let Some((start, end)) = self.selecting_rect {
            let left = start.x.min(end.x);
            let top = start.y.min(end.y);
            let width = (start.x - end.x).abs().max(1.0);
            let height = (start.y - end.y).abs().max(1.0);
            let rect = Path::rectangle(Point::new(left, top), Size::new(width, height));
            frame.fill(&rect, Color::from_rgba(0.72, 0.82, 1.0, 0.12));
            frame.stroke(
                &rect,
                canvas::Stroke::default()
                    .with_width(1.0)
                    .with_color(Color::from_rgba(0.82, 0.90, 1.0, 0.9)),
            );
        }
        vec![frame.into_geometry()]
    }
}

pub fn pitch_color(point: &PitchCorrectionPoint) -> Color {
    let clarity = point.clarity.clamp(0.0, 1.0);
    Color {
        r: 0.35 + 0.35 * clarity,
        g: 0.55 + 0.25 * clarity,
        b: 0.82,
        a: 0.55 + 0.35 * clarity,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::message::AppMessage;
    use crate::app::state::WidgetState;
    use crate::app::state::{PitchCorrectionData, PitchCorrectionPoint};
    use crate::iced::{
        Event, Size,
        widget::canvas::{Action as CanvasAction, Program},
    };
    use crate::iced::{Point, Rectangle, event, mouse};
    use crate::midi::{H_ZOOM_MAX, H_ZOOM_MIN};
    use std::time::Instant;

    fn action_message(action: CanvasAction<AppMessage>) -> (Option<AppMessage>, event::Status) {
        let (message, _redraw, status) = action.into_inner();
        (message, status)
    }

    fn sample_roll() -> PitchCorrectionData {
        PitchCorrectionData {
            track_idx: "Track".to_string(),
            clip_index: 0,
            clip_name: "clip.wav".to_string(),
            clip_length_samples: 128,
            frame_likeness: 0.5,
            raw_points: Vec::new(),
            points: vec![PitchCorrectionPoint {
                layer_id: None,
                note_id: None,
                start_sample: 10,
                length_samples: 8,
                detected_midi_pitch: 60.0,
                target_midi_pitch: 60.0,
                clarity: 1.0,
            }],
        }
    }

    #[test]
    fn update_double_clicking_point_snaps_to_nearest_pitch() {
        let canvas = PitchRollCanvas::new(
            sample_roll(),
            std::collections::HashSet::new(),
            None,
            None,
            2.0,
            10.0,
            None,
        );
        let point = canvas.point_bounds(
            &canvas.roll.points[0],
            Rectangle::new(Point::ORIGIN, Size::new(400.0, 400.0)),
        );
        let cursor = mouse::Cursor::Available(Point::new(point.x + 1.0, point.y + 1.0));
        let mut state = PitchRollCanvasState {
            last_click: Some((0, Instant::now())),
            ..PitchRollCanvasState::default()
        };

        let action = canvas
            .update(
                &mut state,
                &Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Rectangle::new(Point::ORIGIN, Size::new(400.0, 400.0)),
                cursor,
            )
            .expect("action");

        let (message, status) = action_message(action);
        match message {
            Some(AppMessage::PitchCorrectionSnapToNearest { point_index }) => {
                assert_eq!(point_index, 0);
            }
            other => panic!("unexpected message: {other:?}"),
        }
        assert_eq!(status, event::Status::Captured);
        assert!(state.drag_start.is_none());
        assert!(matches!(state.dragging_mode, PitchDraggingMode::None));
    }

    #[test]
    fn update_clicking_empty_space_starts_selection() {
        let canvas = PitchRollCanvas::new(
            sample_roll(),
            std::collections::HashSet::new(),
            None,
            None,
            2.0,
            10.0,
            None,
        );
        let mut state = PitchRollCanvasState::default();
        let cursor = mouse::Cursor::Available(Point::new(150.0, 150.0));

        let action = canvas
            .update(
                &mut state,
                &Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Rectangle::new(Point::ORIGIN, Size::new(400.0, 400.0)),
                cursor,
            )
            .expect("action");

        let (message, status) = action_message(action);
        match message {
            Some(AppMessage::PitchCorrectionSelectRectStart { position }) => {
                assert_eq!(position, Point::new(150.0, 150.0));
            }
            other => panic!("unexpected message: {other:?}"),
        }
        assert_eq!(status, event::Status::Captured);
        assert_eq!(state.drag_start, Some(Point::new(150.0, 150.0)));
        assert!(matches!(
            state.dragging_mode,
            PitchDraggingMode::SelectingRect
        ));
    }

    #[test]
    fn zoom_x_to_slider_roundtrip() {
        let original = 1.5;
        let slider = PitchCorrection::<WidgetState>::zoom_x_to_slider(original);
        let back = PitchCorrection::<WidgetState>::slider_to_zoom_x(slider);
        assert!((back - original).abs() < 0.001);
    }

    #[test]
    fn inactive_layer_is_not_hit_tested() {
        let mut roll = sample_roll();
        roll.points[0].layer_id = Some("alto".to_string());
        let canvas = PitchRollCanvas::new(
            roll,
            std::collections::HashSet::new(),
            None,
            None,
            2.0,
            10.0,
            None,
        )
        .with_layer_selection(Some(HashSet::new()), HashMap::new());
        let rect = canvas.point_bounds(
            &canvas.roll.points[0],
            Rectangle::new(Point::ORIGIN, Size::new(400.0, 400.0)),
        );
        let position = Point::new(rect.x + 1.0, rect.y + 1.0);
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(400.0, 400.0));
        assert_eq!(canvas.hit_test(position, bounds), None);

        let canvas =
            canvas.with_layer_selection(Some(HashSet::from(["alto".to_string()])), HashMap::new());
        assert_eq!(canvas.hit_test(position, bounds), Some(0));
    }

    #[test]
    fn pitch_color_returns_color() {
        let point = PitchCorrectionPoint {
            layer_id: None,
            note_id: None,
            start_sample: 0,
            length_samples: 100,
            detected_midi_pitch: 60.0,
            target_midi_pitch: 60.0,
            clarity: 0.8,
        };
        let color = pitch_color(&point);
        assert!(color.a > 0.0);
    }

    #[test]
    fn pitch_correction_new_creates_instance() {
        let pc = PitchCorrection::<WidgetState>::new(WidgetState::default());
        let _ = &pc;
    }

    #[test]
    fn pitch_roll_canvas_state_default() {
        let state = PitchRollCanvasState::default();
        assert!(state.drag_start.is_none());
        assert!(matches!(state.dragging_mode, PitchDraggingMode::None));
    }

    #[test]
    fn slider_to_zoom_x_clamps_to_range() {
        let zoom = PitchCorrection::<WidgetState>::slider_to_zoom_x(0.5);
        assert!(zoom >= H_ZOOM_MIN);
        assert!(zoom <= H_ZOOM_MAX);
    }
}
