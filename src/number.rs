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

    pub(crate) fn looped_add(&self, other: RangeLimitedInt<MIN, MAX>) -> RangeLimitedInt<MIN, MAX> {
        if MAX - self.0 < other.0 {
            let overflow = other.0 - (MAX - self.0) - 1;
            RangeLimitedInt::<MIN, MAX>::new(MIN + overflow).unwrap()
        } else if (MIN + self.0) > other.0 {
            let underflow = other.0 - (MIN + self.0) + 1;
            RangeLimitedInt::<MIN, MAX>::new(MAX - underflow).unwrap()
        } else {
            RangeLimitedInt::<MIN, MAX>::new(self.0 + other.0).unwrap()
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
        let b = RangeLimitedInt::<0, 99>::new(20).unwrap();
        let c = a.looped_add(b);
        assert_eq!(c.value(), 10);

        let d = RangeLimitedInt::<0, 99>::new(10).unwrap();
        let e = RangeLimitedInt::<0, 99>::new(20).unwrap();
        let f = d.looped_add(e);
        assert_eq!(f.value(), 30);
    }
    #[test]
    fn test_neg() {
        let a = RangeLimitedInt::<0, 99>::new(50).unwrap();
        let b = -a;
        assert_eq!(b.value(), -50);
    }
    #[test]
    fn test_into() {
        let a = RangeLimitedInt::<0, 99>::new(50).unwrap();
        let b = a.into();
        assert_eq!(b, 50);
    }
}
