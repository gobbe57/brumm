use bevy::prelude::*;
use avian3d::prelude::*;
use toml::Value;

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
   röv : Res<AssetServer>,
) {
    kom.spawn((
        SceneRoot(röv.load("gris.glb#Scene0")),
        //Camera3d::default(),
        Transform::from_xyz(0.0 , 0.0 , 0.0),
        Mesh3d(mesk.add(Cuboid::new(4.0 , 2.0 , 7.0))),
        MeshMaterial3d(färg.add(Color::linear_rgba(1.0 , 0.0 , 1.0 , 1.0))),
        Collider::cuboid( 4.0 , 2.0 , 7.0),
        ExternalForce::default().with_persistence(false),
        RigidBody::Dynamic,
        Mass(1.0),
        brumm
    ));



    println!("kanta");
}



const DÄMP : f32 = 0.5;
const VILA : f32 = 50.0;
const STYRK : f32 = 0.8;
const GREP : f32 = 0.7;
const MASSA : f32 = 1.0;
const MAXFART : f32 = 3.0;




const RÖD : Color = Color::linear_rgb( 1.0 , 0.0 , 0.0 );
const GUL : Color = Color::linear_rgb( 1.0 , 1.0 , 0.0 );
const GRÖ : Color = Color::linear_rgb( 0.0 , 1.0 , 0.0 );
const LIL : Color = Color::linear_rgb( 1.0 , 0.0 , 1.0 );
const BLÅ : Color = Color::linear_rgb( 0.0 , 1.0 , 1.0 );



fn stråle (
    kö : SpatialQuery
) {

}
fn fjäder(
    tangent : Res<ButtonInput<KeyCode>>,
    kö : SpatialQuery,
    mut bil_sök : Query< ( &Transform , &mut AngularVelocity , &mut LinearVelocity, &mut ExternalForce ) , With<brumm> >,
    tid : Res<Time> ,
    mut giz : Gizmos ,
) {
    let HJULEN : Vec<Vec3> = vec![ Vec3::new(4.0 , 0.0 , 7.0) , Vec3::new(4.0 , 0.0 , -7.0) , Vec3::new(-4.0 , 0.0 , -7.0) , Vec3::new(-4.0 , 0.0 , 7.0) ];

    let Ok((bil, mut vinkelVel, mut linjärVel, mut krafter)) = bil_sök.single_mut()
    else {
        return
    };
    /*
    if tangent.pressed(KeyCode::KeyW) {
        let fram = bil.local_y();
        linjärVel.0 += fram.xyz() * 2.0;
    }*/

    for däck in HJULEN {
        let pos = bil.translation + bil.rotation * däck; // däcken roterar inte, de sitter fast längs axlarna
        let hjulet : Transform = Transform::from_translation(pos);
        giz.cuboid(hjulet, RÖD );

        if let Some(träff) = kö.cast_ray(pos , Dir3::NEG_Y , 100.0 , true , &SpatialQueryFilter::default() ) {
            println!("{} : {}", träff.distance , VILA - träff.distance);

            giz.arrow(pos , pos - Vec3::new( 0.0 , träff.distance , 0.0) , BLÅ );
            let mut rö = RÖD;
            if träff.distance >= VILA {
                rö = GRÖ
            }
            giz.arrow(pos + Vec3::NEG_Z , pos - Vec3::new( 0.0 , VILA , 1.0) , rö );

            let hjulFart : Vec3 = linjärVel.0 + vinkelVel.cross(pos); // bil.velocity_at_point(pos);

            // fjädring
            let upp : Vec3 = *hjulet.up();
            let Ffart : f32 = Vec3::dot(upp, hjulFart);
            let bort : f32 = VILA - träff.distance;
            let kraft : f32 = (bort * STYRK) - ( Ffart * DÄMP );
            krafter.apply_force_at_point(bort * upp , hjulet.translation , bil.translation);
            // krafter.apply_force_at_point( upp * kraft , hjulet.translation , bil.translation );
            giz.arrow( hjulet.translation , ( upp * kraft ) + hjulet.translation , GUL );

            /*
            // styrriktning
            let styr : Vec3 = *hjulet.right();
            let Sfart : f32 = Vec3::dot(styr , hjulFart);
            let Öfart : f32 = -Sfart * GREP;
            let axel : f32 =  Öfart / tid.delta_secs();
            krafter.apply_force_at_point(styr * MASSA * axel , hjulet.translation , bil.translation);


            // gas


            let prutt : f32 = ( ( tangent.pressed(KeyCode::ArrowUp) as i32 ) - ( tangent.pressed(KeyCode::ArrowDown) as i32 ) ) as f32;
            let gas : Vec3 = *bil.forward();  // är Vec3::new( 0.0 , 0.0, -1.0)

            println!("frammåtframmåt  {:?}" ,  pos );

            let Bfart : f32 = Vec3::dot(gas , linjärVel.0 + vinkelVel.cross(bil.translation) );
            let x : f32 = f32::clamp(f32::abs( Bfart ) / MAXFART , 0.0 , 1.0 ) ;
            let funk : f32 =  f32::clamp(0.5 + ( 0.3 * x ) + ( 3.5 * x.powf(2.0) ) - x.powf(3.0) - ( 3.0 * x.powf(4.0) ) , 0.0 , 1.0 ) ;
            let tryck : f32 = funk * prutt * 30.0 ;

            println!("funkis {} : {}" , funk, tryck);

            krafter.apply_force_at_point(gas * tryck, hjulet.translation, bil.translation);
            giz.arrow( hjulet.translation , gas * tryck + hjulet.translation , LIL);

            println!("kraft {:?}", krafter)
            */

        }
        /*
        if tangent.pressed(KeyCode::ArrowLeft) {
            vinkelVel.0.y += 0.1;
        }

        if tangent.pressed(KeyCode::ArrowRight) {
            vinkelVel.0.y -= 0.1;
        }
        //vinkelVel.0 = (vinkelVel.0 * FRIK); // .clamp_length_max(30.0);
        //linjärVel.0 = (linjärVel.0 * FRIK); // .clamp_length_max(30.0);
        println!("vinkelVEL : {:?}" , vinkelVel.0);
        */
    }

}
