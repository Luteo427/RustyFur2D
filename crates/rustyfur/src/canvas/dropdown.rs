use super::{CanvasImage2D, UiDropdown2D};

impl UiDropdown2D {
    pub fn add_options(
        &mut self,
        options: impl IntoIterator<Item = (String, Option<CanvasImage2D>)>,
    ) {
        for (text, image) in options {
            if let Some(image) = image {
                self.images.insert(self.options.len(), image);
            }
            self.options.push(text);
        }
    }
    pub fn add_labels(&mut self, labels: impl IntoIterator<Item = String>) {
        self.options.extend(labels);
    }
    pub fn add_images(&mut self, images: impl IntoIterator<Item = CanvasImage2D>) {
        self.add_options(images.into_iter().map(|image| (String::new(), Some(image))));
    }
    pub fn replace_labels(&mut self, labels: impl IntoIterator<Item = String>) {
        self.options.clear();
        self.options.extend(labels);
        self.images.retain(|i, _| *i < self.options.len());
    }
    pub fn clear_options(&mut self) {
        self.options.clear();
        self.images.clear();
    }
    pub fn shown_option(&self, selected: usize) -> Option<(&str, Option<&CanvasImage2D>)> {
        let i = selected.min(self.options.len().checked_sub(1)?);
        Some((self.options[i].as_str(), self.images.get(&i)))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_authored_options_and_mixed_textures_survive_roundtrip_and_clear() {
        let mut menu: UiDropdown2D = ron::from_str("(options:[\"A\"])").unwrap();
        menu.add_images([CanvasImage2D {
            path: "menu.png".into(),
            ..Default::default()
        }]);
        menu.add_options([("B".into(), None)]);
        assert_eq!(menu.shown_option(1).unwrap().1.unwrap().path, "menu.png");
        menu.replace_labels(["А".into(), "Б".into()]);
        let mut restored: UiDropdown2D = ron::from_str(&ron::to_string(&menu).unwrap()).unwrap();
        assert_eq!(restored, menu);
        assert_eq!(restored.shown_option(99).unwrap().0, "Б");
        restored.clear_options();
        assert_eq!(restored.shown_option(0), None);
    }
}
