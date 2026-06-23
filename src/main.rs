// Linter
// For using linter outside IDE, run command `cargo clippy`
#![warn(clippy::all, clippy::pedantic)]

// Import
use std::cmp::Ordering;

fn main() {
    let array: [i32; 10] = [-1, 3, 5, 7, 8, 10, 24, 37, 42, 135];

    loop {
        println!("{}",
            match bin_search(
                &array,
                input("Type desired value (or press ^C to exit): ", true).unwrap(),
                false
            ) {
                // format!() macros returns String
                Some((value, index)) => format!("Value {value} found at index {index}!"),
                None => String::from("Value not found!")
            }
        );
    }
}

// Binary search
// Copied from lesson
fn bin_search(input: &[i32], query: i32, show_steps: bool) -> Option<(i32, usize)> {
    let mut low: usize = 0;
    let mut high: usize = input.len() - 1;
    let mut i: usize = 0;

    while low <= high {
        if show_steps {
            i += 1;
            println!("Step {i}");
        }

        // let mid: usize = (high + low) / 2;
        let mid: usize = usize::midpoint(high, low);

        let mid_value: i32 = input[mid];

            // match case instead of switch cases
            // .cmp() is a comparison method. It uses std::cmp::Ordering for defining comparison results,
            // consider importing it before using this method
            match mid_value.cmp(&query) {
                Ordering::Greater => {
                    // Error handling with checked_sub() method. Return None when overflow occurs, and Some() when not
                    // high = match mid.checked_sub(1) {
                    //     Some(result) => result,
                    //     None => return None
                    // }

                    // Shorter version
                    high = mid.checked_sub(1)?;
                }
                Ordering::Less => {
                    low = mid + 1;
                }
                Ordering::Equal => {
                    return Some((mid_value, mid));
                }
            }
    }
    None
}

// Input handling
// Consider importing std::str::FromStr before using this function
use std::str::FromStr;

fn input<T: FromStr>(line: &str, looped: bool) -> Option<T> {
    loop {
        // Befor reading user input, import sid::io
        use std::io::{self, Write};

        // If you want inline print, you should use print!() macros with
        // flushing
        print!("{line}");
        io::stdout().flush().unwrap();

        // 1. Create variable for storing raw input
        let mut raw_input = String::new();

        // 2. Read user input and store it using mutable link
        // You can use .expect() method for handling simple error cases,
        // match is suitable for handling complex errors or if you don't want to exit
        // program on errors
        match io::stdin().read_line(&mut raw_input) {
            Ok(_) => {}
            Err(_) => println!("Error getting user input, try again")
        }

        // 3. Convert value to desired type
        // 3.1. Trim string
        // 3.2. Call .parse() method
        if let Ok(parsed) = raw_input.trim().parse() { return Some(parsed) }

        // If converting fails - printing error message to stderr
        // Breaking loop if looped variable is false
        eprintln!("Error parsing user input, try again");
        if !looped {
            return None;
        }
    }
}

// Unit tests
// To run tests run in terminal `cargo test`
#[cfg(test)]
mod tests {
    // Imports functions from the parent module
    use super::*;

    const ARR: [i32; 10] = [-1, 3, 5, 7, 8, 10, 24, 37, 42, 135];

    // Test example
    #[test]
    fn element_found_before_middle() {
        // assert_eq!(bin_search(&ARR, -1, false), Some((-1, 0)));
        // OR
        assert_eq!(bin_search(&ARR, -1, false).unwrap(), (-1, 0))
    }

    #[test]
    fn element_found_after_middle() {
        // assert_eq!(bin_search(&ARR, 135, false), Some((135, 9)));
        // OR
        assert_eq!(bin_search(&ARR, 135, false).unwrap(), (135, 9))
    }

    #[test]
    fn element_not_found_before_array() {
        // assert_eq!(bin_search(&ARR, -10, false), None);
        // OR
        assert!(bin_search(&ARR, -10, false).is_none());
    }

    #[test]
    fn element_not_found_after_array() {
        // assert_eq!(bin_search(&ARR, 136, false), None);
        // OR
        assert!(bin_search(&ARR, 136, false).is_none());
    }

    #[test]
    fn element_not_found_before_middle_inside_array() {
        // assert_eq!(bin_search(&ARR, 6, false), None);
        // OR
        assert!(bin_search(&ARR, 6, false).is_none());
    }

    #[test]
    fn element_not_found_after_middle_inside_array() {
        // assert_eq!(bin_search(&ARR, 12, false), None);
        // OR
        assert!(bin_search(&ARR, 12, false).is_none());
    }
}
