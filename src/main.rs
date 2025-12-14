use rand::prelude::IndexedRandom;
use bevy::input::common_conditions::input_just_released;
use bevy::prelude::*;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::window::PrimaryWindow;
use bevy::window::WindowFocused;
use rand::SeedableRng;
use avian3d::prelude::*;
use std::env;

pub mod bil;
pub mod mark;
// pub mod styr;
//
fn main() {
    // env::set_var("RUST_BACKTRACE", "1");
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins,
        PhysicsPlugins::default(),
        bil::Bil,
        mark::Mark,
    )) ;
    app.add_systems(Startup, spawna_kamera);//(spawna_kamera, spawna_karta));
    // app.insert_resource(Time::<Fixed>::from_hz(30.0));
    // app.add_systems(FixedUpdate, (
    //     lägg_hastighet,
    //     lägg_gravitet.before(lägg_hastighet),
    //     studsa.after(lägg_hastighet),
    //     updatera_kraft_bar,
    // ));
    app.add_systems(Update, (
        spelare_kolla,
        spelare_gå.after(spelare_kolla),
        fokus_event,
        toggla_sno.run_if(input_just_released(KeyCode::CapsLock)),
    //    kom_boll,
    //    skjut_boll.before(kom_boll).before(fokus_event),
    ));
    app.add_observer(lägg_sno);
    // app.add_event::<BollKom>();
    // app.init_resource::<BollData>();
    // app.insert_resource(Kraft {
    //     laddar : false,
    //     nu : 0.0,
    // });
    app.run();
}

fn studsa(
    mut bollar : Query<(&Transform, &mut Hastighet)>,
) {
    for (plats, mut hastighet) in &mut bollar {
        if plats.translation.y < 0.0 && hastighet.y < 0.0 {
            hastighet.y *= -1.0;
        }
    }
}

const GRAVITET : Vec3 = Vec3::new(0.0, -9.8, 0.0);
fn lägg_gravitet(
    mut objekt : Query<&mut Hastighet>,
    tid : Res<Time>,
) {
    let g = GRAVITET * tid.delta_secs();
    for mut v in &mut objekt {
        **v += g;
    }
}

#[derive(Component)]
struct KraftBar {
    min : f32,
    max : f32,
}

const INTE_LADDAR : Color = Color::linear_rgb(0.2, 0.2, 0.2);
const MIN_FYLLD : f32 = 29.75 / 6.0;
const TOMT : f32 = 29.75 - MIN_FYLLD;

#[derive(Component, Deref, DerefMut)]
struct Hastighet(Vec3);

fn lägg_hastighet (
    mut objekt : Query<(&mut Transform, &Hastighet)>,
    tid : Res<Time>,
) {
    for (mut plats, hastighet) in &mut objekt {
        plats.translation += hastighet.0 * tid.delta_secs();
    }
}

#[derive(Resource)]
struct BollData {
    mesh : Handle<Mesh>,
    färger: Vec<Handle<StandardMaterial>>,
    slump : std::sync::Mutex<rand::rngs::StdRng>,
}


impl BollData {
    fn mesh(&self) -> Handle<Mesh> {
        self.mesh.clone()
    }
    fn färg(&self) -> Handle<StandardMaterial> {
        let mut slump = self.slump.lock().unwrap();
        self.färger.choose(&mut *slump).unwrap().clone()
    }
}

impl FromWorld for BollData {
    fn from_world(world: &mut World) -> Self {
        let mesh = world.resource_mut::<Assets<Mesh>>()
        .add(Sphere::new(1.));
        let mut färger = Vec::new();
        let slump = std::sync::Mutex::new(rand::rngs::StdRng::from_os_rng());
        let mut färg_röv = world
            .resource_mut::<Assets<StandardMaterial>>();
        for i in 0..36 {
            let färg = Color::hsl((i*10) as f32, 1., 0.5);
            färger.push(färg_röv.add(StandardMaterial {
                base_color : färg,
                ..Default::default() }));
        }
        BollData { mesh , färger , slump  }
    }
}

const SNABB : f32 = 50.;

#[derive(Event)]
struct BollKom {
    plats : Vec3,
    hastighet : Vec3,
    kraft : f32,
}
#[derive(Event, Deref)]
struct SnoEvent(bool);

#[derive(Component)]
struct Spelare;

#[derive(Resource)]
struct Kraft {
    laddar : bool,
    nu : f32,
}

fn skjut_boll(
    mus : Res<ButtonInput<MouseButton>>,
    spelare : Single<& Transform, With<Spelare>>,
    mut bur : EventWriter<BollKom>,
    fönster: Single<&Window, With<PrimaryWindow>>,
    mut kraft : ResMut<Kraft>,
    tid : Res<Time>,
) {
    if fönster.cursor_options.visible {
        return;
    }
    if kraft.laddar {
        if mus.just_released(MouseButton::Left) {
            bur.write(BollKom {
                plats : spelare.translation,
                hastighet : spelare.forward().as_vec3() * 15.0,
                kraft : kraft.nu,
            });
        }

        if mus.pressed(MouseButton::Left) {
            kraft.nu += tid.delta_secs();
            kraft.nu = kraft.nu.clamp(1.0, 6.0);
        } else {
            kraft.laddar = false;
        }

    }

    if mus.just_pressed(MouseButton::Left) {
        kraft.laddar = true;
        kraft.nu = 1.0;
    }

}

