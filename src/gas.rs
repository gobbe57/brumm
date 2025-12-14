// acceleration / broms
if (strålenTräffa) {

    // värld-rymds riktning av acceleration/bromskraften.
    axelRiktning : Vec3 = hjulTf.forward;

    // accelerationstryck
    if (axelInput > 0.0) {

        // framriktad fart av bilen (i körriktningen)
        bilFart : f32 = Vec3::Dot(bilTf.forward, bilRb.velocity);

        // normallånga bilfarten ( 1 lång)
        normFart : f32 = Vec3::Clamp(Abs(bilFart) / bilMaxFart);

        // tllgängligt tryck
        kanTryck : f32 = kurva.Find(normFart) * axelInput;

        bilRb.AddForceAtPosition(axelRiktning * kanTryck, hjulTf.position);
    }
}
