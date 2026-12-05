pub fn u32_to_octal_num(mut num: u32) -> u64 {
    let mut octal_digits: u64 = 0;
    let mut place: u64 = 1;

    while num > 0 {
        // Extract the last 3 bits (equivalent to num % 8)
        let digit = (num & 7) as u64;

        octal_digits += digit * place;

        // Shift right by 3 bits (equivalent to num /= 8)
        num >>= 3;
        place *= 10;
    }

    octal_digits
}

// Replace digits in a number with a new digit without stringification
pub fn replace_digit(mut num: u32, target: u32, replacement: u32) -> u64 {
    // Handle the edge case where the input number itself is 0
    if num == 0 {
        return if target == 0 {
            u64::from(replacement)
        } else {
            0
        };
    }

    let mut result = 0;
    let mut place = 1;

    while num > 0 {
        // Extract the rightmost digit
        let mut digit = num % 10;

        // Swap it if it matches the target
        if digit == target {
            digit = replacement;
        }

        // Add the digit back at its proper place value
        result += u64::from(digit) * place;

        // Move to the next digit to the left
        place *= 10;
        num /= 10;
    }

    result
}
