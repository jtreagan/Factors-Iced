


//region State

pub struct State {
    num: i128,
    factorsvec: Vec<i128>,    
}

//endregion


//region Message

// ...code...

//endregion


//region Update

// ...code...

//endregion


//region View

// ...code...

//endregion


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
