use iced::widget::{button, column, container, text, text_input};
use iced::{Element, Length};


// todo: Add an exit button.
// todo: Start with a live cursor in the input field.
// todo: Eliminate the initial '0' in the input field.
// todo: Can the sizes of the widgets be made dynamic?
// todo: What about RTF features like bold, italic, underline, etc.?
// todo: Can it go to calculate the factors mode when the Enter key is pressed?
// todo: Create a two column display for the factors.
// todo: Make the display scrollable.
// todo: Make the window a little deeper.
// todo: Clear the input field once the factors are displayed.

// todo: Right now the input field is too long for what's needed.


//region State

pub struct Factors {
    num: i128,
    factorsvec: Vec<i128>,
}

impl Default for Factors {
    fn default() -> Self {
        Self {
            num: 0,
            factorsvec: vec![],
        }
    }
}  // end of impl Default for Factors

impl Factors {
    pub fn new() -> Self {
        Self::default()
    }
}  // end of impl Factors


//endregion


//region Message

#[derive(Debug, Clone)]
pub enum Message {
    InputChanged(String),
    CalculateFactors,
}
//endregion


//region Update

impl Factors {
    pub fn update(&mut self, msg: Message) {
        match msg {
            Message::InputChanged(s) => self.num = s.parse::<i128>().unwrap_or(0),
            Message::CalculateFactors => {
                self.factorsvec = numtheory::findfctr_pairs(self.num);
                println!("\n The factors of {} are: {:?} \n", self.num, self.factorsvec);
            },
        }
    }
}

//endregion


//region View

impl Factors {
    pub fn view(&self) -> Element<'_,Message> {

        // region Prep a string to display the factors.

        let factors_text = if self.factorsvec.is_empty() {
            String::from("No factors calculated yet.")
        } else {
            format!("Factors: {:?}", self.factorsvec)
        };

        // endregion



        let content = column![
            text("Find the Factors of a Number \n").size(30)
            .width(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center),

            text_input("Number to Factor", &self.num.to_string()).on_input(Message::InputChanged)
            .width(400),

            button("Calculate Factors").on_press(Message::CalculateFactors),

            text(factors_text).size(20)

        ]
        .align_x(iced::alignment::Horizontal::Center)
        .padding(20)
        .spacing(10);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .into()

    }
}
//endregion

use std::vec::Vec;

pub mod numtheory {

/// Lists all the factors of a given integer.  The returned
/// vector is unsorted with the factor pairs listed next to
/// each other.  If the number is a perfect square, then the
/// list will include two entries of the squared factor.
///
    pub fn findfctr_pairs(num: i128) -> Vec<i128> {
        let mut factorsvec = vec![1, num];

        let mut i = 2;
        while i < num {
            if num % i == 0 {
                factorsvec.push(i);
                factorsvec.push(num / i);
            }
            i += 1;

            if i >= factorsvec[factorsvec.len() - 1] {
                return factorsvec;  // Break when all factors have been found.
            }
        }
        return factorsvec;
    }

}
