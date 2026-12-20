use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AnimatorValue2D {
    Float(f32),
    Integer(i32),
    Bool(bool),
    Trigger(bool),
}

impl Animator2D {
    /// Signed CRC-32 of the UTF-8 parameter or state name.
    pub fn string_to_hash(name: &str) -> i32 {
        crc32fast::hash(name.as_bytes()) as i32
    }

    pub fn parameter_by_hash(&self, hash: i32) -> Option<&AnimatorParameter2D> {
        self.parameters
            .iter()
            .find(|p| Self::string_to_hash(&p.name) == hash)
    }

    /// The implicit base layer is zero; authored overlays start at one.
    pub fn layer_index(&self, name: &str) -> Option<usize> {
        if name == "Base Layer" {
            return Some(0);
        }
        self.layers
            .iter()
            .position(|l| l.name == name)
            .map(|i| i + 1)
    }
}

impl AnimationPlayer2D {
    pub fn parameter_by_hash(&self, animator: &Animator2D, hash: i32) -> Option<AnimatorValue2D> {
        let p = animator.parameter_by_hash(hash)?;
        Some(match p.kind {
            AnimatorParameterKind2D::Float { .. } => {
                AnimatorValue2D::Float(self.parameter_number(animator, &p.name)? as f32)
            }
            AnimatorParameterKind2D::Integer { .. } => {
                AnimatorValue2D::Integer(self.parameter_number(animator, &p.name)? as i32)
            }
            AnimatorParameterKind2D::Bool { .. } => {
                AnimatorValue2D::Bool(self.parameter_value(animator, &p.name)?)
            }
            AnimatorParameterKind2D::Trigger => {
                AnimatorValue2D::Trigger(self.parameter_value(animator, &p.name)?)
            }
        })
    }

    pub fn set_parameter_by_hash(
        &mut self,
        animator: &Animator2D,
        hash: i32,
        value: AnimatorValue2D,
    ) -> Result<()> {
        let p = animator
            .parameter_by_hash(hash)
            .context("Unknown Animator parameter hash")?;
        match value {
            AnimatorValue2D::Float(v) => self.set_float(animator, &p.name, v),
            AnimatorValue2D::Integer(v) => self.set_integer(animator, &p.name, v),
            AnimatorValue2D::Bool(v) => self.set_bool(animator, &p.name, v),
            AnimatorValue2D::Trigger(v) => self.set_trigger(animator, &p.name, v),
        }
    }

    pub fn set_float_damped(
        &mut self,
        animator: &Animator2D,
        name: &str,
        target: f32,
        damp_time: f32,
        delta_time: f32,
    ) -> Result<()> {
        ensure!(
            target.is_finite() && damp_time.is_finite() && delta_time.is_finite(),
            "Invalid damping parameters"
        );
        let current = self
            .parameter_number(animator, name)
            .context("Unknown numeric Animator parameter")?;
        let value = if damp_time <= 0. {
            target
        } else {
            let time = f64::from(delta_time).abs();
            let blend = time / (f64::from(damp_time) + time);
            (current + (f64::from(target) - current) * blend) as f32
        };
        self.set_float(animator, name, value)
    }

    pub fn set_float_damped_by_hash(
        &mut self,
        animator: &Animator2D,
        hash: i32,
        target: f32,
        damp_time: f32,
        delta_time: f32,
    ) -> Result<()> {
        let p = animator
            .parameter_by_hash(hash)
            .context("Unknown Animator parameter hash")?;
        self.set_float_damped(animator, &p.name, target, damp_time, delta_time)
    }

    pub fn layer_weight_at(&self, animator: &Animator2D, index: usize) -> Option<f32> {
        if index == 0 {
            return Some(1.);
        }
        self.layer_weight(animator, &animator.layers.get(index - 1)?.name)
    }

    pub fn set_layer_weight_at(
        &mut self,
        animator: &Animator2D,
        index: usize,
        weight: f32,
    ) -> Result<()> {
        ensure!(weight.is_finite(), "Invalid layer weight");
        if index == 0 {
            return Ok(());
        }
        self.set_layer_weight(
            animator,
            &animator
                .layers
                .get(index - 1)
                .context("Unknown Animator layer")?
                .name,
            weight,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hashes_match_unity_6000_5_11f1_including_multibyte_names() {
        for (name, expected) in [
            ("", 0),
            ("a\0b", 367556721),
            ("Idle", 2081823275),
            ("Base Layer.Idle", 1432961145),
            ("walk", -1919845803),
            ("Скорость", -1701688522),
            ("猫", -2049002992),
        ] {
            assert_eq!(Animator2D::string_to_hash(name), expected);
        }
    }
}
