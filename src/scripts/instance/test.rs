use crate::app::scene::SceneApi;
use crate::app::shader_modules::InstanceData;
use crate::app::ui::ControlUi;
use crate::scripts::{InstanceScript, convert_args};
use egui::Ui;
use glam::{Mat4, Vec3};
use serde::Deserialize;

#[derive(Deserialize, Default)]
pub struct Args {}

pub struct Test {
    args: Args
}

impl Test {
    pub fn new(args: serde_json::Value) -> Self {
        Test {
            args: convert_args(args)
        }
    }
}

impl InstanceScript for Test {

    fn max_number_of_instances(&self) -> u32 { 10 }

    fn get_instances(&mut self) -> Vec<InstanceData> {
        let mut instances = Vec::new();
        for i in 0..10 {
            instances.push(InstanceData::new(Mat4::from_translation(Vec3::new(-2.0 * i as f32, 0.0, 0.0))));
        }
        instances
    }
}

impl ControlUi for Test {
    fn control_ui(&mut self, ui: &mut Ui, scene_api: &mut SceneApi) {
        ui.label("-");
    }
}
