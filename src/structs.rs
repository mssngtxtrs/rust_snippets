#![warn(clippy::all, clippy::pedantic)]

// Defining structure
// If you want to read whole structure, you need to add `#[derive(Debug)]` trait
#[derive(Debug)]
struct Car {
    brand: String,
    speed_max: u16,
    gas_max: f32,
    gas_current: f32,
    gas_consumption: f32
}

// If names for fields are not needed
// struct ColorRGB(u8, u8, u8);

// If no fields needed
// struct NoFieldsStruct;

// Implementing methods for structures
impl Car {
    // Static creation method
    fn new(
        brand: &str,
        speed_max: u16,
        gas_max: f32,
        gas_current: f32,
        gas_consumption: f32
    ) -> Self {
        Self {
            brand: String::from(brand),
            // Writing fields names if names of arguments are matchind fields names is unnecessary
            speed_max,
            gas_max,
            gas_current,
            gas_consumption
        }
    }

    // Implementing method
    fn drive(&mut self, distance: f32) {
        let gas_consumped = self.gas_per_km() * distance;

        if self.gas_current < gas_consumped {
            eprintln!("Insufficient gas for this travel!");
            // Use early returns to make code more readable
            return;
        }

        println!("Driving for {distance} km...");
        self.gas_current -= gas_consumped;
    }

    fn gas_per_km(&self) -> f32 {
        self.gas_consumption / 100.
    }

    fn compare_speed(&self, compared_car: &Car) -> bool {
        self.speed_max > compared_car.speed_max
    }
}

fn main() {
    // Creating structure instance
    let mut my_car = Car {
        brand: String::from("Ford"),
        speed_max: 180,
        // You can omit zeroes for float numbers
        gas_max: 55.,
        gas_current: 55.,
        gas_consumption: 23.
    };

    // Creating identical structure instances
    let mut my_other_car = Car {
        // If you need to change field, specify it before `..my_car`
        gas_current: 0.,
        // !!! Remember to copy variables located in heap
        brand: my_car.brand.clone(),
        // Copying other fields from other instance
        ..my_car
    };

    // Create car using static method
    let mut neighbors_car = Car::new(
        "Chevrolet",
        175,
        60.,
        45.,
        19.
    );

    // Reading fields directly
    println!("My car is {}, it has max speed of {} kmph and gas capacity of {} L.",
        my_car.brand, my_car.speed_max, my_car.gas_max
    );

    // Rading whole structure instance
    println!("{my_car:#?}");

    // drive(&mut my_car, 10.);
    my_car.drive(10.);
}

// NOT EFFICIENT, USE IMPLEMENTATIONS
// fn drive(car: &mut Car, distance: f32) {
//     let per_km_gas_consumption = car.gas_consumption / 100.;
//     let gas_consumped = per_km_gas_consumption * distance;

//     if car.current_gas < gas_consumped {
//         eprintln!("Insufficient gas for this travel!");
//         // Use early returns to make code more readable
//         return;
//     }

//     println!("Driving for {distance} km...");
//     car.current_gas -= gas_consumped;
// }
