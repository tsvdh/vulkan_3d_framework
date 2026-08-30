use std::thread;
use std::time::Duration;
use egui::{ProgressBar, Ui};
use glam::{Mat4, Vec3};
use crate::app::AppApi;
use crate::scripts::{convert_args, Script};
use log::info;
use serde::Deserialize;
use crate::app::scene::{SceneApi, SceneObject};
use crate::app::shader_modules::InstanceData;
use crate::app::timing::TaskStatus;
use crate::app::ui::ControlUi;
use crate::app::util::GlobalTransformData;

#[derive(Deserialize, Default)]
struct Args {
    message: String,
}

pub struct Test {
    args: Args,
    counter: u32,
    progress: f32,
}

impl Test {
    pub fn new(args: serde_json::Value) -> Self {
        let test = Test {
            args: convert_args(args),
            counter: 0,
            progress: 0.0,
        };

        info!("Hello from script!");
        info!("Your message is: '{}'", test.args.message);

        test
    }
}

impl Script for Test {

    fn frame_update(&mut self, cur_object: &mut SceneObject, global_transform_data: &GlobalTransformData, app_api: &mut AppApi) {
        match app_api.timing_api.get_task_status("test1")
        {
            TaskStatus::Inactive => {
                let counter = self.counter;

                app_api.timing_api.submit_task("test1", move || {
                    thread::sleep(Duration::from_secs((counter + 1) as u64));
                    Box::new(counter + 1 )
                });
            }
            TaskStatus::Done(result, duration) => {
                self.counter = *result.downcast::<u32>().unwrap();
                info!("{}, took {}ms", self.counter, duration.as_millis());
            }
            _ => {}
        }

        match app_api.timing_api.get_task_status("test2") {
            TaskStatus::Inactive => {

                app_api.timing_api.submit_progress_task("test2", 100, |progress| {
                    for _ in 0..100 {
                        thread::sleep(Duration::from_millis(100));
                        progress.increment_work_done();
                    }
                    Box::new(())
                });
            }
            TaskStatus::Pending(progress) => {
                self.progress = progress.get_progress().2;
            }
            TaskStatus::Done(result, duration) => {}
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
        ui.add(ProgressBar::new(self.progress)
            .show_percentage());
    }
}