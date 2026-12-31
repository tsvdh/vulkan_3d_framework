use glam::Mat4;
use vulkano::buffer::BufferContents;
use vulkano::pipeline::graphics::vertex_input::Vertex;

pub mod vs_mod_shadow {
    vulkano_shaders::shader! {
        ty: "vertex",
        path: "shaders/shadow.vert",
        custom_derives: [Default, Copy, Clone],
        define: [("edit_id", "99679x3a-76x1-4x93-b6x3-2xcx67x7xaba")]
    }
}

pub mod fs_mod_shadow {
    vulkano_shaders::shader! {
        ty: "fragment",
        path: "shaders/shadow.frag",
        define: [("edit_id", "x45x777x-x8c5-48xd-b563-bbb")]
    }
}

pub mod vs_mod_render {
    vulkano_shaders::shader! {
        ty: "vertex",
        path: "shaders/render.vert",
        custom_derives: [Default, Copy, Clone],
        define: [("edit_id", "x89b5x5d-x217-4bx2-9283-7x69623x7ac")]
    }
}

pub mod fs_mod_render {
    use crate::app::ui::{vec3_drag_values_int_range, ControlUi, DragValuesType};
    use egui::{DragValue, Ui};
    use serde::Deserialize;
    use crate::app::scene::SceneApi;

    vulkano_shaders::shader! {
        ty: "fragment",
        path: "shaders/render.frag",
        custom_derives: [Default, Copy, Clone, Deserialize],
        define: [("edit_id", "b9335xdc-d897-46x3-aa56-1xc1b4475c21")]
    }

    impl ControlUi for PhongComponent {
        fn control_ui(&mut self, ui: &mut Ui, _scene_api: &mut SceneApi) {
            ui.horizontal(|ui| {
                vec3_drag_values_int_range(ui, &mut self.color, DragValuesType::RGB, 1.0, 0, 255);
                ui.add_space(10.0);
                ui.label("coef.: ");
                ui.add(DragValue::new(&mut self.coefficient).speed(0.01).range(0..=1));
            });
        }
    }
    impl ControlUi for PhongMaterial {
        fn control_ui(&mut self, ui: &mut Ui, scene_api: &mut SceneApi) {
            ui.label("Ambient");
            self.ambient.control_ui(ui,scene_api);
            ui.add_space(8.0);
            ui.label("Diffuse");
            self.diffuse.control_ui(ui, scene_api);
            ui.add_space(8.0);
            ui.label("Specular");
            self.specular.control_ui(ui, scene_api);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label("Shininess: ");
                ui.add(DragValue::new(&mut self.shininess).speed(0.1).range(0..=1024));
            });
        }
    }
}

#[derive(BufferContents, Vertex, Clone)]
#[repr(C)]
pub struct InstanceData {
    #[format(R32G32B32A32_SFLOAT)]
    pub instance_model: [[f32; 4]; 4],
    #[format(R32G32B32A32_SFLOAT)]
    pub instance_model_inv_trans: [[f32; 4]; 4],
}

impl InstanceData {
    pub fn new(model: Mat4) -> InstanceData {
        InstanceData {
            instance_model: model.to_cols_array_2d(),
            instance_model_inv_trans: model.inverse().transpose().to_cols_array_2d()
        }
    }
}

impl Default for InstanceData {
    fn default() -> Self {
        InstanceData::new(Mat4::IDENTITY)
    }
}
