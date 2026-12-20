use super::*;

/// Each inner list supplies alternate bindings for a single required modifier.
/// Ordered chords gate buttons. For analog input leave ordered_button false.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ModifierComposite2D {
    pub id: InputGuid,
    pub action: InputGuid,
    pub modifiers: Vec<Vec<InputGuid>>,
    pub binding: Vec<InputGuid>,
    #[serde(default)]
    pub ordered_button: bool,
}
#[derive(Clone, Copy, Default)]
pub(crate) struct ChordState {
    pub(super) primary: Option<InputGuid>,
    down: bool,
    accepted: bool,
}
pub(super) struct Chord<'a> {
    pub name: &'a str,
    config: &'a ModifierComposite2D,
    held: [bool; 2],
    primary: Option<BindingSample>,
}
impl<'a> Chord<'a> {
    pub fn new(name: &'a str, config: &'a ModifierComposite2D) -> Self {
        Self {
            name,
            config,
            held: [false; 2],
            primary: None,
        }
    }
    pub fn accept(&mut self, id: InputGuid, sample: BindingSample, press: f32) -> bool {
        for (i, group) in self.config.modifiers.iter().take(2).enumerate() {
            if group.contains(&id) {
                self.held[i] |=
                    sample.value.magnitude() >= sample.control_threshold.unwrap_or(press);
                return true;
            }
        }
        if !self.config.binding.contains(&id) {
            return false;
        }
        if self
            .primary.as_ref()
            .map_or(true, |prev| prev.magnitude() < sample.magnitude())
        {
            self.primary = Some(sample);
        }
        true
    }
    pub fn sample(
        &self,
        press: f32,
        states: &mut BTreeMap<InputGuid, ChordState>,
    ) -> BindingSample {
        let mut sample = self.primary.clone().unwrap_or(BindingSample {
            actuation: None,
            key: (ActionControlId::Composite(self.config.id), None),
            value: ActionValue2D::Scalar(0.),
            press,
            explicit: false,
            control_threshold: None,
        });
        let ready = match self.config.modifiers.len() {
            1 => self.held[0],
            2 => self.held[0] && self.held[1],
            _ => false,
        };
        let state = states.entry(self.config.id).or_default();
        let down = sample.magnitude() >= sample.control_threshold.unwrap_or(press);
        // Controls newly down in the same input sample have equal time stamps.
        let allowed =
            ready && (!self.config.ordered_button || (down && (!state.down || state.accepted)));
        *state = ChordState {
            primary: match sample.key.0 {
                ActionControlId::Binding(id) | ActionControlId::Resolved(id,_) => Some(id),
                _ => None,
            },
            down,
            accepted: allowed,
        };
        if !allowed {
            sample.value = sample.value.zero();
            sample.actuation = None;
        }
        sample.key = (ActionControlId::Composite(self.config.id), None);
        sample.press = press;
        sample.explicit = false;
        sample.control_threshold = None;
        sample
    }
}
