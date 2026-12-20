use crate::{
    assets::{valid_asset_path, SpriteImage},
    audio::AudioClip2D,
    object_components::ObjectComponent as C,
    project_data::{GameLanguage, LocalizationTables},
    scene::{Scene, SceneObject},
};
use std::path::Path;

pub(crate) fn translate(scene: &Scene, root: &Path) -> anyhow::Result<Option<Scene>> {
    if !scene.objects.iter().any(|object| {
        object
            .components
            .iter()
            .any(|component| component.kind().metadata().2 == "Localization")
    }) {
        return Ok(None);
    }
    let tables = LocalizationTables::load(root)?;
    let language = GameLanguage::load(root)?;
    let mut result = scene.clone();
    for (index, object) in result.objects.iter_mut().enumerate() {
        let locale = locale_for(scene, index).unwrap_or(&language.locale);
        for component in &scene.objects[index].components {
            let key = match component {
                C::LocalizeStringEvent(binding)
                | C::LocalizeStringListEvent(binding)
                | C::LocalizeSpriteEvent(binding)
                | C::LocalizeTextureEvent(binding)
                | C::LocalizeAudioClipEvent(binding)
                | C::LocalizedGameObjectEvent(binding) => &binding.key,
                _ => continue,
            };
            let Some(value) = tables.text(locale, key, &language.fallback) else {
                continue;
            };
            apply(object, component, root, value);
        }
    }
    Ok(Some(result))
}

fn locale_for(scene: &Scene, index: usize) -> Option<&str> {
    let mut ancestor = Some(index);
    while let Some(index) = ancestor {
        let object = scene.objects.get(index)?;
        for component in &object.components {
            if let C::GameObjectLocalizer(config) = component {
                if !config.locale.is_empty() {
                    return Some(&config.locale);
                }
            }
        }
        ancestor = object.parent;
    }
    None
}

fn apply(object: &mut SceneObject, source: &C, root: &Path, value: &str) {
    match source {
        C::LocalizeStringEvent(_) => {
            for entry in &mut object.components {
                if let C::TextMeshProUGUI(text) = entry {
                    text.text = value.to_owned();
                }
            }
        }
        C::LocalizeStringListEvent(_) => {
            for entry in &mut object.components {
                if let C::TMP_Dropdown(dropdown) = entry {
                    dropdown.replace_labels(value.split('\n').map(str::to_owned));
                }
            }
        }
        C::LocalizeSpriteEvent(_) if valid_asset_path(value) => {
            if let Ok(image) = SpriteImage::from_asset_path(root, &root.join(value)) {
                object.sprite_image = Some(image);
                object.sprite.uv = [0.0, 0.0, 1.0, 1.0];
            }
        }
        C::LocalizeTextureEvent(_) if valid_asset_path(value) => {
            for entry in &mut object.components {
                if let C::Image(image) | C::RawImage(image) = entry {
                    image.path = value.to_owned();
                }
            }
        }
        C::LocalizeAudioClipEvent(_) if valid_asset_path(value) => {
            if let Some(source) = &mut object.audio_source {
                if let Ok(clip) = AudioClip2D::from_asset_path(root, &root.join(value)) {
                    source.clip = Some(clip);
                }
            }
        }
        C::LocalizedGameObjectEvent(_) => {
            if let Ok(active) = value.trim().parse::<bool>() {
                object.active = active;
            }
        }
        _ => {}
    }
}
