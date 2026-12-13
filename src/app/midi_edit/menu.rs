use super::*;

pub(super) fn populated_menu_item(
    label: impl Into<String>,
    message: Message,
    populated: bool,
) -> Element<'static, Message> {
    let label = label.into();
    button(
        text(label)
            .width(Length::Fill)
            .style(move |_theme| crate::iced::widget::text::Style {
                color: Some(if populated {
                    Color::from_rgb(0.60, 0.88, 0.45)
                } else {
                    Color::from_rgb(0.86, 0.86, 0.9)
                }),
            }),
    )
    .padding([4, 8])
    .width(Length::Fill)
    .style(move |_theme, status| {
        use crate::iced::widget::button::{Status, Style};

        let background = match status {
            Status::Hovered => {
                if populated {
                    Color::from_rgba(0.16, 0.34, 0.16, 1.0)
                } else {
                    Color::from_rgba(0.22, 0.23, 0.26, 1.0)
                }
            }
            Status::Pressed => {
                if populated {
                    Color::from_rgba(0.20, 0.42, 0.18, 1.0)
                } else {
                    Color::from_rgba(0.30, 0.31, 0.35, 1.0)
                }
            }
            Status::Disabled => Color::from_rgba(0.18, 0.18, 0.20, 0.7),
            Status::Active => {
                if populated {
                    Color::from_rgba(0.12, 0.26, 0.12, 0.95)
                } else {
                    Color::TRANSPARENT
                }
            }
        };

        Style {
            background: Some(Background::Color(background)),
            text_color: if populated {
                Color::from_rgb(0.60, 0.88, 0.45)
            } else {
                Color::from_rgb(0.86, 0.86, 0.9)
            },
            border: Border::default().rounded(6.0),
            ..Style::default()
        }
    })
    .on_press(message)
    .into()
}
