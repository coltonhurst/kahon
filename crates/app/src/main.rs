use iced::widget::{Column, button, column, text};
use iced::{Size, Theme};

fn main() -> iced::Result {
    iced::application(u64::default, update, view)
        .title("Kahon")
        .theme(Theme::Dark)
        .centered()
        .window_size(Size::new(600.0, 400.0))
        .run()
}

#[derive(Debug, Clone)]
enum Message {
    Increment,
}

fn update(value: &mut u64, message: Message) {
    match message {
        Message::Increment => *value = sdk::add(*value, 1),
    }
}

fn view(value: &u64) -> Column<'_, Message> {
    column![text(value), button("+").on_press(Message::Increment)]
}
