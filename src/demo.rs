fn main() {
    println!("Hello, world!");
    let unsigned_int: u8 = 255;
    let signed_int: i8 = -128;

    // Calling a function
    let mut _result = call_function(unsigned_int, signed_int);

    let mut counter: u32 = 0;

    // Loops
    // Endless loop
    _result = loop {
        // There is no incrementation in Rust, use `+= 1` or `-= 1` instead
        counter += 1;

        if counter == 10 {
            // For ending cycle type `break;`. It also can return some value, for example,
            // if you type `break 42`, loop will return 42.

            break 42;
        }
    };

    // While loop
    while counter < 100 {
        counter += 1;
    }

    let array = [10, 20, 30, 40, 50];

    // For loop
    // !!! For loop uses into_iter method when bare array passed, it
    //     copies original values, which takes much more memory than
    //     pointers
    for element in array {
        println!("[INTO_ITER] Vaule {}", element);
    }

    // !!! Note that in some cases classic for loop is inefficient, and
    //     it is much faster to use .iter() method for array in loop

    for element in array.iter() {
        println!("[ITER] Value {}", element);
    }
}

// If variable is intentionally unused, place underscore at the beginning
fn call_function(payload: u8, _unused: i8) -> u32 {
    println!("Payload: {}", payload);

    // If something is returned, use `return {}`, or place bare expression if this is the end of function
    // If converting needed, place `as {}` at the end

    // if/else statement
    if  payload < 10 {
        // return a as u32;
        payload as u32
    } else {
        // return a as u32 - 10;
        payload as u32 - 10
    }
}
