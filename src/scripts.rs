pub mod camera_control;
pub mod rotate;
pub mod instance_test;
pub mod async_test;

use crate::app::AppApi;
use crate::app::scene::{SceneObject};
use crate::app::shader_modules::InstanceData;
use crate::app::ui::ControlUi;
use crate::app::util::GlobalTransformData;
use serde::de::DeserializeOwned;

include!(concat!(env!("OUT_DIR"), "/get_script.rs"));


pub trait Script : ControlUi {

    fn frame_update(&mut self, cur_object: &mut SceneObject, global_transform_data: &GlobalTransformData, app_api: &mut AppApi);

    fn max_number_of_instances(&self) -> u32 {
        1
    }

    fn get_instances(&mut self) -> Vec<InstanceData> {
        vec![InstanceData::default()]
    }
}

fn convert_args<T>(args: serde_json::Value) -> T
where T: DeserializeOwned + Default
{
    if args == serde_json::Value::Null {
        return T::default()
    }
    serde_json::from_value(args).expect("Incorrect arguments for script")
}
