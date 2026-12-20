use super::*;
use anyhow::{Result, bail, ensure};
use std::any::Any;

/// Field metadata for custom rule scripts. Static fields can use a no-op copy
/// function since their storage already belongs to the type.
pub struct RuleField2D<T> {
    pub name: &'static str,
    pub public: bool,
    pub serialized: bool,
    pub hidden: bool,
    pub dont_override: bool,
    pub copy: fn(&T, &mut T),
}
impl<T> RuleField2D<T> {
    pub const fn new(name: &'static str, copy: fn(&T, &mut T)) -> Self {
        Self {
            name,
            public: true,
            serialized: false,
            hidden: false,
            dont_override: false,
            copy,
        }
    }
}
pub fn custom_rule_fields<T: TileScript2D>(
    is_override: bool,
) -> impl Iterator<Item = &'static RuleField2D<T>> {
    T::rule_fields().iter().filter(move |f| {
        (f.public || f.serialized)
            && !f.hidden
            && (!is_override || !f.dont_override)
            && !matches!(
                f.name,
                "m_DefaultSprite"
                    | "m_DefaultGameObject"
                    | "m_DefaultColliderType"
                    | "m_TilingRules"
            )
    })
}
pub(super) type Prepare = fn(&ScriptedTileAsset2D, &mut ScriptedTileAsset2D) -> Result<()>;
fn typed<T: TileScript2D>(asset: &ScriptedTileAsset2D) -> Result<&T> {
    let obj: &dyn Any = asset.0.script.as_ref();
    obj.downcast_ref()
        .ok_or_else(|| anyhow::anyhow!("Source tile script type mismatch"))
}
pub(super) fn prepare_script<T: TileScript2D + Clone>(
    source: &ScriptedTileAsset2D,
    instance: &mut ScriptedTileAsset2D,
) -> Result<()> {
    let mut next = typed::<T>(source)?.clone();
    let previous = typed::<T>(instance)?;
    for field in custom_rule_fields::<T>(true) {
        (field.copy)(previous, &mut next);
    }
    let tile = Tile2D {
        asset_id: Some(instance.id()),
        ..source.tile()
    };
    if let Some(loaded) = Arc::get_mut(&mut instance.0) {
        loaded.tile = tile;
        loaded.script = Box::new(next);
    } else {
        // Existing snapshots keep their old data until the edited asset is rebound.
        *instance = ScriptedTileAsset2D::load(tile, next)?;
    }
    Ok(())
}

