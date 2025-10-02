fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reverse_string(input: &String) -> String {
        return input.chars().rev().collect();
    }
    #[test]
    fn test_reverse_string() {
        assert_eq!(reverse_string(&"rust".to_string()), "tsur");
        assert_eq!(reverse_string(&"Racecar".to_string()), "racecaR");
        assert_eq!(reverse_string(&"".to_string()), "");
    }
}
