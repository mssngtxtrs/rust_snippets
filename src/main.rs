#![warn(clippy::all, clippy::pedantic)]

// Defining enum
#[derive(Debug)]
enum OrderState {
    // You can also specify fields for different enum variants
    // Named fields for variants
    Paid { amount: f32 },
    Sent,
    Delivered,
    // Nameless fields for variants
    Disputed(String)
}

// You can also implement methods for enums
impl OrderState {
    fn info(&self) -> String {
        return match self {
            OrderState::Paid { amount } => format!("Paid {amount} RUB"),
            OrderState::Sent => format!("Sent to customer"),
            OrderState::Delivered => format!("Delivered to customer"),
            OrderState::Disputed(reason) => format!("Disputed with reason: {reason}")
        }
    }
}

// Enum is also used as a variable type
#[derive(Debug)]
struct Order {
    customer: String,
    state: OrderState
}

fn main() {
    // Creating enum instance
    let state = OrderState::Paid {
        amount: 144.
    };

    let mut order = Order {
        customer: String::from("John"),
        state: OrderState::Sent
    };

    let mut disputed_order = Order {
        customer: String::from("Jane"),
        state: OrderState::Disputed(
            String::from("Dispute reason")
        )
    };

    println!("{state:#?}");
    println!("{}", state.info());
    println!("{order:#?}");
    println!("{disputed_order:#?}");
}