fn kom_boll(
    mut event : EventReader<BollKom>,
    mut kom : Commands,
    boll_data : Res<BollData>,
) {
    for spawna in event.read() {
        kom.spawn((
            Transform::from_translation(spawna.plats),
            Mesh3d(boll_data.mesh()),
            MeshMaterial3d(boll_data.färg()),
            Hastighet(spawna.hastighet * spawna.kraft * 10.0)
        ));
    }
}

fn spelare_gå(
    mut spelare : Single<&mut Transform, With<Spelare>>,
    knapp : Res<ButtonInput<KeyCode>>,
    tid : Res<Time>,
) {
    let mut delta = Vec3::ZERO;
    if knapp.pressed(KeyCode::KeyA) {
        delta.x -= 1.;
    }
    if knapp.pressed(KeyCode::KeyD) {
        delta.x += 1.;
    }
    if knapp.pressed(KeyCode::KeyW) {
        delta.z += 1.;
    }
    if knapp.pressed(KeyCode::KeyS) {
        delta.z -= 1.;
    }
    let fram = spelare.forward().as_vec3() * delta.z;
    let höger = spelare.right().as_vec3() * delta.x;
    let mut to_move = fram + höger;
    to_move.y = 0.;
    to_move = to_move.normalize_or_zero();
    spelare.translation += to_move * tid.delta_secs() * SNABB;
}

fn fokus_event(
    mut event : EventReader<WindowFocused>,
    mut kom : Commands,
) {
    if let Some(hej) = event.read().last() {
        kom.trigger(SnoEvent(hej.focused));
    }
}

fn toggla_sno (
    mut fönster: Single<&mut Window, With<PrimaryWindow>>,
    mut kom : Commands,
) {
    fönster.focused = !fönster.focused;
    kom.trigger(SnoEvent(fönster.focused))
}

fn lägg_sno (
    sno : Trigger<SnoEvent>,
    mut fönster: Single<&mut Window, With<PrimaryWindow>>
) {
    use bevy::window::CursorGrabMode;
    if **sno {
        fönster.cursor_options.visible = false;
        fönster.cursor_options.grab_mode = CursorGrabMode::Locked;
    } else {
        fönster.cursor_options.visible = true;
        fönster.cursor_options.grab_mode = CursorGrabMode::None;
    }
}
fn spelare_kolla(
    mut spelare : Single<&mut Transform, With<Spelare>>,
    mus_röv : Res<AccumulatedMouseMotion>,
    tid : Res<Time>,
    fönster: Single<&Window, With<PrimaryWindow>>,
) {
    if !fönster.focused {
        return
    }
    let dt = tid.delta_secs();
    let sens = 100. / fönster.width().min(fönster.height());
    use EulerRot::YXZ;
    let (mut yaw, mut pitch, _) = spelare.rotation.to_euler(YXZ);
    pitch -= mus_röv.delta.y * dt * sens;
    yaw -= mus_röv.delta.x * dt * sens;
    pitch = pitch.clamp(-1.57, 1.57);
    spelare.rotation = Quat::from_euler(YXZ, yaw, pitch, 0.);
}

fn spawna_kamera(
    mut kom: Commands
) {
    kom.spawn((
        Camera3d::default(),
        Spelare,
        Transform::from_xyz( 20.0 , 0.0 , 0.0).looking_at(Vec3::ZERO, Dir3::Y)
    )); //RigidBody::Dynamic, Collider::cuboid(2.0 , 5.0 , 2.0), LockedAxes::new().lock_rotation_x().lock_rotation_y().lock_rotation_z()));
}

fn spawna_karta(
    mut kom : Commands,
    boll_data : Res<BollData>,
) {

    kom.spawn((
        Node {
            position_type : PositionType::Absolute,
            width : Val::VMax(30.0),
            height : Val::VMax(5.0),
            bottom : Val::Px(20.0),
            left : Val::Px(20.0),
            ..Default::default()
        },
        BackgroundColor(Color::linear_rgb(0.5, 0.5, 0.5)),
        BorderRadius::all(Val::VMax(5.0)),
    )).with_child((
        Node {
            position_type : PositionType::Absolute,
            min_width : Val::VMax(MIN_FYLLD),
            height : Val::Percent(95.0),
            margin : UiRect::all(Val::VMax(0.125)),
            ..Default::default()
        },
        BackgroundColor(INTE_LADDAR),
        BorderRadius::all(Val::VMax(5.0)),
        KraftBar {
            min : 1.0,
            max : 6.0,
        },
    ));
    kom.spawn(DirectionalLight::default());
    for h in 0..boll_data.färger.len() {
        kom.spawn((
            Transform::from_translation(Vec3::new((-8. + h as f32) * 2., 0., -50.0)),
            Mesh3d(boll_data.mesh()),
            MeshMaterial3d(boll_data.färger[h].clone()),
        ));
    }
}

fn updatera_kraft_bar(
    mut bars : Query<(&mut Node, &KraftBar, &mut BackgroundColor)>,
    kraft : Res<Kraft>,
) {
    for (mut bar, cfg, mut bg) in &mut bars {
        if !kraft.laddar {
            bg.0 = INTE_LADDAR;
            bar.width = Val::VMax(MIN_FYLLD);
        } else {
            let procent =
            (kraft.nu - cfg.min) /
            (cfg.max - cfg.min);
        bg.0 = Color::linear_rgb(1.0 - procent, procent, 0.0);
        bar.width = Val::VMax(MIN_FYLLD + procent * TOMT);
        }
    }
}
