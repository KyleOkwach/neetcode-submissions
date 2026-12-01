impl Solution {
    pub fn three_sum(nums: Vec<i32>) -> Vec<Vec<i32>> {
        let mut nums_sorted: Vec<i32> = nums.clone();
        nums_sorted.sort_unstable();
        let mut out: Vec<Vec<i32>> = Vec::new();


        for (index, num) in nums_sorted.iter().enumerate() {
            let mut group: Vec<i32> = Vec::new();

            let mut left: usize = index + 1;
            let mut right: usize = nums.len() - 1;
            
            while left < right {
                let sum = num + &nums_sorted[left] + &nums_sorted[right];

                if sum > 0 {
                    right = right - 1;
                } else if sum < 0 {
                    left = left + 1;
                } else {
                    group.push(*num);
                    group.push(nums_sorted[left]);
                    group.push(nums_sorted[right]);
                    
                    if !out.contains(&group) {
                        out.push(group.clone());
                    }
                    group.clear();
                    right = right - 1;
                }
            }

        }

        out
    }
}
