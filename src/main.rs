use iced::widget::{button, column, container, row, text};

pub fn main() -> iced::Result {
    iced::application(CounterState::default, update, view)
        .window_size((300, 250)) // 👈 smaller window
        .run()
}

#[derive(Debug, Clone, Default)]
struct CounterState {
    value: i32,
}

#[derive(Debug, Clone)]
enum Message {
    Increment,
    Decrement,
    Reset,
}

fn update(state: &mut CounterState, message: Message) {
    match message {
        Message::Increment => state.value += 1,
        Message::Decrement => state.value -= 1,
        Message::Reset => state.value = 0,
    }
}

fn view<'a>(state: &'a CounterState) -> iced::Element<'a, Message> {
    container(
        column![
            text(state.value).size(70),
            row![
                button("➖").on_press(Message::Decrement),
                button("🔄").on_press(Message::Reset),
                button("➕").on_press(Message::Increment),
            ]
            .spacing(15),
        ]
        .spacing(25)
        .align_x(iced::alignment::Horizontal::Center),
    )
    .width(iced::Length::Fill)
    .height(iced::Length::Fill)
    .center_x(iced::Length::Fill)
    .center_y(iced::Length::Fill)
    .into()
}
