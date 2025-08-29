mod musician;
mod setup;

use crate::musician::{BandMember, Drummer, Guitarist, Vocalist};

/* ========================================================== */
/*                        🎵 MAIN 🎵                          */
/* ========================================================== */

fn main() {
    println!("\n🎵 Musicians Play");

    // Create different musicians
    let guitarist = Guitarist::new();
    let drummer = Drummer::new();
    let vocalist = Vocalist::new("soprano");

    println!("The guitarist plays: {}", guitarist.play());
    println!("The drummer plays: {}", drummer.play());
    println!("The vocalist sings: {}", vocalist.play());

    println!("\n🎵 Band Practice");

    // Create a band with different musicians
    let mut band = vec![
        BandMember::Guitar(Guitarist::new()),
        BandMember::Drums(Drummer::new()),
        BandMember::Vocals(Vocalist::new("soprano")),
        BandMember::Vocals(Vocalist::new("tenor")),
    ];

    // Everyone practices
    for member in &mut band {
        member.practice();
    }

    // Count performances directly in the main function
    let mut guitar_solos = 0;
    let mut drum_beats = 0;
    let mut soprano_notes = 0;
    let mut tenor_notes = 0;

    // Process each band member
    for member in &band {
        match member {
            BandMember::Guitar(guitarist) => {
                guitar_solos += guitarist.solos();
            }
            BandMember::Drums(drummer) => {
                drum_beats += drummer.beats();
            }
            BandMember::Vocals(vocalist) => {
                if vocalist.voice_type() == "soprano" {
                    soprano_notes += vocalist.high_notes();
                } else if vocalist.voice_type() == "tenor" {
                    tenor_notes += vocalist.high_notes();
                }
            }
        }
    }

    println!("The guitarist performed {} solos", guitar_solos);
    println!("The drummer performed {} beats", drum_beats);
    println!("The soprano vocalist hit {} high notes", soprano_notes);
    println!("The tenor vocalist hit {} high notes", tenor_notes);

    // Demonstrate voice type changes
    let mut vocalist2 = Vocalist::new("soprano");
    vocalist2.set_voice_type("alto");
    vocalist2.change_voice_type_to_baritone();
    println!("Vocalist voice type changed to: {}", vocalist2.voice_type());
}
