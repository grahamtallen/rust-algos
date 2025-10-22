fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod reverse_string {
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

#[cfg(test)]
mod word_count {
    use super::*;
    use std::collections::HashMap;

    fn word_frequency(input: &str) -> HashMap<String, i32> {
        let mut result = HashMap::new();
        for word in input.split_whitespace() {
            *result.entry(word.to_string()).or_insert(0) += 1;
        }
        return result;
    }

    #[test]
    fn test_word_frequency() {
        let result = word_frequency("hello world hello");
        let mut expected = HashMap::new();
        expected.insert("hello".to_string(), 2);
        expected.insert("world".to_string(), 1);
        assert_eq!(result, expected);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fizzbuzz(size: usize) -> Vec<String> {
        let mut result = vec!["".to_string(); size];
        for i in 0..result.len() {
            let real_i = i + 1;
            let by_3 = real_i % 3 == 0;
            let by_5 = real_i % 5 == 0;
            let by_15 = by_3 && by_5;
            if by_15 {
                result[i] = "FizzBuzz".to_string();
            } else if by_3 {
                result[i] = "Fizz".to_string();
            } else if by_5 {
                result[i] = "Buzz".to_string();
            }
        }
        result
    }

    #[test]
    fn test_fizzbuzz() {
        let fb = fizzbuzz(15);
        assert_eq!(fb[2], "Fizz"); // 3
        assert_eq!(fb[4], "Buzz"); // 5
        assert_eq!(fb[14], "FizzBuzz"); // 15
    }
}

#[cfg(test)]
mod palindrome {
    use super::*;
    fn is_palindrome(input: &str) -> bool {
        let input_vec: Vec<char> = input.chars().collect();
        let length = input_vec.len();
        let midpoint = length / 2;

        for i in 0..midpoint {
            if input_vec[i].to_ascii_lowercase() != input_vec[length - 1 - i].to_ascii_lowercase() {
                return false;
            }
        }
        true
    }

    #[test]
    fn test_is_palindrome() {
        assert!(!is_palindrome("rust"));
        assert!(is_palindrome("racecar"));
        assert!(is_palindrome("Madam"));
        assert!(!is_palindrome("Break"));
    }
}

#[cfg(test)]
mod countlinestest {
    use super::*;
    use std::fs;
    fn count_lines(input: &str) -> Option<usize> {
        let file = fs::read_to_string(input);
        match file {
            Ok(valid_file) => Some(valid_file.matches('\n').count()),
            Err(e) => {
                println!("Error: {}", e);
                None
            }
        }

        // let mut result = HashMap::new();
    }

    #[test]
    fn test_count_lines() {
        let filename = "testfile.txt";
        fs::write(filename, "line1\nline2\nline3\n").unwrap();
        assert_eq!(count_lines(filename).unwrap(), 3);
        fs::remove_file(filename).unwrap();
    }
}

#[cfg(test)]
mod dedup {
    use std::collections::HashMap;

    use super::*;
    fn dedup_vec(input: &Vec<i32>) -> Vec<i32> {
        let mut result: Vec<i32> = vec![];
        let mut seen: HashMap<i32, bool> = HashMap::new();
        for num in input {
            if !seen.contains_key(num) {
                result.push(*num);
            }
            seen.insert(*num, true);
        }
        result
    }

    #[test]
    fn test_dedup_vec() {
        let input = vec![1, 2, 2, 3, 1];
        let mut output = dedup_vec(&input);
        output.sort();
        assert_eq!(output, vec![1, 2, 3]);
    }
}

#[cfg(test)]
mod parsenum {
    use super::*;

    fn parse_numbers(input: &[&str]) -> Result<Vec<i32>, std::num::ParseIntError> {
        let mut result: Vec<i32> = vec![];
        for str_num in input {
            let n = str_num.parse::<i32>()?;
            result.push(n);
        }
        Ok(result)
    }

    #[test]
    fn test_parse_numbers() {
        let input1 = vec!["1", "2", "3"];
        assert_eq!(parse_numbers(&input1).unwrap(), vec![1, 2, 3]);
        assert!(parse_numbers(&vec!["a", "2"]).is_err());
    }
}

#[cfg(test)]
mod asynctimer {
    use super::*;
    use tokio::time::{Duration, Instant};

    async fn async_timer(count: u64) {
        tokio::time::sleep(Duration::from_secs(3)).await;
    }

    #[tokio::test]
    async fn test_async_timer() {
        let start = Instant::now();
        async_timer(3).await; // should tick 3 times
        assert!(start.elapsed() >= Duration::from_secs(3));
        assert!(start.elapsed() <= Duration::from_millis(3200));
    }
}

#[cfg(test)]
mod fetch_url_tests {
    use super::*;

    async fn fetch_url(url: String) -> Result<String, reqwest::Error> {
        let response = reqwest::get(url).await?;
        let body = response.text().await?;
        Ok(body)
    }

    #[tokio::test]
    async fn test_fetch_url() {
        let body = fetch_url("http://www.rust-lang.org".to_string())
            .await
            .unwrap();
        assert!(body.contains("Maintained by the Rust"));
    }
}

#[cfg(test)]
mod threadstest {
    use super::*;
    use std::sync::{Arc, Mutex};

    fn threaded_counter(count: i32, threadcount: i32) -> i32 {
        let shared = Arc::new(Mutex::new(0));

        let mut handles = vec![];
        for _ in 0..threadcount {
            let shared_clone = Arc::clone(&shared);
            let handle = std::thread::spawn(move || {
                let mut num = shared_clone.lock().unwrap();
                for _ in 0..count {
                    *num += 1;
                }
            });
            handles.push(handle);
        }
        // in each thread
        for handle in handles {
            handle.join().unwrap();
        }
        *shared.lock().unwrap()
    }
    #[test]
    fn test_threaded_counter() {
        let result = threaded_counter(5, 10);
        assert_eq!(result, 50);
    }
}

#[cfg(test)]
mod genericmax {
    use std::i32;

    use super::*;
    trait HasMin {
        const MIN: Self;
    }

    impl HasMin for i32 {
        const MIN: Self = i32::MIN;
    }

    fn max_in_vec<T: PartialOrd + Copy + HasMin>(items: &[T]) -> Option<T> {
        if items.is_empty() {
            None
        } else {
            let mut max = T::MIN;
            for value in items {
                if value > &max {
                    max = *value;
                }
            }
            Some(max)
        }
    }

    #[test]
    fn test_max_in_vec() {
        let nums = vec![3, 5, 1, 8];
        assert_eq!(max_in_vec(&nums), Some(8));
        let empty: Vec<i32> = vec![];
        assert_eq!(max_in_vec(&empty), None);
    }
}

#[cfg(test)]
mod wordindex {
    use super::*;
    use std::collections::HashMap;

    fn word_indices(text: &str) -> HashMap<String, Vec<usize>> {
        // TODO: implement

        let mut result: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, word) in text.split_ascii_whitespace().enumerate() {
            result.entry(word.to_ascii_lowercase()).or_default().push(i);
        }
        result
    }

    #[test]
    fn test_word_indices() {
        let map = word_indices("Rust rust is fast rust");
        assert_eq!(map["rust"], vec![0, 1, 4]);
        assert_eq!(map["is"], vec![2]);
    }
}

#[cfg(test)]
mod shapes {
    use std::f64::consts::PI;

    use super::*;

    trait Shape {
        fn area(&self) -> f64;
    }

    struct Circle {
        radius: f64,
    }
    struct Rectangle {
        width: f64,
        height: f64,
    }

    impl Shape for Circle {
        fn area(&self) -> f64 {
            // pi * r squared
            PI * (self.radius.powf(2.00))
        }
    }

    impl Shape for Rectangle {
        fn area(&self) -> f64 {
            self.width * self.height
        }
    }

    #[test]
    fn test_shape_areas() {
        let c = Circle { radius: 2.0 };
        let r = Rectangle {
            width: 3.0,
            height: 4.0,
        };
        assert!((c.area() - 12.56).abs() < 0.1);
        assert_eq!(r.area(), 12.0);
    }
}

#[cfg(test)]
mod kv_basic {
    use super::*;
    use std::{collections::HashMap, sync::Mutex};

    struct KVStore {
        data: Mutex<HashMap<String, String>>,
    }

    impl KVStore {
        fn new() -> Self {
            KVStore {
                data: Mutex::new(HashMap::new()),
            }
        }
        fn set(&mut self, key: String, value: String) {
            let result = self.data.lock();
            match result {
                Ok(mut result) => {
                    result.insert(key, value);
                }
                _err => {
                    println!("Error getting key: {}", key);
                }
            }
        }
        fn get(&self, key: &str) -> Option<String> {
            /* TODO */
            let result = self.data.lock();
            match result {
                Ok(result) => result.get(key).cloned(),
                _Err => {
                    println!("Error getting key: {}", key);
                    None
                }
            }
        }
    }

    #[test]
    fn test_kv_basic() {
        let mut kv = KVStore::new();
        kv.set("a".into(), "1".into());
        assert_eq!(kv.get("a"), Some("1".into()));
    }
}
