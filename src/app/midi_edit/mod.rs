use crate::iced::{
    Background, Border, Color, Element, Length, Point,
    widget::{
        Id, Stack, button, canvas, checkbox, column, container, mouse_area, pick_list, pin, row,
        scrollable, slider, text, text_input, vertical_slider,
    },
};
use crate::iced_aw::{
    menu::{DrawPath, Item, Menu as IcedMenu},
    menu_bar,
};
use crate::{
    app::controller::ControllerRollInteraction,
    app::controller::lane_curve_points,
    app::curve::CurveCanvas,
    app::message::AppMessage as Message,
    app::options::MidiEditorViewMode,
    app::piano::{self, PianoRollInteraction},
    app::state::AppState,
    menu::{menu_dropdown, menu_item},
    midi::{
        KEYBOARD_WIDTH, MAIN_SPLIT_SPACING, NOTES_PER_OCTAVE, OCTAVES, PianoControllerLane,
        TOOLS_STRIP_WIDTH, WHITE_KEY_HEIGHT, WHITE_KEYS_PER_OCTAVE,
    },
};
use crate::{
    controller::{self, ControllerKindOption},
    multi_toggler::{LabelPosition, horizontal_multi_toggler},
    note_area::{
        NoteArea, PianoGridScrollCallbacks, PianoGridScrollLayout, PianoGridScrolls,
        piano_grid_scrollers,
    },
    piano::{OctaveKeyboard, Orientation},
    piano_roll::PianoRoll,
    vertical_scrollbar::VerticalScrollbar,
};
use std::collections::HashMap;

const PLAYHEAD_WIDTH_PX: f32 = 1.0;

#[derive(Debug)]
pub struct MIDIEdit<S: AppState> {
    state: S,
    midnam_note_names: HashMap<u8, String>,
}

pub use crate::midi::{CTRL_SCROLL_ID, KEYS_SCROLL_ID, NOTES_SCROLL_ID, SYSEX_SCROLL_ID};

mod controls;
mod menu;
use menu::populated_menu_item;

impl<S: AppState> MIDIEdit<S> {
    pub fn new(state: S) -> Self {
        Self {
            state,
            midnam_note_names: HashMap::new(),
        }
    }

    pub fn set_midnam_note_names(&mut self, names: &HashMap<u8, String>) {
        self.midnam_note_names = names.clone();
    }

    pub fn view(
        &self,
        pixels_per_sample: f32,
        samples_per_bar: f32,
        playhead_x: Option<f32>,
        step_cursor_x: Option<f32>,
    ) -> Element<'_, Message> {
        let state = self.state.midi_edit_snapshot();
        let zoom_x = state.zoom_x;
        let mut zoom_y = state.zoom_y;
        let controller_lane = state.controller_lane;
        let controller_lane_full_height = state.controller_lane_full_height;
        let scale_root = state.scale_root;
        let scale = state.scale;
        let hide_out_of_scale = state.hide_out_of_scale;
        let pitch_rows = state.pitch_rows.clone();

        let Some(roll) = state.roll.as_ref() else {
            return container(text("No MIDI clip selected."))
                .width(Length::Fill)
                .height(Length::Fill)
                .into();
        };
        let roll = roll.clone();

        let notes_content: Element<'_, Message>;
        let notes_h: f32;

        let show_note_names = state.show_note_names;
        let empty_names: HashMap<u8, String> = HashMap::new();
        let visible_names = if show_note_names {
            &self.midnam_note_names
        } else {
            &empty_names
        };

        let editor_view_mode = state.editor_view_mode;

