use std::ops::RangeInclusive;

pub struct TaskQuery<'a> {
    pub kind: Option<&'a str>,
    pub priority: Option<RangeInclusive<u8>>,
    pub max_attempts: Option<RangeInclusive<u8>>,
}
