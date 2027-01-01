impl Solution {
    pub fn is_palindrome(s: String) -> bool {

        let temp: Vec<char> = s.chars().collect();
        let mut v: Vec<char> = Vec::new();

        for i in temp {
            if  i.is_alphanumeric() {
                v.push(i.to_ascii_lowercase());
            }
        }
        let mut front = v.iter(); 
        let mut back = v.iter().rev();

        while let (Some(f), Some(b)) = 
            (front.next(), back.next())   {

            if f != b {
                return false;
            }
        }

        return true;

    }
}
