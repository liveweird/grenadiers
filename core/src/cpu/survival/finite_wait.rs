use crate::game::Tick;

/// Inclusive execution-update bounds read from already committed authority.
#[cfg(feature = "cpu-experiments")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FiniteStopAuthority {
    pub first_update: Tick,
    pub last_update: Tick,
    pub validated_at: Tick,
}

#[cfg(feature = "cpu-experiments")]
pub(super) fn bounded_authority(
    first_update: Tick,
    inclusive_input_boundary: Tick,
    exclusive_certificate_boundary: Tick,
    validated_at: Tick,
) -> Option<FiniteStopAuthority> {
    let certificate_last = exclusive_certificate_boundary.0.checked_sub(1).map(Tick)?;
    let last_update = inclusive_input_boundary.min(certificate_last);
    (first_update <= last_update).then_some(FiniteStopAuthority {
        first_update,
        last_update,
        validated_at,
    })
}

#[cfg(all(test, feature = "cpu-experiments"))]
mod tests {
    use super::*;

    #[test]
    fn finite_authority_uses_inclusive_input_and_exclusive_certificate_bounds() {
        assert_eq!(
            bounded_authority(Tick(11), Tick(14), Tick(14), Tick(10)),
            Some(FiniteStopAuthority {
                first_update: Tick(11),
                last_update: Tick(13),
                validated_at: Tick(10),
            })
        );
        assert_eq!(
            bounded_authority(Tick(11), Tick(12), Tick(20), Tick(10))
                .unwrap()
                .last_update,
            Tick(12)
        );
    }

    #[test]
    fn finite_authority_rejects_empty_and_overflowed_intervals() {
        assert_eq!(
            bounded_authority(Tick(11), Tick(10), Tick(20), Tick(10)),
            None
        );
        assert_eq!(bounded_authority(Tick(0), Tick(0), Tick(0), Tick(0)), None);
    }
}
