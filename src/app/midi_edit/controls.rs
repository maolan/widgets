use super::*;
use crate::app::state::{MidiEditSnapshot, PianoData};
use crate::iced::widget::column;

impl<S: AppState> MIDIEdit<S> {
    pub(super) fn controller_picker(state: &MidiEditSnapshot) -> Element<'static, Message> {
        let controller_picker = pick_list(
            vec![
                PianoControllerLane::Controller,
                PianoControllerLane::Velocity,
                PianoControllerLane::Rpn,
                PianoControllerLane::Nrpn,
                PianoControllerLane::SysEx,
                PianoControllerLane::MpePitchBend,
                PianoControllerLane::MpePressure,
                PianoControllerLane::MpeTimbre,
            ],
            Some(state.controller_lane),
            Message::PianoControllerLaneSelected,
        )
        .width(Length::Fill);
        controller_picker.into()
    }
    pub(super) fn controller_number_picker(
        state: &MidiEditSnapshot,
        roll: &PianoData,
    ) -> Element<'static, Message> {
        let populated_ccs = controller::populated_controller_ccs(&roll.controllers);
        let populated_rpn_rows =
            controller::populated_controller_rows(PianoControllerLane::Rpn, &roll.controllers);
        let populated_nrpn_rows =
            controller::populated_controller_rows(PianoControllerLane::Nrpn, &roll.controllers);
        let controller_number_picker: Element<'_, Message> = match state.controller_lane {
            PianoControllerLane::Controller => {
                let selected = format!("CC{:03} \u{25BE}", state.controller_kind);
                let cc_menu = IcedMenu::new(
                    (0u8..=127)
                        .map(|cc| {
                            Item::new(populated_menu_item(
                                ControllerKindOption(cc).to_string(),
                                Message::PianoControllerKindSelected(cc),
                                populated_ccs.contains(&cc),
                            ))
                        })
                        .collect::<Vec<_>>(),
                )
                .width(320.0)
                .offset(10.0)
                .spacing(4.0);
                #[rustfmt::skip]
                let picker = menu_bar!(
                    (menu_dropdown(selected, Message::None), {
                        cc_menu
                    })
                )
                .draw_path(DrawPath::Backdrop)
                .close_on_item_click_global(true)
                .width(Length::Fill);
                picker.into()
            }
            PianoControllerLane::Velocity => {
                let selected = format!("{} \u{25BE}", state.velocity_kind);
                let velocity_menu = IcedMenu::new(
                    crate::app::options::PIANO_VELOCITY_KIND_ALL
                        .iter()
                        .copied()
                        .map(|kind| {
                            Item::new(menu_item(
                                kind.to_string(),
                                Message::PianoVelocityKindSelected(kind),
                            ))
                        })
                        .collect::<Vec<_>>(),
                )
                .width(280.0)
                .offset(10.0)
                .spacing(4.0);
                #[rustfmt::skip]
                let picker = menu_bar!(
                    (menu_dropdown(selected, Message::None), {
                        velocity_menu
                    })
                )
                .draw_path(DrawPath::Backdrop)
                .close_on_item_click_global(true)
                .width(Length::Fill);
                picker.into()
            }
            PianoControllerLane::Rpn => {
                let selected = format!("{} \u{25BE}", state.rpn_kind);
                let rpn_menu = IcedMenu::new(
                    crate::midi::PIANO_RPN_KIND_ALL
                        .iter()
                        .copied()
                        .enumerate()
                        .map(|(row, kind)| {
                            Item::new(populated_menu_item(
                                kind.to_string(),
                                Message::PianoRpnKindSelected(kind),
                                populated_rpn_rows.contains(&row),
                            ))
                        })
                        .collect::<Vec<_>>(),
                )
                .width(300.0)
                .offset(10.0)
                .spacing(4.0);
                #[rustfmt::skip]
                let picker = menu_bar!(
                    (menu_dropdown(selected, Message::None), {
                        rpn_menu
                    })
                )
                .draw_path(DrawPath::Backdrop)
                .close_on_item_click_global(true)
                .width(Length::Fill);
                picker.into()
            }
            PianoControllerLane::Nrpn => {
                let selected = format!("{} \u{25BE}", state.nrpn_kind);
                let nrpn_menu = IcedMenu::new(
                    crate::midi::PIANO_NRPN_KIND_ALL
                        .iter()
                        .copied()
                        .enumerate()
                        .map(|(row, kind)| {
                            Item::new(populated_menu_item(
                                kind.to_string(),
                                Message::PianoNrpnKindSelected(kind),
                                populated_nrpn_rows.contains(&row),
                            ))
                        })
                        .collect::<Vec<_>>(),
                )
                .width(300.0)
                .offset(10.0)
                .spacing(4.0);
                #[rustfmt::skip]
                let picker = menu_bar!(
                    (menu_dropdown(selected, Message::None), {
                        nrpn_menu
                    })
                )
                .draw_path(DrawPath::Backdrop)
                .close_on_item_click_global(true)
                .width(Length::Fill);
                picker.into()
            }
            PianoControllerLane::SysEx => text("SysEx events")
                .size(10)
                .style(|_theme| crate::iced::widget::text::Style {
                    color: Some(Color::from_rgb(0.86, 0.86, 0.9)),
                })
                .into(),
            PianoControllerLane::MpePitchBend => text("Pitch bend per selected note")
                .size(10)
                .style(|_theme| crate::iced::widget::text::Style {
                    color: Some(Color::from_rgb(0.86, 0.86, 0.9)),
                })
                .into(),
            PianoControllerLane::MpePressure => text("Pressure per selected note")
                .size(10)
                .style(|_theme| crate::iced::widget::text::Style {
                    color: Some(Color::from_rgb(0.86, 0.86, 0.9)),
                })
                .into(),
            PianoControllerLane::MpeTimbre => text("Timbre (CC74) per selected note")
                .size(10)
                .style(|_theme| crate::iced::widget::text::Style {
                    color: Some(Color::from_rgb(0.86, 0.86, 0.9)),
                })
                .into(),
        };
        controller_number_picker
    }
    pub(super) fn sysex_panel(
        state: &MidiEditSnapshot,
        roll: &PianoData,
    ) -> Element<'static, Message> {
        let selected_sysex = state.selected_sysex;
        let sysex_rows = roll
            .sysexes
            .iter()
            .enumerate()
            .fold(column![], |col, (idx, ev)| {
                let is_selected = selected_sysex == Some(idx);
                let label = format!("{:>8}  {}", ev.sample, controller::sysex_preview(&ev.data));
                col.push(
                    button(text(label).size(11))
                        .on_press(Message::PianoSysExSelect(Some(idx)))
                        .style(move |_theme, _status| crate::iced::widget::button::Style {
                            background: Some(Background::Color(if is_selected {
                                Color::from_rgba(0.38, 0.28, 0.18, 1.0)
                            } else {
                                Color::from_rgba(0.17, 0.17, 0.19, 1.0)
                            })),
                            text_color: if is_selected {
                                Color::from_rgb(1.0, 0.86, 0.6)
                            } else {
                                Color::from_rgb(0.82, 0.82, 0.86)
                            },
                            ..Default::default()
                        })
                        .width(Length::Fill),
                )
            });
        let sysex_content_height = ((roll.sysexes.len() as f32) * 24.0).max(1.0);
        let sysex_panel = container(
            column![
                text("SysEx").size(12),
                text_input("F0 ... F7", &state.sysex_hex_input)
                    .on_input(Message::PianoSysExHexInput)
                    .size(12)
                    .padding(6),
                row![
                    button(text("Add").size(11)).on_press(Message::PianoSysExAdd),
                    button(text("Update").size(11)).on_press(Message::PianoSysExUpdate),
                    button(text("Delete").size(11)).on_press(Message::PianoSysExDelete),
                    button(text("Cancel").size(11)).on_press(Message::PianoSysExCloseEditor),
                ]
                .spacing(4),
                row![
                    scrollable(sysex_rows.spacing(2).width(Length::Fill))
                        .id(Id::new(SYSEX_SCROLL_ID))
                        .height(Length::Fill)
                        .direction(scrollable::Direction::Vertical(
                            scrollable::Scrollbar::hidden(),
                        ))
                        .on_scroll(|viewport| {
                            Message::PianoSysExScrollYChanged(viewport.relative_offset().y)
                        }),
                    VerticalScrollbar::new(
                        sysex_content_height,
                        state.sysex_scroll_y,
                        Message::PianoSysExScrollYChanged,
                    )
                    .width(Length::Fixed(16.0))
                    .height(Length::Fill),
                ]
                .spacing(0)
                .height(Length::Fill),
            ]
            .spacing(6)
            .height(Length::Fill),
        )
        .width(Length::Fixed(280.0))
        .height(Length::Fill)
        .padding([6, 6])
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(0.11, 0.11, 0.13, 1.0))),
            ..container::Style::default()
        });
        sysex_panel.into()
    }
    pub(super) fn edit_tools_strip(state: &MidiEditSnapshot) -> Element<'static, Message> {
        let editor_view_mode = state.editor_view_mode;
        let show_note_names = state.show_note_names;
        let scale_root = state.scale_root;
        let scale_chord_selection = state.scale_chord_selection;
        let hide_out_of_scale = state.hide_out_of_scale;
        let velocity_shape_amount = state.velocity_shape_amount;
        let humanize_time_amount = state.humanize_time_amount;
        let humanize_velocity_amount = state.humanize_velocity_amount;
        let groove_amount = state.groove_amount;
        let view_specific_controls: Element<'_, Message> =
            if matches!(editor_view_mode, MidiEditorViewMode::DrumGrid) {
                checkbox(show_note_names)
                    .label("Note names")
                    .on_toggle(Message::PianoShowNoteNames)
                    .size(14)
                    .width(Length::Fill)
                    .into()
            } else {
                column![
                    row![
                        pick_list(
                            crate::app::options::PIANO_SCALE_ROOT_ALL.to_vec(),
                            Some(scale_root),
                            Message::PianoScaleRootSelected,
                        )
                        .width(Length::Fixed(64.0)),
                        pick_list(
                            crate::app::options::PianoScaleChordSelection::all(),
                            Some(scale_chord_selection),
                            Message::PianoScaleChordSelected,
                        )
                        .width(Length::Fixed(150.0)),
                    ]
                    .spacing(6)
                    .align_y(crate::iced::Alignment::Center),
                    checkbox(hide_out_of_scale)
                        .label("Hide out-of-scale")
                        .on_toggle(Message::PianoHideOutOfScale)
                        .size(14)
                        .width(Length::Fill),
                    row![
                        button(text("Scale").size(11)).on_press(Message::PianoScaleSelectedNotes),
                        button(text("Chord").size(11)).on_press(Message::PianoChordSelectedNotes),
                        button(text("Legato").size(11)).on_press(Message::PianoLegatoSelectedNotes),
                    ]
                    .spacing(6),
                ]
                .spacing(8)
                .into()
            };
        let edit_tools_strip = container(
            column![
                horizontal_multi_toggler(
                    ["Piano", "Drums"],
                    usize::from(matches!(editor_view_mode, MidiEditorViewMode::DrumGrid)),
                    |index| {
                        Message::MidiEditorViewModeSelected(if index == 0 {
                            MidiEditorViewMode::PianoRoll
                        } else {
                            MidiEditorViewMode::DrumGrid
                        })
                    },
                )
                .label_position(LabelPosition::Right),
                view_specific_controls,
                row![
                    button(text("VelShape").size(11))
                        .on_press(Message::PianoVelocityShapeSelectedNotes),
                    slider(
                        0.0..=1.0,
                        velocity_shape_amount,
                        Message::PianoVelocityShapeAmountChanged
                    )
                    .step(0.01_f32)
                    .width(Length::Fill),
                ]
                .spacing(6),
                button(text("Quantize").size(11)).on_press(Message::PianoQuantizeSelectedNotes),
                row![
                    button(text("Humanize").size(11)).on_press(Message::PianoHumanizeSelectedNotes),
                    text("T").size(10),
                    slider(
                        0.0..=1.0,
                        humanize_time_amount,
                        Message::PianoHumanizeTimeAmountChanged,
                    )
                    .step(0.01_f32)
                    .width(Length::Fill),
                    text("V").size(10),
                    slider(
                        0.0..=1.0,
                        humanize_velocity_amount,
                        Message::PianoHumanizeVelocityAmountChanged,
                    )
                    .step(0.01_f32)
                    .width(Length::Fill),
                ]
                .spacing(6),
                row![
                    button(text("Groove").size(11)).on_press(Message::PianoGrooveSelectedNotes),
                    slider(0.0..=1.0, groove_amount, Message::PianoGrooveAmountChanged)
                        .step(0.01_f32)
                        .width(Length::Fill),
                ]
                .spacing(6),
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

        edit_tools_strip.into()
    }
}
