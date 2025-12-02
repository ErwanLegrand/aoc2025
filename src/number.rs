// Custom type: range-limited integers, ADA-style!

pub(crate) struct RangeLimitedInt<const MIN: i32, const MAX: i32>(i32);

#[derive(Debug)]
pub(crate) enum RangeLimitedIntError {
    OutOfRange,
}

impl<const MIN: i32, const MAX: i32> RangeLimitedInt<MIN, MAX> {
    // Constructor
    pub(crate) fn new(value: i32) -> Result<RangeLimitedInt<MIN, MAX>, RangeLimitedIntError> {
        // Return an error if the value is out of range
        if value < MIN || value > MAX {
            return Err(RangeLimitedIntError::OutOfRange);
        }
        Ok(RangeLimitedInt::<MIN, MAX>(value))
    }

    pub(crate) fn value(&self) -> i32 {
        self.0
    }

    pub(crate) fn looped_add(&self, other: i32) -> RangeLimitedInt<MIN, MAX> {
        let range = MAX - MIN + 1;
        let other = other % range;
        if (MAX - other) < self.0 {
            let overflow = self.0 - (MAX - other) - 1;
            RangeLimitedInt::<MIN, MAX>::new(MIN + overflow).unwrap()
        } else {
            RangeLimitedInt::<MIN, MAX>::new(self.0 + other).unwrap()
        }
    }
}

impl<const MIN: i32, const MAX: i32> std::ops::Neg for RangeLimitedInt<MIN, MAX> {
    type Output = i32;

    fn neg(self) -> i32 {
        -self.0
    }    
}

impl<const MIN: i32, const MAX: i32> std::convert::From<RangeLimitedInt<MIN, MAX>> for i32 {
    fn from(val: RangeLimitedInt<MIN, MAX>) -> Self {
        val.0
    }
}

// Unit tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        assert!(RangeLimitedInt::<0, 99>::new(50).is_ok());
        assert!(RangeLimitedInt::<0, 99>::new(-1).is_err());
        assert!(RangeLimitedInt::<0, 99>::new(100).is_err());
    }
    #[test]
    fn test_looped_add() {
        let a = RangeLimitedInt::<0, 99>::new(90).unwrap();
        let b = a.looped_add(20);
        assert_eq!(b.value(), 10);

        let c = RangeLimitedInt::<0, 99>::new(10).unwrap();
        let d = c.looped_add(20);
        assert_eq!(d.value(), 30);

        let g = RangeLimitedInt::<-99, 99>::new(95).unwrap();
        let h = g.looped_add(10);
        assert_eq!(h.value(), -94);
    }
    #[test]
    fn test_neg() {
        let a = RangeLimitedInt::<0, 99>::new(50).unwrap();
        let b = -a;
        assert_eq!(b, -50);
    }
    #[test]
    fn test_into() {
        let a = RangeLimitedInt::<0, 99>::new(50).unwrap();
        let b: i32 = a.into();
        assert_eq!(b, 50);
    }
}
