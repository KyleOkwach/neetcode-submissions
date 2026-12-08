impl Solution {
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        use std::cmp;

        let mut buffer: i32 = prices[0];
        let mut max: i32 = 0;

        for &i in &prices {
            let profit = i - buffer;
            buffer = cmp::min(i, buffer);
            // max = cmp::max(profit, max);
            max = max.max(profit)
        }

        max
    }
}
