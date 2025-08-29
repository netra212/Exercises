// TODO: Implement Guitarist struct with:
// - skill: u32
// - solos: u32
// Research: Creating structs with multiple fields
pub struct Guitarist {
    skill: u32,
    solos: u32,
}

impl Guitarist {
    pub fn new() -> Self {
        // TODO: Initialize with skill and solos set to 0
        Self { skill: 0, solos: 0 }
    }

    pub fn solos(&self) -> u32 {
        // TODO: Return the number of solos performed
        0
    }

    pub fn practice(&mut self) {
        // TODO: Increase skill by 1 and solos by 2
        // Research: Modifying mutable struct fields
    }

    pub fn play(&self) -> &str {
        // TODO: Return "epic guitar riff"
        ""
    }
}

// TODO: Implement Drummer struct with:
// - skill: u32
// - beats: u32
// Research: Similar struct patterns for different types
pub struct Drummer {
    skill: u32,
    beats: u32,
}

impl Drummer {
    pub fn new() -> Self {
        // TODO: Initialize with skill and beats set to 0
        Self { skill: 0, beats: 0 }
    }

    pub fn beats(&self) -> u32 {
        // TODO: Return the number of beats performed
        0
    }

    pub fn practice(&mut self) {
        // TODO: Increase skill by 1 and beats by 5
    }

    pub fn play(&self) -> &str {
        // TODO: Return "boom crash boom"
        ""
    }
}

// TODO: Implement Vocalist struct with:
// - skill: u32
// - voice_type: String
// - high_notes: u32
// Research: Structs with String fields
pub struct Vocalist {
    skill: u32,
    voice_type: String,
    high_notes: u32,
}

impl Vocalist {
    pub fn new(voice_type: &str) -> Self {
        // TODO: Initialize with skill and high_notes set to 0
        // and voice_type as a String
        Self {
            skill: 0,
            voice_type: String::new(),
            high_notes: 0,
        }
    }

    pub fn voice_type(&self) -> &str {
        // TODO: Return a reference to the voice_type
        ""
    }

    pub fn set_voice_type(&mut self, voice_type: &str) {
        // TODO: Update the voice_type field
    }

    pub fn change_voice_type_to_baritone(&mut self) {
        // TODO: Set voice_type to "baritone"
    }

    pub fn high_notes(&self) -> u32 {
        // TODO: Return the number of high notes performed
        0
    }

    pub fn practice(&mut self) {
        // TODO: Increase skill by 1
        // If voice_type is "soprano", increase high_notes by 3
        // If voice_type is "tenor", increase high_notes by 2
        // Research: String comparison and conditional logic
    }

    pub fn play(&self) -> &str {
        // TODO: Return based on voice_type:
        // "soprano" => "high melodic notes"
        // "tenor" => "powerful mid-range notes"
        // _ => "versatile vocal range"
        // Research: Match expressions with string slices
        ""
    }
}

// TODO: Create an enum BandMember with variants:
// - Guitar(Guitarist)
// - Drums(Drummer)
// - Vocals(Vocalist)
// Research: Enums with associated data in Rust
pub enum BandMember {
    Guitar(Guitarist),
    Drums(Drummer),
    Vocals(Vocalist),
}

impl BandMember {
    pub fn practice(&mut self) {
        // TODO: Match on self and call practice on the inner musician
        // Research: Pattern matching on enums with mutable references
    }
}
