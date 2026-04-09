//! Channel descriptors.

use qi_core::SubsystemDims;

/// The representation family for a channel object.
///
/// Invariants:
/// - every variant identifies a valid channel representation family
///
/// Canonical form:
/// - variants are canonical by construction
///
/// Complexity:
/// - copying and comparison are `O(1)`
///
/// Panic safety:
/// - this enum is panic-free
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChannelRepresentation {
    /// A Kraus-family representation.
    Kraus,
    /// A Choi-matrix representation.
    Choi,
    /// A superoperator representation.
    SuperOp,
    /// A Stinespring representation.
    Stinespring,
}

/// A validated channel shape descriptor.
///
/// Invariants:
/// - `input` and `output` are individually valid left-to-right subsystem
///   dimension lists
/// - `representation` is explicit and does not imply hidden conversion
///
/// Canonical form:
/// - the triple `(input, output, representation)` exactly as stored
///
/// Complexity:
/// - construction is `O(1)` after validating the dimension lists
/// - queries are `O(1)`
///
/// Panic safety:
/// - this type is panic-free
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelShape {
    input: SubsystemDims,
    output: SubsystemDims,
    representation: ChannelRepresentation,
}

impl ChannelShape {
    /// Construct a channel descriptor.
    #[must_use]
    pub fn new(
        input: SubsystemDims,
        output: SubsystemDims,
        representation: ChannelRepresentation,
    ) -> Self {
        Self {
            input,
            output,
            representation,
        }
    }

    /// Return the channel input dimensions.
    #[must_use]
    pub fn input(&self) -> &SubsystemDims {
        &self.input
    }

    /// Return the channel output dimensions.
    #[must_use]
    pub fn output(&self) -> &SubsystemDims {
        &self.output
    }

    /// Return the representation family.
    #[must_use]
    pub const fn representation(&self) -> ChannelRepresentation {
        self.representation
    }
}

#[cfg(test)]
mod tests {
    use super::{ChannelRepresentation, ChannelShape};
    use qi_core::{CoreError, SubsystemDims};

    #[test]
    fn channel_shape_exposes_validated_dimensions() -> Result<(), CoreError> {
        let shape = ChannelShape::new(
            SubsystemDims::new(vec![2, 2])?,
            SubsystemDims::new(vec![4])?,
            ChannelRepresentation::SuperOp,
        );
        assert_eq!(shape.input().len(), 2);
        assert_eq!(shape.output().len(), 1);
        assert_eq!(shape.representation(), ChannelRepresentation::SuperOp);
        Ok(())
    }
}
