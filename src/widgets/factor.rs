
use std::ops::RangeInclusive;
use eframe::emath::Numeric;

use eframe::egui:: {
    Ui,
    Widget,
    Label,
    RichText,
    Slider,
};

pub struct Factor;
impl Factor
{
    #[allow(clippy::new_ret_no_self)]
    pub fn new<'a, T: Numeric> (value: &'a mut T, range: RangeInclusive<T>, label: &'a str) -> impl Widget + 'a {
        move |ui: &mut Ui| {
            // ui.vertical(|ui|  {
                ui.add(Label::new(RichText::new(label.to_uppercase()).small()));
                ui.add(Slider::new(value, range))
            // });
            // .response // Return Slider's response instead so that event handlers can be connected to it.
        }
    }

}
