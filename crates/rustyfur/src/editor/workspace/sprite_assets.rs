use super::*;
use crate::{
    assets::{Assets, SpriteImage},
    scene::ObjectKind,
};
use anyhow::{ensure, Context};

pub(super) struct SpriteImageDrag(pub PathBuf);

pub(super) fn is_png(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
}

impl Editor {
    pub(super) fn move_sprite_to_folder(&mut self, source: &Path, folder: &Path) -> Result<bool> {
        let target = folder.join(source.file_name().context("Missing sprite filename")?);
        if source == target {
            return Ok(false);
        }
        self.move_project_sprite(source, &target)?;
        self.workspace.refresh_assets(folder)?;
        self.workspace.reveal_asset = Some(target);
        self.workspace.selected_asset = None;
        self.workspace.thumbnail = None;
        Ok(false)
    }

    pub(super) fn move_project_sprite(&mut self, source: &Path, target: &Path) -> Result<()> {
        ensure!(!self.workspace.playing, "Stop Play Mode to move a sprite");
        ensure!(
            is_png(source) && is_png(target),
            "Keep the .png extension for sprite images"
        );
        let root = self.workspace.commands.asset_root();
        let base = root.canonicalize()?;
        let source_info = std::fs::symlink_metadata(source)?;
        let source_path = source.canonicalize()?;
        ensure!(
            source_info.is_file()
                && !source_info.file_type().is_symlink()
                && source_path.starts_with(&base)
                && target
                    .parent()
                    .context("Missing sprite folder")?
                    .canonicalize()?
                    .starts_with(&base),
            "Move sprite files within Assets"
        );
        let project_atlas = root.join("atlas.png").canonicalize().ok();
        ensure!(
            project_atlas.as_ref() != Some(&source_path),
            "The project atlas is in use"
        );
        crate::assets::move_sprite_file(source, target, Some(root))?;
        self.workspace.reload_sprite_images = true;
        Ok(())
    }

    pub(super) fn place_sprite_image(&mut self, path: &Path, position: Vec2) -> Result<bool> {
        ensure!(!self.workspace.playing, "Stop Play Mode to create a sprite");
        let root = self.workspace.asset_root(self.document.path());
        let (image, texture) = self.texture_assets.register_sprite(root, path)?;
        let name = path
            .file_stem()
            .and_then(|name| name.to_str())
            .context("Invalid sprite filename")?;
        let mut object = self.new_scene_object(ObjectKind::Sprite, name);
        object.name = name.to_owned();
        object.transform.position = position.extend(0.0);
        let size = Vec2::new(texture.width as f32, texture.height as f32);
        object.sprite.size = size / size.max_element() * 1.5;
        object.sprite.tint = [1.0; 4];
        object.sprite.uv = [0.0, 0.0, 1.0, 1.0];
        object.sprite_image = Some(image);
        let mut next = self.document.scene.clone();
        let index = next.objects.len();
        next.objects.push(object);
        let changed = self.document.edit(next)?;
        self.select_only(Some(index));
        self.workspace.selected_asset = None;
        self.workspace.thumbnail = None;
        self.show_panel(Panel::Inspector);
        Ok(changed)
    }

