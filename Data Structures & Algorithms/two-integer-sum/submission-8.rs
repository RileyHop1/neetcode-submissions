impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {


        let mut has = HashMap::new();

        let mut iter = nums.iter();

        for (i, &num) in nums.iter().enumerate() {


            if has.contains_key(&(target - num)) {
                return vec!(*has.get(&(target - num)).unwrap() as i32, i as i32);
            } else {
                has.insert(num, i as i32);
            }
        }

        return vec![];
        

    }
}