        if controller_lane_full_height {
            let (row_count, row_height_per_zoom) =
                if matches!(editor_view_mode, MidiEditorViewMode::DrumGrid) {
                    let mut drum_rows: std::collections::HashSet<u8> =
                        roll.notes.iter().map(|note| note.pitch).collect();
                    drum_rows.extend(crate::midi::GM_DRUM_MAP.iter().map(|(pitch, _)| *pitch));
                    if show_note_names {
                        drum_rows.extend(visible_names.keys().copied());
                    }
                    (drum_rows.len(), 24.0)
                } else {
                    (
                        pitch_rows.pitches().len(),
                        WHITE_KEY_HEIGHT * WHITE_KEYS_PER_OCTAVE as f32 / NOTES_PER_OCTAVE as f32,
                    )
                };
            let natural_notes_h = row_count as f32 * (row_height_per_zoom * zoom_y).max(1.0);
            let normal_ctrl_h =
                (controller::controller_lane_line_count(controller_lane).max(1) as f32).max(140.0);
            let expanded_height = natural_notes_h + normal_ctrl_h + 3.0;
            zoom_y = (expanded_height / row_count.max(1) as f32 / row_height_per_zoom)
                .max(1.0 / row_height_per_zoom);
        }

        let keyboard_scroll: Element<'_, Message> =
            if matches!(editor_view_mode, MidiEditorViewMode::DrumGrid) {
                let mut drum_rows: Vec<u8> = roll
                    .notes
                    .iter()
                    .map(|n| n.pitch)
                    .collect::<std::collections::HashSet<_>>()
                    .into_iter()
                    .collect();
                for (pitch, _) in crate::midi::GM_DRUM_MAP {
                    if !drum_rows.contains(pitch) {
                        drum_rows.push(*pitch);
                    }
                }
                if show_note_names {
                    for pitch in visible_names.keys() {
                        if !drum_rows.contains(pitch) {
                            drum_rows.push(*pitch);
                        }
                    }
                }
                drum_rows.sort();

                let drum_row_h = (24.0 * zoom_y).max(1.0);
                notes_h = drum_rows.len() as f32 * drum_row_h;
                let pps = (pixels_per_sample * zoom_x).max(0.0001);
                let notes_w = (roll.clip_length_samples as f32 * pps).max(1.0);

                let mut drum_layers: Vec<Element<'_, Message>> = vec![];

                for (idx, _pitch) in drum_rows.iter().enumerate() {
                    let is_even = idx % 2 == 0;
                    drum_layers.push(
                        pin(container("")
                            .width(Length::Fixed(notes_w))
                            .height(Length::Fixed(drum_row_h))
                            .style(move |_theme| container::Style {
                                background: Some(Background::Color(if is_even {
                                    Color::from_rgba(0.10, 0.10, 0.12, 0.85)
                                } else {
                                    Color::from_rgba(0.13, 0.13, 0.15, 0.85)
                                })),
                                ..container::Style::default()
                            }))
                        .position(Point::new(0.0, idx as f32 * drum_row_h))
                        .into(),
                    );
                }

                if let Some(samples_per_bar) = Some(samples_per_bar) {
                    let beat_samples = (samples_per_bar / 4.0).max(1.0);
                    let mut beat = 0usize;
                    loop {
                        let x = beat as f32 * beat_samples * pps;
                        if x > notes_w {
                            break;
                        }
                        let bar_line = beat.is_multiple_of(4);
                        drum_layers.push(
                            pin(container("")
                                .width(Length::Fixed(if bar_line { 2.0 } else { 1.0 }))
                                .height(Length::Fixed(notes_h))
                                .style(move |_theme| container::Style {
                                    background: Some(Background::Color(Color {
                                        r: if bar_line { 0.5 } else { 0.35 },
                                        g: if bar_line { 0.5 } else { 0.35 },
                                        b: if bar_line { 0.55 } else { 0.35 },
                                        a: 0.45,
                                    })),
                                    ..container::Style::default()
                                }))
                            .position(Point::new(x, 0.0))
                            .into(),
                        );
                        beat += 1;
                    }
                }

                for (note_idx, note) in roll.notes.iter().enumerate() {
                    if let Some(row_idx) = drum_rows.iter().position(|&p| p == note.pitch) {
                        let color = if controller_lane_full_height {
                            Color::BLACK
                        } else {
                            crate::piano::note_color(note.velocity, note.channel)
                        };
                        let is_selected = if state.drag_highlight_active {
                            state.drag_hovered_note == Some(note_idx)
                        } else {
                            state.selected_notes.contains(&note_idx)
                        };
                        let x = note.start_sample as f32 * pps;
                        let y = row_idx as f32 * drum_row_h + (drum_row_h - 10.0) / 2.0;
                        drum_layers.push(
                            pin(container("")
                                .width(Length::Fixed(10.0))
                                .height(Length::Fixed(10.0))
                                .style(move |_theme| container::Style {
                                    background: Some(Background::Color(color)),
                                    border: if is_selected {
                                        Border {
                                            color: Color::from_rgb(0.9, 0.7, 0.3),
                                            width: 2.0,
                                            radius: 5.0.into(),
                                        }
                                    } else {
                                        Border::default().rounded(5.0)
                                    },
                                    ..container::Style::default()
                                }))
                            .position(Point::new(x, y))
                            .into(),
                        );
                    }
                }

                if let Some(x) = playhead_x {
                    drum_layers.push(
                        pin(container("")
                            .width(Length::Fixed(PLAYHEAD_WIDTH_PX))
                            .height(Length::Fixed(notes_h))
                            .style(|_theme| container::Style {
                                background: Some(Background::Color(Color::from_rgba(
                                    0.95, 0.18, 0.14, 0.95,
                                ))),
                                ..container::Style::default()
                            }))
                        .position(Point::new(x.max(0.0), 0.0))
                        .into(),
                    );
                }

                let mut drum_interaction = crate::drum::DrumRollInteraction::new(
                    roll.notes.clone(),
                    pixels_per_sample,
                    zoom_x,
                    drum_rows.clone(),
                    drum_row_h,
                    state.selecting_rect,
                    state.selected_notes.clone(),
                );
                drum_interaction.repeat_create = state.shift;
                let drum_canvas: Element<'_, crate::drum::DrumMessage> =
                    crate::iced::widget::canvas(drum_interaction)
                        .width(Length::Fixed(notes_w))
                        .height(Length::Fixed(notes_h))
                        .into();
                let mapped_drum_canvas: Element<'_, Message> = drum_canvas.map(|msg| match msg {
                    crate::drum::DrumMessage::NoteSelected(idx) => Message::DrumNoteSelected(idx),
                    crate::drum::DrumMessage::NoteDragHover { note_index } => {
                        Message::DrumNoteDragHover { note_index }
                    }
                    crate::drum::DrumMessage::NoteDragEnd => Message::DrumNoteDragEnd,
                    crate::drum::DrumMessage::ClearSelection => {
                        Message::DrumNoteSelected(usize::MAX)
                    }
                    crate::drum::DrumMessage::NoteCreate {
                        start_sample,
                        end_sample,
                        pitch,
                        repeat,
                    } => Message::DrumNoteCreate {
                        start_sample,
                        end_sample,
                        pitch,
                        repeat,
                    },
                    crate::drum::DrumMessage::NoteDelete(idx) => Message::DrumNoteDelete(idx),
                    crate::drum::DrumMessage::NoteMove {
                        note_index,
                        delta_samples,
                        target_pitch,
                    } => Message::DrumNoteMove {
                        note_index,
                        delta_samples,
                        target_pitch,
                    },
                    crate::drum::DrumMessage::AdjustVelocity { note_index, delta } => {
                        Message::PianoAdjustVelocity { note_index, delta }
                    }
                    crate::drum::DrumMessage::SelectRectStart { position } => {
                        Message::DrumSelectRectStart { position }
                    }
                    crate::drum::DrumMessage::SelectRectDrag { position } => {
                        Message::DrumSelectRectDrag { position }
                    }
                    crate::drum::DrumMessage::SelectRectEnd => Message::DrumSelectRectEnd,
                });
                drum_layers.push(
                    pin(mapped_drum_canvas)
                        .position(Point::new(0.0, 0.0))
                        .into(),
                );

                notes_content = Stack::from_vec(drum_layers)
                    .width(Length::Fixed(notes_w))
                    .height(Length::Fixed(notes_h))
                    .into();

                let sidebar_rows =
                    drum_rows
                        .iter()
                        .enumerate()
                        .fold(column![], |col, (idx, pitch)| {
                            let active = state.drag_audition_note == Some(*pitch);
                            let name = if show_note_names {
                                visible_names
                                    .get(pitch)
                                    .cloned()
                                    .or_else(|| {
                                        crate::midi::GM_DRUM_MAP
                                            .iter()
                                            .find(|(p, _)| *p == *pitch)
                                            .map(|&(_, name): &(u8, &str)| name.to_string())
                                    })
                                    .unwrap_or_else(|| format!("Note {}", pitch))
                            } else {
                                format!("Note {}", pitch)
                            };
                            col.push(
                                mouse_area(
                                    container(
                                        row![
                                            text(format!("{}", pitch))
                                                .size(9)
                                                .width(Length::Fixed(28.0)),
                                            text(name).size(10).width(Length::Fill),
                                        ]
                                        .spacing(2),
                                    )
                                    .width(Length::Fill)
                                    .height(Length::Fixed(drum_row_h))
                                    .padding([2, 4])
                                    .style(move |_theme| {
                                        container::Style {
                                            background: Some(Background::Color(if active {
                                                Color::from_rgb(0.0, 0.5, 1.0)
                                            } else if idx % 2 == 0 {
                                                Color::from_rgba(0.10, 0.10, 0.12, 1.0)
                                            } else {
                                                Color::from_rgba(0.13, 0.13, 0.15, 1.0)
                                            })),
                                            ..container::Style::default()
                                        }
                                    }),
                                )
                                .on_enter(Message::PianoKeyHover(Some((*pitch, 100))))
                                .on_press(Message::PianoKeyPressed(*pitch, 100))
                                .on_release(Message::PianoKeyReleased(*pitch)),
                            )
                        });

                container(mouse_area(sidebar_rows).on_exit(Message::PianoKeyHover(None)))
                    .width(Length::Fixed(KEYBOARD_WIDTH))
                    .height(Length::Fill)
                    .style(move |_theme| container::Style {
                        background: Some(Background::Color(Color {
                            r: 0.12,
                            g: 0.12,
                            b: 0.12,
                            a: 1.0,
                        })),
                        ..container::Style::default()
                    })
                    .into()
            } else {
                notes_h = pitch_rows.pitches().len() as f32
                    * ((WHITE_KEY_HEIGHT * WHITE_KEYS_PER_OCTAVE as f32 / NOTES_PER_OCTAVE as f32)
                        * zoom_y)
                        .max(1.0);

                notes_content = NoteArea {
                    zoom_x,
                    zoom_y,
                    pixels_per_sample,
                    samples_per_bar: Some(samples_per_bar),
                    playhead_x,
                    playhead_width: PLAYHEAD_WIDTH_PX,
                    clip_length_samples: roll.clip_length_samples,
                }
                .view_with_rows(
                    {
                        let piano_roll = PianoRoll::new(
                            roll.notes.clone(),
                            roll.clip_length_samples,
                            zoom_y,
                            pixels_per_sample,
                            zoom_x,
                            crate::iced::widget::canvas(PianoRollInteraction::new(
                                self.state.clone(),
                                pixels_per_sample,
                            ))
                            .width(Length::Fixed(
                                (roll.clip_length_samples as f32
                                    * (pixels_per_sample * zoom_x).max(0.0001))
                                .max(1.0),
                            ))
                            .height(Length::Fixed(notes_h))
                            .into(),
                        );
                        let piano_roll = if controller_lane_full_height {
                            piano_roll.with_note_color(Color::BLACK)
                        } else {
                            piano_roll
                        };
                        let piano_roll = if hide_out_of_scale {
                            piano_roll.with_scale_filter(scale_root.semitone(), scale.intervals())
                        } else {
                            piano_roll
                        };
                        let mut piano_layers: Vec<Element<'_, Message>> =
                            vec![piano_roll.into_element()];

                        if let Some(x) = step_cursor_x {
                            piano_layers.push(
                                pin(container("")
                                    .width(Length::Fixed(PLAYHEAD_WIDTH_PX))
                                    .height(Length::Fixed(notes_h))
                                    .style(|_theme| container::Style {
                                        background: Some(Background::Color(Color::from_rgba(
                                            0.18, 0.95, 0.95, 0.95,
                                        ))),
                                        ..container::Style::default()
                                    }))
                                .position(Point::new(x.max(0.0), 0.0))
                                .into(),
                            );
                        }

                        piano_layers
                    },
                    &pitch_rows,
                );

                let active_pitch = state.drag_audition_note;
                let keyboard = (0..OCTAVES).fold(column![], |col, octave_idx| {
                    let octave = (OCTAVES - 1 - octave_idx) as u8;
                    let octave_h = piano::octave_note_count(octave) as f32
                        * ((WHITE_KEY_HEIGHT * WHITE_KEYS_PER_OCTAVE as f32
                            / NOTES_PER_OCTAVE as f32)
                            * zoom_y)
                            .max(1.0);
                    let names = visible_names.clone();
                    col.push(
                        mouse_area(
                            container(
                                crate::iced::widget::canvas(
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
                            let bounds = crate::iced::Rectangle {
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
                let keyboard = if hide_out_of_scale {
                    let row_h = crate::piano::row_height(zoom_y);
                    pitch_rows.pitches().iter().fold(column![], |col, &pitch| {
                        let black = crate::piano::is_black_key(pitch);
                        let label = visible_names.get(&pitch).cloned().unwrap_or_else(|| {
                            let names = [
                                "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
                            ];
                            format!(
                                "{}{}",
                                names[usize::from(pitch % 12)],
                                i16::from(pitch / 12) - 1
                            )
                        });
                        col.push(
                            mouse_area(
                                container(
                                    text(if show_note_names {
                                        label
                                    } else {
                                        String::new()
                                    })
                                    .size(10),
                                )
                                .width(Length::Fixed(KEYBOARD_WIDTH))
                                .height(Length::Fixed(row_h))
                                .style(move |_| container::Style {
                                    background: Some(Background::Color(
                                        if active_pitch == Some(pitch) {
                                            Color::from_rgb(0.0, 0.5, 1.0)
                                        } else if black {
                                            Color::BLACK
                                        } else {
                                            Color::WHITE
                                        },
                                    )),
                                    text_color: Some(if black {
                                        Color::WHITE
                                    } else {
                                        Color::BLACK
                                    }),
                                    border: Border {
                                        width: 0.5,
                                        color: Color::from_rgb(0.3, 0.3, 0.3),
                                        ..Border::default()
                                    },
                                    ..container::Style::default()
                                }),
                            )
                            .on_enter(Message::PianoKeyHover(Some((pitch, 100))))
                            .on_press(Message::PianoKeyPressed(pitch, 100))
                            .on_release(Message::PianoKeyReleased(pitch)),
                        )
                    })
                } else {
                    keyboard
                };
                container(
                    keyboard
                        .width(Length::Fixed(KEYBOARD_WIDTH))
                        .height(Length::Shrink),
                )
                .width(Length::Fixed(KEYBOARD_WIDTH))
                .height(Length::Fill)
                .style(|_theme| container::Style {
                    background: Some(Background::Color(Color {
                        r: 0.12,
                        g: 0.12,
                        b: 0.12,
                        a: 1.0,
                    })),
                    ..container::Style::default()
                })
                .into()
            };

        let ctrl_line_count = controller::controller_lane_line_count(controller_lane).max(1);
        let ctrl_h = if controller_lane_full_height {
            notes_h
        } else {
            (ctrl_line_count as f32).max(140.0)
        };
        let ctrl_row_h = (ctrl_h / ctrl_line_count as f32).max(1.0);
        let pps_ctrl = (pixels_per_sample * zoom_x).max(0.0001);
        let ctrl_w = (roll.clip_length_samples as f32 * pps_ctrl).max(1.0);

        let mut ctrl_layers: Vec<Element<'_, Message>> = vec![
            pin(container("")
                .width(Length::Fixed(ctrl_w))
                .height(Length::Fixed(ctrl_h))
                .style(move |_theme| container::Style {
                    background: Some(Background::Color(Color {
                        r: 0.16,
                        g: 0.16,
                        b: 0.18,
                        a: if controller_lane_full_height {
                            0.2
                        } else {
                            0.9
                        },
                    })),
                    ..container::Style::default()
                }))
            .position(Point::new(0.0, 0.0))
            .into(),
        ];

        for row in 0..ctrl_line_count {
            let y = row as f32 * ctrl_row_h;
            let divider = if (row % 8) == 0 { 0.28 } else { 0.2 };
            ctrl_layers.push(
                pin(container("")
                    .width(Length::Fixed(ctrl_w))
                    .height(Length::Fixed(1.0))
                    .style(move |_theme| container::Style {
                        background: Some(Background::Color(Color {
                            r: divider,
                            g: divider,
                            b: divider + 0.02,
                            a: 0.5,
                        })),
                        ..container::Style::default()
                    }))
                .position(Point::new(0.0, y))
                .into(),
            );
        }

        let beat_samples = (samples_per_bar / 4.0).max(1.0);
        let mut beat = 0usize;
        loop {
            let x_ctrl = beat as f32 * beat_samples * pps_ctrl;
            if x_ctrl > ctrl_w {
                break;
            }
            let bar_line = beat.is_multiple_of(4);
            if x_ctrl <= ctrl_w {
                ctrl_layers.push(
                    pin(container("")
                        .width(Length::Fixed(if bar_line { 2.0 } else { 1.0 }))
                        .height(Length::Fixed(ctrl_h))
                        .style(move |_theme| container::Style {
                            background: Some(Background::Color(Color {
                                r: if bar_line { 0.5 } else { 0.35 },
                                g: if bar_line { 0.5 } else { 0.35 },
                                b: if bar_line { 0.55 } else { 0.35 },
                                a: 0.45,
                            })),
                            ..container::Style::default()
                        }))
                    .position(Point::new(x_ctrl, 0.0))
                    .into(),
                );
            }
            beat += 1;
        }

        match controller_lane {
            PianoControllerLane::Controller
            | PianoControllerLane::Rpn
            | PianoControllerLane::Nrpn => {
                let points = lane_curve_points(
                    controller_lane,
                    state.controller_kind,
                    state.rpn_kind,
                    state.nrpn_kind,
                    &roll.controllers,
                );
                let color = if matches!(controller_lane, PianoControllerLane::Controller) {
                    controller::controller_color(state.controller_kind, 0)
                } else {
                    controller::controller_color(6, 0)
                };
                ctrl_layers.push(
                    pin(canvas(CurveCanvas {
                        points,
                        pixels_per_sample: pps_ctrl,
                        color,
                        dot_radius: 2.5,
                        line_width: 2.0,
                    })
                    .width(Length::Fixed(ctrl_w))
                    .height(Length::Fixed(ctrl_h)))
                    .position(Point::new(0.0, 0.0))
                    .into(),
                );
            }
            PianoControllerLane::Velocity => {
                for note in &roll.notes {
                    if hide_out_of_scale && !scale_root.contains_pitch(note.pitch, scale) {
                        continue;
                    }
                    let x = note.start_sample as f32 * pps_ctrl;
                    let row = usize::from(127_u8.saturating_sub(note.velocity));
                    let y = row as f32 * ctrl_row_h;
                    let mut color = piano::note_color(note.velocity, note.channel);
                    color.a = 0.9;
                    let stem_h = (ctrl_h - y).max(ctrl_row_h);
                    ctrl_layers.push(
                        pin(container("")
                            .width(Length::Fixed(2.0))
                            .height(Length::Fixed(stem_h))
                            .style(move |_theme| container::Style {
                                background: Some(Background::Color(color)),
                                ..container::Style::default()
                            }))
                        .position(Point::new(x, y))
                        .into(),
                    );
                }
            }
            PianoControllerLane::SysEx => {
                for (idx, sysex) in roll.sysexes.iter().enumerate() {
                    let x = sysex.sample as f32 * pps_ctrl;
                    let selected = state.selected_sysex == Some(idx);
                    let color = if selected {
                        Color::from_rgba(1.0, 0.55, 0.2, 0.95)
                    } else {
                        Color::from_rgba(0.95, 0.35, 0.2, 0.75)
                    };
                    ctrl_layers.push(
                        pin(container("")
                            .width(Length::Fixed(2.0))
                            .height(Length::Fixed(ctrl_h))
                            .style(move |_theme| container::Style {
                                background: Some(Background::Color(color)),
                                ..container::Style::default()
                            }))
                        .position(Point::new(x, 0.0))
                        .into(),
                    );
                    ctrl_layers.push(
                        pin(container("")
                            .width(Length::Fixed(6.0))
                            .height(Length::Fixed(6.0))
                            .style(move |_theme| container::Style {
                                background: Some(Background::Color(color)),
                                ..container::Style::default()
                            }))
                        .position(Point::new((x - 2.0).max(0.0), 0.0))
                        .into(),
                    );
                }
            }
            PianoControllerLane::MpePitchBend
            | PianoControllerLane::MpePressure
            | PianoControllerLane::MpeTimbre => {
                let value_max = if matches!(controller_lane, PianoControllerLane::MpePitchBend) {
                    16383.0
                } else {
                    127.0
                };
                let selected: std::collections::HashSet<usize> =
                    state.selected_notes.iter().copied().collect();
                for (idx, note) in roll.notes.iter().enumerate() {
                    if !selected.contains(&idx)
                        || (hide_out_of_scale && !scale_root.contains_pitch(note.pitch, scale))
                    {
                        continue;
                    }
                    let color = piano::note_color(note.velocity, note.channel);
                    let curve = match controller_lane {
                        PianoControllerLane::MpePitchBend => &note.mpe.pitch_bend,
                        PianoControllerLane::MpePressure => &note.mpe.pressure,
                        PianoControllerLane::MpeTimbre => &note.mpe.timbre,
                        _ => unreachable!(),
                    };
                    for point in &curve.points {
                        let x = (note.start_sample.saturating_add(point.sample_offset) as f32
                            * pps_ctrl)
                            .max(0.0);
                        let normalized = (point.value as f32 / value_max).clamp(0.0, 1.0);
                        let y = ctrl_h - (normalized * ctrl_h).max(2.0);
                        ctrl_layers.push(
                            pin(container("")
                                .width(Length::Fixed(2.0))
                                .height(Length::Fixed(2.0))
                                .style(move |_theme| container::Style {
                                    background: Some(Background::Color(color)),
                                    ..container::Style::default()
                                }))
                            .position(Point::new(x, y))
                            .into(),
                        );
                    }
                }
            }
        }

        if let Some(x) = playhead_x {
            let x = x.max(0.0);
            ctrl_layers.push(
                pin(container("")
                    .width(Length::Fixed(PLAYHEAD_WIDTH_PX))
                    .height(Length::Fixed(ctrl_h))
                    .style(|_theme| container::Style {
                        background: Some(Background::Color(Color {
                            r: 0.95,
                            g: 0.18,
                            b: 0.14,
                            a: 0.95,
                        })),
                        ..container::Style::default()
                    }))
                .position(Point::new(x, 0.0))
                .into(),
            );
        }

        ctrl_layers.push(
            pin(crate::iced::widget::canvas(ControllerRollInteraction::new(
                self.state.clone(),
                pixels_per_sample,
                (samples_per_bar as f64 * state.tempo as f64 / 240.0).max(1.0),
                samples_per_bar,
            ))
            .width(Length::Fixed(ctrl_w))
            .height(Length::Fixed(ctrl_h)))
            .position(Point::new(0.0, 0.0))
            .into(),
        );

        let ctrl_content = Stack::from_vec(ctrl_layers)
            .width(Length::Fixed(ctrl_w))
            .height(Length::Fixed(ctrl_h));

        let controller_picker = Self::controller_picker(&state);
        let controller_number_picker = Self::controller_number_picker(&state, &roll);
        let controller_header = column![
            controller_picker,
            controller_number_picker,
            button(
                text(if controller_lane_full_height {
                    "Restore height"
                } else {
                    "Full height"
                })
                .size(10)
            )
            .on_press(Message::PianoControllerLaneFullHeightToggled),
        ]
        .spacing(2);
        let controller_key = container(controller_header)
            .width(Length::Fixed(KEYBOARD_WIDTH))
            .height(Length::Fixed(ctrl_h))
            .padding([4, 3])
            .style(|_theme| container::Style {
                background: Some(Background::Color(Color {
                    r: 0.15,
                    g: 0.15,
                    b: 0.16,
                    a: 1.0,
                })),
                ..container::Style::default()
            });

        let PianoGridScrolls {
            keyboard_scroll,
            note_scroll,
            h_scroll,
            v_scroll,
        } = piano_grid_scrollers(
            keyboard_scroll,
            notes_content,
            PianoGridScrollLayout {
                notes_h,
                notes_w: ctrl_w,
                scroll_x: state.scroll_x,
                scroll_y: state.scroll_y,
            },
            PianoGridScrollCallbacks {
                on_scroll_y: Message::PianoScrollYChanged,
                on_scroll_xy: |x, y| Message::PianoScrollChanged { x, y },
            },
        );

        let keyboard_scroll = mouse_area(keyboard_scroll).on_exit(Message::PianoKeyHover(None));

        let ctrl_scroll = scrollable(
            container(ctrl_content)
                .width(Length::Shrink)
                .height(Length::Fixed(ctrl_h))
                .style(move |_theme| container::Style {
                    background: Some(Background::Color(Color {
                        r: 0.12,
                        g: 0.12,
                        b: 0.13,
                        a: if controller_lane_full_height {
                            0.0
                        } else {
                            1.0
                        },
                    })),
                    ..container::Style::default()
                }),
        )
        .id(Id::new(CTRL_SCROLL_ID))
        .direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::hidden(),
        ))
        .on_scroll(|viewport| Message::PianoScrollXChanged(viewport.relative_offset().x))
        .width(Length::Fill)
        .height(if controller_lane_full_height {
            Length::Fill
        } else {
            Length::Fixed(ctrl_h)
        });

        let sysex_panel = Self::sysex_panel(&state, &roll);
        let edit_tools_strip = Self::edit_tools_strip(&state);
        let mut editor_rows = column![];
        if controller_lane_full_height {
            let notes_backdrop = row![keyboard_scroll, note_scroll]
                .height(Length::Fill)
                .width(Length::Fill);
            let full_height_controller = row![controller_key, ctrl_scroll]
                .height(Length::Fill)
                .width(Length::Fill);
            editor_rows = editor_rows.push(
                Stack::from_vec(vec![notes_backdrop.into(), full_height_controller.into()])
                    .width(Length::Fill)
                    .height(Length::Fill),
            );
        } else {
            editor_rows = editor_rows.push(
                row![keyboard_scroll, note_scroll]
                    .height(Length::Fill)
                    .width(Length::Fill),
            );
            editor_rows =
                editor_rows.push(row![controller_key, ctrl_scroll].height(Length::Shrink));
            editor_rows = editor_rows.push(row![
                container("")
                    .width(Length::Fixed(KEYBOARD_WIDTH))
                    .height(Length::Fixed(16.0)),
                h_scroll,
            ]);
        }
        let mut layout = row![
            row![
                edit_tools_strip,
                editor_rows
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
        if state.sysex_panel_open && matches!(state.controller_lane, PianoControllerLane::SysEx) {
            layout = layout.push(sysex_panel);
        }
        container(layout)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::state::WidgetState;

    #[test]
    fn midi_edit_new_creates_instance() {
        let state = WidgetState::default();
        let _midi_edit = MIDIEdit::new(state);
    }
}
