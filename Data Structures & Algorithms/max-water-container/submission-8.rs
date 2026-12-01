impl Solution {
    pub fn max_area(heights: Vec<i32>) -> i32 {
        use std::cmp;

        if heights.len() < 2 {
            return 0;
        }

        let n = heights.len();
        let mut left: usize = 0;
        let mut right: usize = n - 1;

        let mut max = 0;
        
        while left < right {
            let curr = cmp::min(heights[left], heights[right]) * ((right - left) as i32);
            max = cmp::max(max, curr);

            if heights[left] < heights[right] {
                left = left + 1;
            } else if heights[left] > heights[right] {
                right = right - 1;
            } else {
                right = right - 1;
            }
        }

        max
    }
}
