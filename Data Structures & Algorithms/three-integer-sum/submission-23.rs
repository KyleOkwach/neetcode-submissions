impl Solution {
    pub fn three_sum(nums: Vec<i32>) -> Vec<Vec<i32>> {
        let mut nums: Vec<i32> = nums.clone();
        nums.sort();
        let mut out: Vec<Vec<i32>> = Vec::new();
        let n = nums.len();


        for i in 0..n {
            if nums[i] > 0 { break; }
            if i > 0 && nums[i] == nums[i - 1] { continue; }

            let mut left = i + 1;
            let mut right = n - 1;
            
            while left < right {
                let sum = nums[i] + nums[left] + nums[right];
                if sum > 0 {
                    right = right - 1;
                } else if sum < 0 {
                    left = left + 1;
                } else {
                    out.push(vec![
                        nums[i],
                        nums[left],
                        nums[right]
                    ]);
                    
                    left += 1;
                    right -= 1;
                    while left < right && nums[left] == nums[left - 1] { left += 1 }
                    while left < right && nums[right] == nums[right + 1] { right -= 1; }
                }
            }

        }

        out
    }
}
