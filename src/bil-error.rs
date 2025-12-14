use bevy::prelude::*;
use avian3d::prelude::*;

pub struct Bil;

impl Plugin for Bil {
    fn build(&self, app: &mut App){
        app.add_systems(Startup, hej);
        app.add_systems(FixedPostUpdate, fjäder);
    }
}

#[derive(Component)]
struct brumm;


// const DÄCK : Vec<Vec3> = vec [Vec3 { x: 1.0, y: 0.0, z: 1.0}];

fn hej(
   mut kom : Commands,
   mut mesk : ResMut<Assets<Mesh>>,
   mut färg : ResMut<Assets<StandardMaterial>>,
) {
    let x : f32 = 4.0;
    let y : f32 = 2.0;
    let z : f32 = 7.0;
    kom.spawn((
        Transform::from_xyz(0.0 , -3.0 , 0.0),
        Mesh3d(mesk.add(Cuboid::new(x , y , z))),
        MeshMaterial3d(färg.add(Color::linear_rgba(1.0 , 0.0 , 1.0 , 1.0))),
        Collider::cuboid(x , y , z),
        RigidBody::Dynamic,
        brumm
    ));
    println!("kanta");
}

const DÄMP : f32 = 0.5;
const STYRK : f32 = 0.8;
const GREP : f32 = 0.7;
const MASSA : f32 = 1.0;
const MAXFART : f32 = 5.0;

fn fjäder(
    kö : SpatialQuery,
    mut bil : Query< &mut Transform  , With<brumm> >,
    mut rb : Query<RigidBodyQuery>,
    tid : Res<Time>
) {
    let HJULEN : Vec<Vec3> = vec![ Vec3::new(4.0 , 0.0 , 7.0) , Vec3::new(4.0 , 0.0 , -7.0) , Vec3::new(-4.0 , 0.0 , -7.0) , Vec3::new(-4.0 , 0.0 , 7.0) ];

    for däck in HJULEN {
        let bilen = rb.single_mut().unwrap();

        let pos = **bilen.position + däck; // däcken roterar inte, de sitter fast längs axlarna
        let hjulet : Transform = Transform::from_translation(pos);

        if let Some(träff) = kö.cast_ray(pos , Dir3::NEG_Y , 100.0 , true , &SpatialQueryFilter::default() ) {
            let hjulFart : Vec3 = bilen.velocity_at_point(pos);
            let mut kraften = ExternalForce::default();
            let fjäd : Vec3 = *hjulet.up();
            let kraft : f32 = (träff.distance * STYRK) - ( Vec3::dot(fjäd, hjulFart) * DÄMP );
            kraften.apply_force_at_point(kraft * fjäd, hjulet.translation, hjulet.translation);
            let styr : Vec3 = *hjulet.right();
            let axel : f32 = Vec3::dot(styr , hjulFart) * -GREP / tid.delta_secs();
            kraften.apply_force_at_point(styr * MASSA * axel , hjulet.translation , hjulet.translation);
            let gas : Vec3 = *hjulet.forward();
            let fart : f32 = f32::clamp(f32::abs(Vec3::dot(gas , bilen.velocity_at_point(**bilen.position))) / MAXFART , 0.0 , 1.1 );
            kraften.apply_force_at_point(gas * fart, hjulet.translation, hjulet.translation);
        }
    }
}
