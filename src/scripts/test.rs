use egui::Ui;
use glam::{Mat4, Vec3};
use crate::app::AppApi;
use crate::scripts::{convert_args, Script};
use log::info;
use serde::Deserialize;
use crate::app::scene::{SceneApi, SceneObject};
use crate::app::shader_modules::InstanceData;
use crate::app::ui::ControlUi;
use crate::app::util::GlobalTransformData;

#[derive(Deserialize, Default)]
struct Args {
    message: String,
}

pub struct Test {
    args: Args,
    said_hello: bool,
}

impl Test {
    pub fn new(args: serde_json::Value) -> Self {
        Test {
            args: convert_args(args),
            said_hello: false,
        }
    }
}

impl Script for Test {

    fn frame_update(&mut self, cur_object: &mut SceneObject, global_transform_data: &GlobalTransformData, app_api: &mut AppApi) {
        if !self.said_hello {
            self.said_hello = true;
            info!("Hello from script!");
            info!("Your message is: '{}'", self.args.message);
        }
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

impl ControlUi for Test {
    fn control_ui(&mut self, ui: &mut Ui, scene_api: &mut SceneApi) {
        ui.label("-");
    }
}