    pub(super) fn sprite_image_field(&mut self, ui: &mut egui::Ui, object: &mut SceneObject) {
        let root = self.workspace.asset_root(self.document.path());
        let mut choice = None;
        let current = object.sprite_image.as_ref().and_then(|image| {
            let path = self.texture_assets.resolve_sprite_path(root, image).ok()?;
            let root = root.canonicalize().ok()?;
            SpriteImage::from_asset_path(&root, &path).ok()
        });
        let caption = current
            .as_ref()
            .or(object.sprite_image.as_ref())
            .map_or("Project atlas", SpriteImage::as_str);
        let combo = egui::ComboBox::from_id_salt("sprite_image")
            .selected_text(caption)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(object.sprite_image.is_none(), "Project atlas")
                    .clicked()
                {
                    choice = Some(None);
                }
                for file in self
                    .workspace
                    .tree
                    .values()
                    .flatten()
                    .filter(|file| !file.directory && is_png(&file.path))
                {
                    if let Ok(image) = Assets::read_sprite_reference(root, &file.path) {
                        if ui
                            .selectable_label(caption == image.as_str(), image.as_str())
                            .clicked()
                        {
                            choice = Some(Some(image));
                        }
                    }
                }
            });
        let response = combo
            .response
            .on_hover_text("Choose a PNG or drop one here from Project");
        if !self.workspace.playing {
            if let Some(drag) = response.dnd_release_payload::<SpriteImageDrag>() {
                match Assets::read_sprite_reference(root, &drag.0) {
                    Ok(image) => choice = Some(Some(image)),
                    Err(error) => self.report(Err(error), ""),
                }
            }
            if let Some(image) = &object.sprite_image {
                if ui.button("Generate collider from sprite").clicked() {
                    let root = self.workspace.asset_root(self.document.path());
                    let result=self.texture_assets.collider_from_sprite(root,image,object.sprite,0).and_then(|shape|{
                        anyhow::ensure!((1..=64).contains(&shape.polygons.len()),"The generated collider needs 1 to 64 polygons; this sprite produced {}",shape.polygons.len());
                        use crate::object_components::{ObjectComponent,CustomCollider2D};
                        let new=ObjectComponent::CustomCollider2D(CustomCollider2D{polygons:shape.polygons});
                        if let Some(existing)=object.components.iter_mut().find(|c|matches!(c,ObjectComponent::CustomCollider2D(_))){*existing=new;}else{object.components.push(new);}
                        Ok(())
                    });
                    if let Err(error) = result {
                        self.report(Err(error), "");
                    }
                }
            }
            if let Some(choice) = choice {
                if object.sprite_image != choice {
                    let result = self.set_sprite_image(object, choice);
                    if let Err(error) = result {
                        self.report(Err(error), "");
                    }
                }
            }
        }
    }

    fn set_sprite_image(
        &mut self,
        object: &mut SceneObject,
        image: Option<SpriteImage>,
    ) -> Result<()> {
        if let Some(image) = image {
            let root = self.workspace.asset_root(self.document.path());
            let path = self.texture_assets.resolve_sprite_path(root, &image)?;
            let previous = object
                .sprite_image
                .as_ref()
                .and_then(|old| self.texture_assets.resolve_sprite_path(root, old).ok());
            let (tracked, _) = self.texture_assets.register_sprite(root, &path)?;
            if previous.as_ref() != Some(&path) {
                object.sprite.uv = [0.0, 0.0, 1.0, 1.0];
            }
            object.sprite_image = Some(tracked);
        } else {
            object.sprite.uv = [0.75, 0.25, 0.75, 0.25];
            object.sprite_image = None;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::SpriteTexture;

    #[test]
    fn png_assets_survive_scene_and_prefab_roundtrip_and_share_decoded_images() -> Result<()> {
        let project = tempfile::tempdir()?;
        let assets = project.path().join("assets");
        let art = assets.join("Sprites");
        std::fs::create_dir_all(&art)?;
        let red = art.join("Red.png");
        let green = art.join("Green.png");
        image::RgbaImage::from_pixel(4, 2, image::Rgba([255, 0, 0, 255])).save(&red)?;
        image::RgbaImage::from_pixel(2, 4, image::Rgba([0, 255, 0, 255])).save(&green)?;
        let path = assets.join("main.ron");
        let mut editor = Editor::new(Scene { objects: vec![] }, &path);
        editor.prepare_workspace();
        assert!(editor.place_sprite_image(&red, Vec2::new(-2.0, 0.0))?);
        assert!(editor.place_sprite_image(&green, Vec2::new(2.0, 0.0))?);
        editor.add_rectangle();
        editor.document.save()?;

        let scene = Scene::load(&path)?;
        assert_eq!(
            scene.objects[0].sprite_image.as_ref().unwrap().as_str(),
            "Sprites/Red.png"
        );
        assert_eq!(scene.objects[0].sprite.size, Vec2::new(1.5, 0.75));
        assert_eq!(scene.objects[1].sprite.size, Vec2::new(0.75, 1.5));
        let prefab = crate::prefab::PrefabAsset::capture(&scene, 0)?;
        let prefab_path = assets.join("Red.prefab");
        prefab.save_new(&prefab_path)?;
        let mut scene = scene;
        let clone = scene
            .append_scene(crate::prefab::PrefabAsset::load(prefab_path)?.instantiate_at(Vec2::Y));

        let mut world = hecs::World::new();
        let mut cache = crate::assets::Assets::default();
        let (entities, errors) = scene.spawn_with_textures(&mut world, &assets, &mut cache);
        assert!(errors.is_empty());
        let image = |i: usize| match &*world.get::<&SpriteTexture>(entities[i]).unwrap() {
            texture if texture.image_arc().is_some() => texture.image_arc().unwrap().clone(),
            _ => panic!("Expected a decoded image"),
        };
        assert_eq!(&image(0).rgba[..4], &[255, 0, 0, 255]);
        assert_eq!(&image(1).rgba[..4], &[0, 255, 0, 255]);
        assert!(std::sync::Arc::ptr_eq(&image(0), &image(clone)));
        assert!(world.get::<&SpriteTexture>(entities[2]).is_err());

        std::fs::remove_file(&red)?;
        let (entities, errors) = scene.spawn_with_textures(&mut world, &assets, &mut cache);
        assert_eq!(errors.len(), 1);
        assert!(matches!(
            &*world.get::<&SpriteTexture>(entities[0]).unwrap(),
            SpriteTexture::Missing
        ));
        assert!(matches!(
            &*world.get::<&SpriteTexture>(entities[1]).unwrap(),
            SpriteTexture::Image(_)
        ));
        Ok(())
    }

    #[test]
    fn invalid_texture_assignment_preserves_the_original_sprite() -> Result<()> {
        let project = tempfile::tempdir()?;
        let assets = project.path().join("assets");
        std::fs::create_dir(&assets)?;
        let corrupt = assets.join("Bad.png");
        std::fs::write(&corrupt, b"not a png")?;
        let mut editor = Editor::new(Scene { objects: vec![] }, assets.join("main.ron"));
        editor.add_rectangle();
        let mut draft = editor.document.scene.objects[0].clone();
        let before = draft.clone();
        let image = SpriteImage::from_asset_path(&assets, &corrupt)?;
        assert!(editor.set_sprite_image(&mut draft, Some(image)).is_err());
        assert_eq!(draft, before);
        let escaped: SpriteImage = ron::from_str(r#""../outside.png""#)?;
        assert!(escaped.validate().is_err());
        assert!(
            SpriteImage::from_asset_path(&assets, &project.path().join("Outside.png")).is_err()
        );
        Ok(())
    }
}
