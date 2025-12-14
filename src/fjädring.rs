// fjädrings fjäder kraft
if (strålenTräffa) {

    //världsrymdsriktning av fjäderkraften
    fjäderRiktning : Vec3 = hjulTf.up;

    // världsrymdsriktning av detta hjulet
    hjulVärldsFart : Vec3 = bilRb.GetPointVelocity(hjulTf.position);

    //beräkna avstånd från strålen
    avstånd : f32 = fjäderVila - hjulStråle.distance;

    // beräkna hastigheten längs fjädern
    // notera att fjäderRiktning är en enhetsvektor, so detta ger storleken av hjulVärldsFart
    // fast projicerad på fjäderRiktning
    fart : f32 = Vec3.Dot(fjäderRiktning, hjulVärldsFart);

    // beräkna storleken av den bromsade fjäderkraften!
    kraft : f32 = (avstånd * fjäderStyrka) - (fart * fjäderDämpning);

    // applicera kraften vid platsen av hjulet,
    // i riktningen av fjädringen
    bilRb.AddForceAttPosition(fjäderRiktning * kraft, hjulTf.position);
}
