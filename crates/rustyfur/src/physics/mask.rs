/// 64-bit physics mask. Conversion to a conventional layer mask keeps its low 32 bits.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub struct PhysicsMask(pub u64);
impl PhysicsMask {
    pub fn from_indices(indices: impl IntoIterator<Item = u32>) -> anyhow::Result<Self> {
        let mut mask = Self::default();
        for bit in indices {
            mask.set_bit(bit)?;
        }
        Ok(mask)
    }
    pub fn set_bit(&mut self, bit: u32) -> anyhow::Result<()> {
        anyhow::ensure!(bit < 64, "Bit index out of range");
        self.0 |= 1u64 << bit;
        Ok(())
    }
    pub fn reset_bit(&mut self, bit: u32) -> anyhow::Result<()> {
        anyhow::ensure!(bit < 64, "Bit index out of range");
        self.0 &= !(1u64 << bit);
        Ok(())
    }
    pub fn is_bit_set(self, bit: u32) -> bool {
        bit < 64 && self.0 & (1u64 << bit) != 0
    }
    pub fn any(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
    pub fn all(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
    pub fn layer_mask(self) -> u32 {
        self.0 as u32
    }
    pub fn indices(self) -> impl Iterator<Item = u32> {
        PhysicsBitIndices::set(self)
    }
    pub fn reset_indices(self) -> PhysicsBitIndices {
        PhysicsBitIndices::reset(self)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct PhysicsBitIndices(u64);
impl PhysicsBitIndices {
    pub fn set(mask: PhysicsMask) -> Self {
        Self(mask.0)
    }
    pub fn reset(mask: PhysicsMask) -> Self {
        Self(!mask.0)
    }
}
impl Iterator for PhysicsBitIndices {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            return None;
        }
        let bit = self.0.trailing_zeros();
        self.0 &= self.0 - 1;
        Some(bit)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.0.count_ones() as usize;
        (n, Some(n))
    }
}
impl ExactSizeIterator for PhysicsBitIndices {}
impl std::iter::FusedIterator for PhysicsBitIndices {}
impl From<u32> for PhysicsMask {
    fn from(v: u32) -> Self {
        Self(v.into())
    }
}
impl From<u64> for PhysicsMask {
    fn from(v: u64) -> Self {
        Self(v)
    }
}
impl From<PhysicsMask> for u64 {
    fn from(v: PhysicsMask) -> Self {
        v.0
    }
}
impl std::ops::BitAnd for PhysicsMask {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }
}
impl std::ops::BitOr for PhysicsMask {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}
impl std::ops::BitXor for PhysicsMask {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        Self(self.0 ^ rhs.0)
    }
}
impl std::ops::Not for PhysicsMask {
    type Output = Self;
    fn not(self) -> Self {
        Self(!self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upper_bits_survive_set_operations_and_truncate_only_on_conversion() -> anyhow::Result<()> {
        let mut m = PhysicsMask::from_indices([0, 31, 63])?;
        assert_eq!(m.indices().collect::<Vec<_>>(), [0, 31, 63]);
        assert_eq!(m.layer_mask(), 0x80000001);
        assert!(m.all(PhysicsMask(1 << 63)));
        m.reset_bit(31)?;
        assert!(!m.is_bit_set(31));
        assert!(m.set_bit(64).is_err());
        Ok(())
    }
}
impl std::ops::Shl<i32> for PhysicsMask {
    type Output = Self;
    fn shl(self, count: i32) -> Self {
        Self(self.0.wrapping_shl(count as u32))
    }
}
impl std::ops::Shr<i32> for PhysicsMask {
    type Output = Self;
    fn shr(self, count: i32) -> Self {
        Self(self.0.wrapping_shr(count as u32))
    }
}

/// Two-way category filtering, with a signed override for a shared nonzero group.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct ShapeContactFilter2D {
    pub categories: PhysicsMask,
    pub contacts: PhysicsMask,
    pub group_index: i32,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum ContactFilterMode2D {
    #[default]
    Both,
    Either,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum ContactFilterGroupMode2D {
    #[default]
    Group,
    Filtering,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ContactFilterPolicy2D {
    pub mode: ContactFilterMode2D,
    pub groups: ContactFilterGroupMode2D,
}
impl ShapeContactFilter2D {
    pub const fn new(categories: PhysicsMask, contacts: PhysicsMask, group_index: i32) -> Self {
        Self {
            categories,
            contacts,
            group_index,
        }
    }
    pub fn can_contact(self, other: Self) -> bool {
        self.can_contact_with(other, ContactFilterPolicy2D::default())
    }

    pub fn can_contact_with(self, other: Self, policy: ContactFilterPolicy2D) -> bool {
        let same_group = self.group_index == other.group_index;
        match policy.groups {
            ContactFilterGroupMode2D::Group if same_group && self.group_index != 0 => return self.group_index > 0,
            ContactFilterGroupMode2D::Filtering if !same_group => return false,
            _ => {}
        }
        let forward = self.contacts.any(other.categories);
        let reverse = other.contacts.any(self.categories);
        match policy.mode {
            ContactFilterMode2D::Both => forward && reverse,
            ContactFilterMode2D::Either => forward || reverse,
        }
    }
}
#[cfg(test)]
mod contact_filter_tests {
    use super::*;
    #[test]
    fn matching_groups_override_bidirectional_masks() {
        let high = PhysicsMask(1 << 60);
        let low = PhysicsMask(1);
        let mut a = ShapeContactFilter2D::new(high, low, 0);
        let mut b = ShapeContactFilter2D::new(low, high, 0);
        assert!(a.can_contact(b));
        b.group_index = -1;
        a.group_index = -1;
        assert!(!a.can_contact(b));
        b.contacts = PhysicsMask(0);
        a.group_index = 1;
        assert!(!a.can_contact(b));
        b.group_index = 1;
        assert!(a.can_contact(b));
    }
}
