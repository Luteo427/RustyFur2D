use super::ActionValue2D;
use anyhow::{ensure, Result};
use std::{any::Any, sync::Arc};

trait Value: Send + Sync + std::fmt::Debug {
    fn as_any(&self) -> &dyn Any;
    fn equal(&self, other: &dyn Value) -> bool;
    fn neutral(&self) -> Arc<dyn Value>;
}
impl<T: Send + Sync + std::fmt::Debug + Default + PartialEq + 'static> Value for T {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn equal(&self, other: &dyn Value) -> bool {
        other.as_any().downcast_ref::<T>() == Some(self)
    }
    fn neutral(&self) -> Arc<dyn Value> {
        Arc::new(T::default())
    }
}

/// A snapshot of a backend-defined control. Actuation is independent of the
/// payload, so even values without a natural norm can participate in actions.
#[derive(Clone, Debug)]
pub struct CustomActionValue2D {
    value: Arc<dyn Value>,
    pub(crate) magnitude: f32,
}
impl PartialEq for CustomActionValue2D {
    fn eq(&self, other: &Self) -> bool {
        self.magnitude == other.magnitude && self.value.equal(other.value.as_ref())
    }
}
impl CustomActionValue2D {
    pub fn new<T: Send + Sync + std::fmt::Debug + Default + PartialEq + 'static>(
        value: T,
        magnitude: f32,
    ) -> Result<Self> {
        ensure!(
            magnitude.is_finite() && magnitude >= 0.,
            "Invalid control magnitude"
        );
        Ok(Self {
            value: Arc::new(value),
            magnitude,
        })
    }
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        self.value.as_any().downcast_ref()
    }
    pub(super) fn neutral(&self) -> Self {
        Self {
            value: self.value.neutral(),
            magnitude: 0.,
        }
    }
}

impl ActionValue2D {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        let value: &dyn Any = match self {
            Self::Scalar(v) => v,
            Self::Vector(v) => v,
            Self::Custom(v) => return v.downcast_ref(),
        };
        value.downcast_ref()
    }
}

/// For types defined outside RustyFur, use read_action_value_as::<TypedAction2D<T>>.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct TypedAction2D<T>(pub T);
impl<T: Clone + 'static> TryFrom<ActionValue2D> for TypedAction2D<T> {
    type Error = anyhow::Error;
    fn try_from(value: ActionValue2D) -> Result<Self> {
        value.downcast_ref::<T>().cloned().map(Self).ok_or_else(|| {
            anyhow::anyhow!(
                "Incompatible control type, requested {}",
                std::any::type_name::<T>()
            )
        })
    }
}
macro_rules! typed_reads {
    ($($t:ty),*)=>{$(
        impl TryFrom<ActionValue2D> for $t {
            type Error=anyhow::Error;
            fn try_from(value:ActionValue2D)->Result<Self>{Ok(TypedAction2D::<Self>::try_from(value)?.0)}
        }
    )*};
}
typed_reads!(
    i32,
    u32,
    i64,
    u64,
    f64,
    bool,
    glam::IVec2,
    glam::UVec2,
    glam::DVec2
);
