use egui::Ui;
use glam::{Mat4, Vec3};
use serde::Deserialize;
use crate::app::AppApi;
use crate::app::scene::{SceneApi, SceneObject};
use crate::app::shader_modules::InstanceData;
use crate::app::ui::ControlUi;
use crate::app::util::GlobalTransformData;
use crate::scripts::{convert_args, Script};

#[derive(Deserialize, Default)]
struct Args {

}

pub struct InstanceTest {
    args: Args,
}

impl InstanceTest {
    pub fn new(args: serde_json::Value) -> Self {
        InstanceTest {
            args: convert_args(args),
        }
    }
}

impl Script for InstanceTest {

    fn frame_update(&mut self, cur_object: &mut SceneObject, global_transform_data: &GlobalTransformData, app_api: &mut AppApi) {

    }

    fn max_number_of_instances(&self) -> u32 { 10 }

    fn get_instances(&mut self) -> Vec<InstanceData> {
        let mut instances = Vec::new();
        for i in 0..10 {
            instances.push(InstanceData::new(Mat4::from_translation(Vec3::new(-2.0 * i as f32, 0.0, 0.0))));
        }
        instances
    }
}

impl ControlUi for InstanceTest {
    fn control_ui(&mut self, ui: &mut Ui, scene_api: &mut SceneApi) {

    }
}