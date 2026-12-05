impl Solution {
    pub fn trap(height: Vec<i32>) -> i32 {
        use std::cmp;

        let n = height.len();
        let mut l = 0;
        let mut r = n - 1 ;
        let mut max_l = 0;
        let mut max_r = 0;
        let mut res = 0;
        
        while l < r {
            if height[l] <= height[r] {
                max_l = cmp::max(max_l, height[l]);
                res += max_l - height[l];
                l += 1;
            } else {
                max_r = cmp::max(max_r, height[r]);
                res += max_r - height[r];
                r -= 1;
            }
        }

        res
    }
}
