use factors2::Factors;

//fn main() -> iced::Result {

    //iced::run(Factors::update, Factors::view)
//}


fn main() -> iced::Result {
    iced::application(Factors::new, Factors::update, Factors::view)
        .title("Factors Finder")
        .window(iced::window::Settings {
            size: iced::Size::new(500.0, 400.0),
            ..Default::default()
        })
        .run()
}



/// Prints elements of a given slice in pairs,formatted in a
/// column-like structure.
///
/// # Parameters
/// - `numvec`: A reference to a slice containing elements that implement
///     the `Display` trait.
///
/// # Behavior
/// - Iterates through the slice `numvec` and prints its elements in pairs.
/// - Each pair is formatted as `element1, element2` and printed in a
///     separate line.
/// - If the number of elements in the slice is odd the final remaining
///     element (unpaired) is printed on its own line.
///
/// # Example
/// ```
/// let numbers = vec![1, 2, 3, 4, 5];
/// print_pairs_col(&numbers);
/// // Output:
/// //
/// //          1, 2
/// //          3, 4
/// //          5
/// //
/// let fruits = vec!["apple", "banana", "orange"];
/// print_pairs_col(&fruits);
/// // Output:
/// //
/// //          apple, banana
/// //          orange
/// //
/// ```
///
/// # Notes
/// - The function ensures proper formatting by including additional spacing
///     and newline characters.
/// - Elements must implement the `Display` trait to allow formatting
///     using `format!` and `println!`.
///
/// # Complexity
/// - Time complexity: O(n), where `n` is the number of elements in the slice.
/// - Space complexity: O(1), as it operates directly on the input slice
///     without allocating additional memory.
///
pub fn print_pairs_col<T: std::fmt::Display>(numvec: &[T]) {
    println!("\n");  // Pad the terminal display, for readability.

    // Loop until we reach the last element or the last pair
    let mut i = 0;
    while i + 1 < numvec.len() {
        let line = format!("\t\t\t{}, {}", numvec[i], numvec[i + 1]);
        println!("{}", line);
        i += 2;
    }

    if numvec.len() % 2 != 0 {
        // If odd number of elements, print last element.
        println!("\t\t\t{}", numvec[numvec.len() - 1]);
    }

    println!("\n");  // Pad the terminal display, for readability.
}

