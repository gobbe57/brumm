use bevy::prelude::*;
use avian3d::prelude::*;

pub struct Mark;

impl Plugin for Mark {
    fn build(&self, app: &mut App){
        app.add_systems(Startup, hej);
    }
}

fn hej(
   mut kom : Commands,
   mut mesk : ResMut<Assets<Mesh>>,
   mut färg : ResMut<Assets<StandardMaterial>>,
   röv : Res<AssetServer>,
) {
    let p : Vec3 = Vec3::new(3.5 , 0.5 , 320.0);
    /*
     * kom.spawn((
        SceneRoot( röv.load("väg.glb#Scene0") ),
        RigidBody::Static,
        MeshMaterial3d(färg.add(Color::linear_rgba(1.0, 1.0, 0.0 , 1.0))),
        Mesh3d(mesk.add(Cuboid::new( p.x , p.y , p.z ))),
        Collider::cuboid(p.x , p.y , p.z),
        Transform {
            translation : Vec3::new( 0.0 , -5.0 , 0.0),
            rotation : Quat::from_rotation_y( 90.0 ),
            scale : Vec3::ONE * 5.0,
        },
    ));
    */
    kom.spawn((
        Transform::from_xyz( 0.0 , 5.0 , 0.0 ),
        Mesh3d(mesk.add(Cuboid::default())),
        MeshMaterial3d(färg.add(Color::WHITE)),
        Collider::default(),
        RigidBody::Dynamic,
        Mass(1.0),
    ));

    kom.spawn((
        // SceneRoot( röv.load("vägen.glb#Scene0") ),
        Mesh3d(mesk.add(Plane3d::default().mesh().size(500.0, 500.0))),
        MeshMaterial3d(färg.add(Color::linear_rgba(0.0, 1.0, 0.0 , 1.0))),
        Transform::from_xyz(0.0, -5.0, 0.0),
        RigidBody::Static,
        Collider::cuboid(500.0, 0.0, 500.0),
    ));
    kom.spawn(DirectionalLight::default());

    println!("zackarejas");
}
