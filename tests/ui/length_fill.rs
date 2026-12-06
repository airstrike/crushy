//@aux-build:iced_core.rs
//@aux-build:iced.rs

pub fn through_iced(container: iced::Container) -> iced::Container {
    container.width(iced::Length::Fill).width(iced::Length::Fixed(20.0))
}

pub fn through_iced_core(container: iced_core::Container) -> iced_core::Container {
    use iced_core::Length;
    container.width(Length::Fill).width(Length::Fixed(20.0))
}

pub fn bare(container: iced::Container) -> iced::Container {
    container.width(iced::Fill).width(20.0)
}
