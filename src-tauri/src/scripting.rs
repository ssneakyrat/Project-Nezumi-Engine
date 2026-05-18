use rhai::{Engine, Scope, AST};
use crate::ecs::{Entity, Transform, PointLight};

pub fn create_script_engine() -> Engine {
    let mut engine = Engine::new();

    // Register Transform type and its getters/setters
    engine.register_type_with_name::<Transform>("Transform")
        .register_get_set("pos_x", |tf: &mut Transform| tf.pos[0] as rhai::FLOAT, |tf: &mut Transform, val: rhai::FLOAT| tf.pos[0] = val as f32)
        .register_get_set("pos_y", |tf: &mut Transform| tf.pos[1] as rhai::FLOAT, |tf: &mut Transform, val: rhai::FLOAT| tf.pos[1] = val as f32)
        .register_get_set("pos_z", |tf: &mut Transform| tf.pos[2] as rhai::FLOAT, |tf: &mut Transform, val: rhai::FLOAT| tf.pos[2] = val as f32)
        .register_get_set("rot_x", |tf: &mut Transform| tf.rot[0] as rhai::FLOAT, |tf: &mut Transform, val: rhai::FLOAT| tf.rot[0] = val as f32)
        .register_get_set("rot_y", |tf: &mut Transform| tf.rot[1] as rhai::FLOAT, |tf: &mut Transform, val: rhai::FLOAT| tf.rot[1] = val as f32)
        .register_get_set("rot_z", |tf: &mut Transform| tf.rot[2] as rhai::FLOAT, |tf: &mut Transform, val: rhai::FLOAT| tf.rot[2] = val as f32)
        .register_get_set("scale_x", |tf: &mut Transform| tf.scale[0] as rhai::FLOAT, |tf: &mut Transform, val: rhai::FLOAT| tf.scale[0] = val as f32)
        .register_get_set("scale_y", |tf: &mut Transform| tf.scale[1] as rhai::FLOAT, |tf: &mut Transform, val: rhai::FLOAT| tf.scale[1] = val as f32)
        .register_get_set("scale_z", |tf: &mut Transform| tf.scale[2] as rhai::FLOAT, |tf: &mut Transform, val: rhai::FLOAT| tf.scale[2] = val as f32);

    // Register PointLight type and its getters/setters
    engine.register_type_with_name::<PointLight>("PointLight")
        .register_get_set("intensity", |pl: &mut PointLight| pl.intensity as rhai::FLOAT, |pl: &mut PointLight, val: rhai::FLOAT| pl.intensity = val as f32)
        .register_get_set("orbit_speed", |pl: &mut PointLight| pl.orbit_speed as rhai::FLOAT, |pl: &mut PointLight, val: rhai::FLOAT| pl.orbit_speed = val as f32)
        .register_get_set("is_orbiting", |pl: &mut PointLight| pl.is_orbiting, |pl: &mut PointLight, val: bool| pl.is_orbiting = val);

    engine
}

pub fn compile_script(engine: &Engine, source: &str) -> Result<AST, String> {
    engine.compile(source).map_err(|e| e.to_string())
}

pub fn run_entity_script(
    engine: &Engine,
    ast: &AST,
    entity: &mut Entity,
    dt: f32,
    total_time: f32,
) {
    let mut scope = Scope::new();
    scope.push("dt", dt as rhai::FLOAT);
    scope.push("total_time", total_time as rhai::FLOAT);

    if let Some(tf) = &entity.transform {
        scope.push("transform", tf.clone());
    }
    if let Some(pl) = &entity.point_light {
        scope.push("point_light", pl.clone());
    }

    match engine.run_ast_with_scope(&mut scope, ast) {
        Ok(_) => {
            if let Some(tf) = scope.get_value::<Transform>("transform") {
                entity.transform = Some(tf);
            }
            if let Some(pl) = scope.get_value::<PointLight>("point_light") {
                entity.point_light = Some(pl);
            }
        }
        Err(e) => {
            eprintln!("Rhai runtime error for entity '{}': {}", entity.name, e);
        }
    }
}