impl RuleOverrideTile2D {
    pub fn instance_script<T: TileScript2D>(&self) -> Option<&T> {
        let obj: &dyn Any = self.script()?;
        obj.downcast_ref()
    }
    /// Update from an edited source without changing the instance's asset ID.
    pub fn prepare_from_script(&mut self, edited: &ScriptedTileAsset2D) -> Result<()> {
        let Some(RuleInstance::Script {
            source,
            prepare,
            instance,
        }) = &mut self.instance
        else {
            bail!("Expected a scripted rule")
        };
        prepare(edited, instance)?;
        *source = Some(edited.clone());
        self.reset_applied();
        Ok(())
    }
    pub fn prepare_from_rule(&mut self, edited: Tile2D) -> Result<()> {
        ensure!(
            edited.valid() && edited.rule.is_some(),
            "Expected a rule tile"
        );
        let Some(RuleInstance::Builtin {
            source,
            instance,
            attached,
        }) = &mut self.instance
        else {
            bail!("Expected a built-in rule")
        };
        *instance = Tile2D {
            asset_id: instance.asset_id,
            ..edited
        };
        *source = edited;
        *attached = true;
        self.reset_applied();
        Ok(())
    }
    fn reset_applied(&self) {
        self.sprites.write().unwrap().applied.clear();
        self.prefabs.write().unwrap().applied.clear();
    }
    /// Return false for a detached source, retaining its last usable instance.
    pub fn prepare_override(&mut self) -> Result<bool> {
        match &self.instance {
            Some(RuleInstance::Script {
                source: Some(asset),
                ..
            }) => self.prepare_from_script(&asset.clone())?,
            Some(RuleInstance::Builtin {
                source,
                attached: true,
                ..
            }) => self.prepare_from_rule(*source)?,
            _ => return Ok(false),
        }
        Ok(true)
    }
    pub fn override_tile(&mut self) -> Result<bool> {
        if !self.prepare_override()? {
            return Ok(false);
        }
        self.commit_sprite_overrides();
        self.commit_prefab_overrides();
        Ok(true)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Clone)]
    struct Rule {
        values: Vec<u32>,
        internal: u32,
        locked: u32,
        hidden: u32,
    }
    impl TileScript2D for Rule {
        fn rule_fields() -> &'static [RuleField2D<Self>] {
            static FIELDS: [RuleField2D<Rule>; 6] = [
                RuleField2D::<Rule>::new("values", |a, b| b.values.clone_from(&a.values)),
                RuleField2D {
                    public: false,
                    serialized: true,
                    ..RuleField2D::<Rule>::new("internal", |a, b| b.internal = a.internal)
                },
                RuleField2D {
                    dont_override: true,
                    ..RuleField2D::<Rule>::new("locked", |a, b| b.locked = a.locked)
                },
                RuleField2D {
                    hidden: true,
                    ..RuleField2D::<Rule>::new("hidden", |a, b| b.hidden = a.hidden)
                },
                RuleField2D {
                    public: false,
                    ..RuleField2D::<Rule>::new("private", |_, _| {})
                },
                RuleField2D::new("m_DefaultSprite", |_, _| {}),
            ];
            &FIELDS
        }
    }
    #[test]
    fn metadata_filters_fields_and_preserves_instance_collections() -> Result<()> {
        let names = |flag| {
            custom_rule_fields::<Rule>(flag)
                .map(|f| f.name)
                .collect::<Vec<_>>()
        };
        assert_eq!(names(false), ["values", "internal", "locked"]);
        assert_eq!(names(true), ["values", "internal"]);
        let make = |n| {
            ScriptedTileAsset2D::load(
                Tile2D {
                    rule: Some(n as u16),
                    ..Default::default()
                },
                Rule {
                    values: vec![n, n],
                    internal: n,
                    locked: n,
                    hidden: n,
                },
            )
        };
        let mut tile = RuleOverrideTile2D::from_script::<Rule>(&make(1)?)?;
        let id = tile.instance_tile().unwrap().asset_id;
        tile.prepare_from_script(&make(2)?)?;
        let script = tile.instance_script::<Rule>().unwrap();
        assert_eq!(script.values, [1, 1]);
        assert_eq!((script.internal, script.locked, script.hidden), (1, 2, 2));
        assert_eq!(tile.instance_tile().unwrap().asset_id, id);
        assert_eq!(tile.instance_tile().unwrap().rule, Some(2));
        let wrong = RuleOverrideTile2D::default().into_asset()?;
        assert!(tile.prepare_from_script(&wrong).is_err());
        assert_eq!(tile.source_tile().unwrap().rule, Some(2));
        assert!(tile.override_tile()?);
        tile.clear_source();
        assert!(!tile.override_tile()?);
        assert_eq!(tile.instance_tile().unwrap().asset_id, id);
        Ok(())
    }
    #[test]
    fn preparation_clears_applied_but_keeps_authored_pairs() -> Result<()> {
        let mut tile = RuleOverrideTile2D::from_rule(Tile2D {
            rule: Some(1),
            ..Default::default()
        })?;
        let id = tile.instance_tile().unwrap().asset_id;
        let from = Some("a.prefab".to_owned());
        let to = Some("b.prefab".to_owned());
        tile.apply_prefab_overrides(&[(from.clone(), to.clone())])?;
        tile.override_tile()?;
        assert_eq!(tile.instance_prefab(from.clone()), to);
        tile.prepare_from_rule(Tile2D {
            rule: Some(2),
            ..Default::default()
        })?;
        assert_eq!(tile.instance_tile().unwrap().asset_id, id);
        assert_eq!(tile.instance_prefab(from.clone()), from);
        tile.override_tile()?;
        assert_eq!(tile.instance_prefab(from), to);
        Ok(())
    }
}
