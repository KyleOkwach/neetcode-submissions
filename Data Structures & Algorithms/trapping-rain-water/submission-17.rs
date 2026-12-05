impl Solution {
    pub fn trap(height: Vec<i32>) -> i32 {
        if height.is_empty() {
            return 0;
        }

        let (mut l, mut r) = (0, height.len() - 1);
        let (mut max_l, mut max_r) = (0, 0);
        let mut res = 0;

        while l < r {
            if height[l] <= height[r] {
                max_l = max_l.max(height[l]);
                res += max_l - height[l];
                l += 1;
            } else {
                max_r = max_r.max(height[r]);
                res += max_r - height[r];
                r -= 1;
            }
        }

        res
    }
}
