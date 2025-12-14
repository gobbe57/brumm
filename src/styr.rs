use bevy::{math::VectorSpace, prelude::*};
use avian3d::prelude::*;

pub struct Styr;

impl Plugin for Styr {
    fn build(&self, app: &mut App){
        app.add_systems(Startup, tja);
        app.add_systems(Update , styrande);
    }
}

#[derive(Resource, Deref, DerefMut)]
struct styrning {
    dosa : bool ,
    axlar : ( Vec2 , Vec2 ) ,
    tumme : ( bool , bool ) ,
    skjut : ( bool , bool ) ,
    växla : ( bool , bool ) ,
    xyab  : ( bool , bool , bool , bool ) ,
    vunh  : ( bool , bool , bool , bool ) ,
    meny  : ( bool , bool) ,

}

fn tja(
    mut läge : ResMut<styrning>
) {
    läge = *styrning {
        dosa : false,
        axlar : ( Vec2::ZERO , Vec2::ZERO ) ,
        tumme : ( false , false ) ,
        skjut : ( false , false ) ,
        växla : ( false , false ) ,
        xyab  : ( false , false , false , false ) ,
        vunh  : ( false , false , false , false ) ,
        meny  : ( false , false ) ,
    }

}

fn styrande(
    dosor : Query<&Gamepad>,
    knapp : Res<ButtonInput<KeyCode>>,
    mut läge : ResMut<styrning>,
) {
    for dosa in &dosor {
        if dosa.just_pressed(GamepadButton::all()) {
            läge.dosa = true
        }

    }
    if läge.dosa {
        for dosa in &dosor {
            läge =  *styrning {
                dosa : true,
                axlar : ( dosa.left_stick(), dosa.right_stick() ),
                tumme : ( dosa.just_pressed(GamepadButton::LeftThumb) , dosa.just_pressed(GamepadButton::RightThumb) ),
                skjut : ( dosa.just_pressed(GamepadButton::LeftTrigger) , dosa.just_pressed(GamepadButton::RightTrigger)),
                växla : ( dosa.just_pressed(GamepadButton::LeftTrigger2) , dosa.just_pressed(GamepadButton::LeftTrigger2)) ,
                xyab : ( dosa.just_pressed(GamepadButton::East), dosa.just_pressed(GamepadButton::North), dosa.just_pressed(GamepadButton::South), dosa.just_pressed(GamepadButton::West) ),
                vunh : ( dosa.just_pressed(GamepadButton::DPadLeft), dosa.just_pressed(GamepadButton::DPadUp), dosa.just_pressed(GamepadButton::DPadDown), dosa.just_pressed(GamepadButton::DPadRight) ),
                meny : ( dosa.just_pressed(GamepadButton::Select) , dosa.just_pressed(GamepadButton::Start) ),
            } ;
        }
    } else {

    }

}
fn hej(
   mut kom : Commands,
   mut mesk : ResMut<Assets<Mesh>>,
   mut färg : ResMut<Assets<StandardMaterial>>,
) {
    kom.spawn((
        Mesh3d(mesk.add(Plane3d::default().mesh().size(500.0, 500.0))),
        MeshMaterial3d(färg.add(Color::linear_rgba(0.0, 1.0, 0.0 , 1.0))),
        Transform::from_xyz(0.0, -5.0, 0.0),
        RigidBody::Static,
        Collider::cuboid(500.0, 0.0, 500.0),
    ));
    kom.spawn(DirectionalLight::default());

    println!("zackarejas");
}
