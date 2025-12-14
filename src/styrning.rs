//styrande kraft
if (strålenTräffa) {

    // världsrums riktning av fjäder kraften
    styrRiktning : Vec3 = hjulTf.right;

    // värld-rums fart av fjädringen
    hjulVärldFart : Vec3 = bilRb.GetPointVelocity(bilTf.position);

    // vad är hjulets fart i den styrande riktningen?
    // notera att styrRiktning är en enhetsvektor, so detta get storleken av hjulVärldFart
    // fast projicerad på styrRiktning
    styrFart : f32 = Vec3::Dot(styrRiktning, hjulVärldFart);

    // ändringen i fart som vi letar efter är -styrFart * greppFaktorn
    // greppFaktorn är mellan 0 och 1, där 0 menar inget grepp och 1 är fullt
    önskadFartÄndring : f32 = -styrFart * greppFaktorn;

    // ändra ändringen i fart till en axelaton (axel = ändring i fart över tid)
    // detta kommer producera axeln som krävs för att ändra farten av önskadFartÄndring inom ett fysik steg
    önskadAxel : f32 = önskadFartÄndring / Tid.DeltaSecs();

    // kraft är massa * axel, så applicera formeln för att lösa problemet
    bilRb.AddForceAtPosition(styrRiktning * hjulMassa * önskadAxel, hjulTf.position);
}
