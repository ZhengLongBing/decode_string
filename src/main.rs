fn decode_string(encoded_string: &str) -> String {
    let mut str_stack = Vec::new();
    str_stack.push(String::new());
    let mut num_stack = Vec::new();
    let mut curr_num = String::new();
    let mut curr_str = String::new();

    for ch in encoded_string.chars() {
        match ch {
            '0'..='9' => {
                if !curr_str.is_empty() {
                    str_stack.push(curr_str.clone());
                    curr_str.clear();
                }
                curr_num.push(ch)
            }
            '[' => {
                let num = curr_num.parse::<i32>().unwrap();
                curr_num.clear();
                num_stack.push(num);
            }
            ']' => {
                if !curr_str.is_empty() {
                    str_stack.push(curr_str.clone());
                    curr_str.clear();
                }
                let num = num_stack.pop().unwrap();
                let curr_str = str_stack.pop().unwrap();
                let curr_str = curr_str.repeat(num as usize);
                let mut prev_str = str_stack.pop().unwrap();
                prev_str = prev_str + &curr_str;
                str_stack.push(prev_str);
            }
            ch => curr_str.push(ch),
        }
    }

    str_stack.pop().unwrap() + &curr_str
}

fn main() {
    println!("Hello World");
}

#[test]
fn test0() {
    assert_eq!("aaabcbc", decode_string("3[a]2[bc]"));
}

#[test]
fn test1() {
    assert_eq!("accaccacc", decode_string("3[a2[c]]"));
}

#[test]
fn test2() {
    assert_eq!("abcabccdcdcdef", decode_string("2[abc]3[cd]ef"));
}
