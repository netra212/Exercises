// TODO: Implement Guitarist struct with fields: skill: u32, solos: u32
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
    }

    pub fn play(&self) -> &str {
        // TODO: Return "epic guitar riff"
        ""
    }
}

// TODO: Implement Drummer struct with fields: skill: u32, beats: u32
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

// TODO: Implement Vocalist struct with fields: skill: u32, voice_type: String, high_notes: u32
pub struct Vocalist {
    skill: u32,
    voice_type: String,
    high_notes: u32,
}

impl Vocalist {
    pub fn new(voice_type: &str) -> Self {
        // TODO: Initialize with skill=0, high_notes=0, voice_type as String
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
        // TODO: skill += 1; soprano => high_notes += 3; tenor => high_notes += 2
    }

    pub fn play(&self) -> &str {
        // TODO: "soprano"=>"high melodic notes", "tenor"=>"powerful mid-range notes", _=>"versatile vocal range"
        ""
    }
}

// TODO: Create BandMember enum with variants: Guitar(Guitarist), Drums(Drummer), Vocals(Vocalist)
pub enum BandMember {
    Guitar(Guitarist),
    Drums(Drummer),
    Vocals(Vocalist),
}

impl BandMember {
    pub fn practice(&mut self) {
        // TODO: Match on self and call practice on the inner musician
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// Guitarist / Drummer:
//   - solos() and beats() return self.solos / self.beats
//   - practice() mutates self fields with += operator
//   - play() returns a string literal
//   - Look up: returning &str from methods, field mutation
//
// Vocalist::new():
//   - Store voice_type.to_string() in the field
//   - Look up: &str to String conversion
//
// Vocalist::practice():
//   - Increment skill first, then check self.voice_type with if/else or match
//   - Look up: as_str(), string comparison in match
//
// Vocalist::play():
//   - Use match self.voice_type.as_str() { "soprano" => ..., "tenor" => ..., _ => ... }
//   - Look up: match on &str, as_str()
//
// BandMember::practice():
//   - Use match self { BandMember::Guitar(g) => g.practice(), ... }
//   - Look up: match with mutable references, enum destructuring
