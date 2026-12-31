impl Solution {
    pub fn get_concatenation(nums: Vec<i32>) -> Vec<i32> {

        let mut v = Vec::new();

        for i in 1..3 {
            for j in &nums {
                v.push(*j);
            }
        }

        v

    }
}
