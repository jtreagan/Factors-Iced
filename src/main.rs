use factors2::numtheory;

fn main() {
    let factorsvec = numtheory::findfctr_pairs(1000000);

    print_pairs(&factorsvec);

    // println!("\n {:?} \n", factorsvec);
}


/// Prints a vector in pairs of successive elements, one pair per line.
/// If the vector has an odd number of elements, the last element prints
/// on the last line.
/// --- Currently inserts three tabs for readability sake.  Probably need
///     to remove those tabs & format the output in the calling function.
///
pub fn print_pairs(numvec: &Vec<i128>) {
    let mut i = 0;
    let mut line = String::new();
    println!("\n");

    while i < numvec.len() {
        line = format!("\t\t\t{}, {}", numvec[i], numvec[i+1]);
        println!("{}", line);
        i += 2;
    }
    if numvec.len() % 2 != 0 {  // If odd number of elements, print last element.
        println!("{}", numvec[numvec.len() - 1]);
    }
}

