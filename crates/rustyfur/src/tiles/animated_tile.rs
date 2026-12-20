use super::{
    neighborhood::RuleSprite2D,
    rule_animation::sample_speed,
    script::{TileAnimationQuery2D, TileScript2D, TileVisualData2D},
    RuleAnimationData2D, TileAnimationFlags, TileColliderType2D, TileSpriteBinding2D, Tilemap2D,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AnimatedTile2D {
    pub frames: Option<Vec<Option<RuleSprite2D>>>,
    pub min_speed: f32,
    pub max_speed: f32,
    pub start_time: f32,
    pub start_frame: i32,
    pub collider: TileColliderType2D,
    pub flags: TileAnimationFlags,
}
impl Default for AnimatedTile2D {
    fn default() -> Self {
        Self {
            frames: None,
            min_speed: 1.,
            max_speed: 1.,
            start_time: 0.,
            start_frame: 0,
            collider: TileColliderType2D::None,
            flags: TileAnimationFlags::NONE,
        }
    }
}
impl TileScript2D for AnimatedTile2D {
    fn get_tile_data(&self, _: &Tilemap2D, _: [i32; 2], data: &mut TileVisualData2D) {
        data.tint = [1.; 4];
        data.transform = glam::Mat4::IDENTITY;
        if let Some(last) = self.frames.as_ref().and_then(|frames| frames.last()) {
            data.collider = self.collider.collision().clone();
            data.sprite_binding = last.map_or(TileSpriteBinding2D::None, |s| s.binding);
            if let Some(sprite) = last {
                data.uv = sprite.uv;
            }
        }
    }
    fn animation_query(&self) -> Option<&dyn TileAnimationQuery2D> {
        Some(self)
    }
}
impl TileAnimationQuery2D for AnimatedTile2D {
    fn write_animation_data(
        &self,
        map: &Tilemap2D,
        _: [i32; 2],
        data: &mut RuleAnimationData2D,
    ) -> anyhow::Result<bool> {
        let frames = self
            .frames
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Missing AnimatedTile sprite array"))?;
        if frames.is_empty() {
            return Ok(false);
        }
        data.start_time = if self.start_frame > 0
            && self.start_frame as usize <= frames.len()
            && map.animation_frame_rate > 0.
        {
            (self.start_frame - 1) as f32 / map.animation_frame_rate
        } else {
            self.start_time
        };
        data.frames = Some(frames.clone());
        data.speed = sample_speed(self.min_speed, self.max_speed);
        data.flags = self.flags;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tiles::{Tile2D, TileCollision2D, TileFlags2D};

    #[test]
    fn native_animated_tile_queries_preserve_outputs_and_resolve_start_frame() -> anyhow::Result<()>
    {
        let sprite = RuleSprite2D {
            binding: TileSpriteBinding2D::Asset([1; 16]),
            uv: [0., 0., 1., 1.],
        };
        let mut map = Tilemap2D::default();
        let mut tile = AnimatedTile2D {
            min_speed: -2.,
            max_speed: -2.,
            start_time: 7.,
            flags: TileAnimationFlags::LOOP_ONCE,
            collider: TileColliderType2D::Grid,
            ..Default::default()
        };
        let mut rows = vec![];
        for (i, frame) in [0, 0, -1, 0, 1, 3, 4, 3].into_iter().enumerate() {
            map.animation_frame_rate = if i == 7 { 0. } else { 4. };
            tile.start_frame = frame;
            tile.frames = match i {
                0 => None,
                1 => Some(vec![]),
                7 => Some(vec![Some(sprite), None, None]),
                _ => Some(vec![Some(sprite), None, Some(sprite)]),
            };
            let mut data = RuleAnimationData2D {
                speed: 9.,
                start_time: 3.,
                ..Default::default()
            };
            let result = match tile.query_animation_data(&map, [0, 0], &mut data) {
                Ok(true) => "True",
                Ok(false) => "False",
                Err(_) => "NullReferenceException",
            };
            let mut visual = TileVisualData2D {
                prefab: Some("Keep.prefab".into()),
                flags: TileFlags2D {
                    lock_transform: true,
                    ..Default::default()
                },
                sprite_binding: sprite.binding,
                uv: sprite.uv,
                collider: TileCollision2D::SpriteAsset,
                transform: glam::Mat4::from_scale(glam::Vec3::splat(2.)),
                tint: [1., 0., 0., 1.],
            };
            tile.get_tile_data(&map, [0, 0], &mut visual);
            assert_eq!(visual.prefab.as_deref(), Some("Keep.prefab"));
            let frames = data
                .frames
                .as_ref()
                .map(|f| f.len().to_string())
                .unwrap_or_else(|| "unset".to_owned());
            let collider = match visual.collider {
                TileCollision2D::Grid => 2,
                TileCollision2D::SpriteAsset => 1,
                _ => 0,
            };
            let truth = |v: bool| if v { "True" } else { "False" };
            rows.push(format!("{result} frames={frames} speed={} start={} flags={} sprite={} collider={collider} identity={} white={} tileflags={}",
                data.speed,data.start_time,u8::from(data.flags.contains(TileAnimationFlags::LOOP_ONCE)),
                if visual.sprite_binding==sprite.binding {"A"} else {"null"},truth(visual.transform==glam::Mat4::IDENTITY),truth(visual.tint==[1.;4]),2*u8::from(visual.flags.lock_transform)));
        }
        assert_eq!(
            rows,
            include_str!("testdata/unity_animated_tile_data.txt")
                .lines()
                .collect::<Vec<_>>()
        );
        tile.frames = Some(vec![None, Some(sprite), Some(sprite)]);
        map.animation_frame_rate = 4.;
        let saved = ron::to_string(&tile)?;
        let restored: AnimatedTile2D = ron::from_str(&saved)?;
        let asset = crate::tiles::script::ScriptedTileAsset2D::load(Tile2D::default(), restored)?;
        map.bind_tile_script(&asset);
        map.set_tile([0, 0], Some(asset.tile()))?;
        assert_eq!(map.get_sprite(Default::default(), [0, 0]), Some(sprite));
        let clip = map.cell_animation([0, 0]).unwrap();
        assert_eq!(
            (clip.animation_phase(), clip.frames_per_second()),
            (0.5, -2.)
        );
        assert_eq!(clip.flags, TileAnimationFlags::LOOP_ONCE);
        Ok(())
    }
}
