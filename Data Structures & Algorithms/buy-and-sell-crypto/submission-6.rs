impl Solution {
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        use std::cmp;

        let mut stack: Vec<i32> = Vec::new();
        let mut max: i32 = 0;
        stack.push(prices[0]);

        for i in prices {
            let profit = i - stack.last().unwrap();

            if let Some(&top) = stack.last() {
                if i < top {
                    stack.pop();
                    stack.push(i);
                }
            }

            max = cmp::max(profit, max);
        }

        max
    }
}
