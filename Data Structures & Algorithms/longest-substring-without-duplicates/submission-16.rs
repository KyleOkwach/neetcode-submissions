impl Solution {
    pub fn length_of_longest_substring(s: String) -> i32 {
        let mut last_seen = [None; 128];
        let mut start = 0;
        let mut out = 0;

        for (i, &byte) in s.as_bytes().iter().enumerate() {
            if let Some(prev_idx) = last_seen[byte as usize] {
                // Only move start forward; never backward
                start = start.max(prev_idx + 1);
            }
            last_seen[byte as usize] = Some(i);
            out = out.max((i - start + 1) as i32);
        }

        out
    }
}
