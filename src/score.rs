use crate::model::RatingField;

/// Overall score: average of field values.
/// If `ignore_zeros`, only fields with value > 0 are included.
pub fn overall(fields: &[RatingField], ignore_zeros: bool) -> Option<f32> {
    let mut sum = 0.0f32;
    let mut wsum = 0.0f32;
    for f in fields {
        if ignore_zeros && f.value <= 0.0 {
            continue;
        }
        let w = if f.weight > 0.0 { f.weight } else { 1.0 };
        sum += f.value * w;
        wsum += w;
    }
    if wsum <= 0.0 {
        None
    } else {
        Some(sum / wsum)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::RatingField;

    #[test]
    fn average_simple() {
        let fields = vec![
            RatingField {
                id: "a".into(),
                name: "A".into(),
                value: 8.0,
                weight: 1.0,
                is_builtin: true,
            },
            RatingField {
                id: "b".into(),
                name: "B".into(),
                value: 6.0,
                weight: 1.0,
                is_builtin: true,
            },
        ];
        assert!((overall(&fields, false).unwrap() - 7.0).abs() < 0.01);
    }

    #[test]
    fn ignore_zeros() {
        let fields = vec![
            RatingField {
                id: "a".into(),
                name: "A".into(),
                value: 10.0,
                weight: 1.0,
                is_builtin: true,
            },
            RatingField {
                id: "b".into(),
                name: "B".into(),
                value: 0.0,
                weight: 1.0,
                is_builtin: true,
            },
        ];
        assert!((overall(&fields, true).unwrap() - 10.0).abs() < 0.01);
        assert!((overall(&fields, false).unwrap() - 5.0).abs() < 0.01);
    }

    #[test]
    fn empty_is_none() {
        assert!(overall(&[], true).is_none());
        let zeros = vec![RatingField {
            id: "a".into(),
            name: "A".into(),
            value: 0.0,
            weight: 1.0,
            is_builtin: true,
        }];
        assert!(overall(&zeros, true).is_none());
    }
}
