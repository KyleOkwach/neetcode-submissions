impl Solution {
    pub fn trap(height: Vec<i32>) -> i32 {
        use std::cmp;

        let n: usize = height.len();
        let mut max_left: Vec<i32> = vec![0; n];
        let mut max_right: Vec<i32> = vec![0; n];
        let mut max = 0;
        let mut res = 0;

        for i in 0..n {
            max_left[i] = max;
            if height[i] > max {
                max = height[i];
            }
        }

        max = 0;
        for i in (0..n).rev() {
            max_right[i] = max;
            if height[i] > max {
                max = height[i];
            }
        }

        for i in 0..n {
            let l = max_left[i];
            let r = max_right[i];
            let min = cmp::min(l, r);

            if height[i] < min {
                // println!("Left {}, Right {}, Current {}", l, r, height[i]);
                res = res + (min - height[i]);
            }
        }

        res
    }
}
