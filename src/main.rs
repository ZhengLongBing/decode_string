pub fn decode_string(s: String) -> String {
    let mut stack: Vec<(String, usize)> = Vec::new();
    let mut current_string = String::new();
    let mut current_num = 0;

    for ch in s.chars() {
        match ch {
            '0'..='9' => {
                current_num = current_num * 10 + (ch.to_digit(10).unwrap() as usize);
            }
            '[' => {
                stack.push((current_string.clone(), current_num));
                current_string = String::new();
                current_num = 0;
            }
            ']' => {
                if let Some((prev_string, repeat_count)) = stack.pop() {
                    current_string = prev_string + &current_string.repeat(repeat_count);
                }
            }
            _ => {
                current_string.push(ch);
            }
        }
    }

    current_string
}

fn main() {
    println!("Hello World");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_case_1() {
        assert_eq!(decode_string("3[a]2[bc]".to_string()), "aaabcbc");
    }

    #[test]
    fn test_case_2() {
        assert_eq!(decode_string("3[a2[c]]".to_string()), "accaccacc");
    }

    #[test]
    fn test_case_3() {
        assert_eq!(decode_string("2[abc]3[cd]ef".to_string()), "abcabccdcdcdef");
    }
}
