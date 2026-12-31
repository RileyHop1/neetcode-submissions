impl Solution {
    pub fn longest_common_prefix(strs: Vec<String>) -> String {
        let mut s: String = String::from("");
        let mut l: usize = 0;

        loop {
            let mut temp: char = '\0';

            for i in &strs {

                let c: Vec<char> = i.chars().collect();

                if l >= c.len() {
                    return s;
                } if temp == '\0' {
                    temp = c[l];

                } else if c[l] != temp {
                    return s;
                }
            }
            
            s = s + &temp.to_string();

            l += 1;
        }

    }
}
