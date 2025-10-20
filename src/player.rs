use crate::model::Subtitle;

pub struct Player {
    pub is_playing: bool,
    pub position_ms: u32,
    pub speed: f32,
    last_instant: Option<std::time::Instant>,
    pub duration_ms: u32,
    pub subtitle: Option<Subtitle>,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            is_playing: false,
            position_ms: 0,
            speed: 1.0,
            last_instant: None,
            duration_ms: 0,
            subtitle: None,
        }
    }
}

impl Player {
    pub fn with_speed(speed: f32) -> Self {
        Self {
            speed,
            ..Default::default()
        }
    }

    pub fn load(&mut self, sub: Subtitle) {
        self.duration_ms = sub.duration_ms;
        self.subtitle = Some(sub);
        self.position_ms = 0;
        self.is_playing = false;
        self.last_instant = None;
    }

    pub fn play(&mut self) {
        if !self.is_playing {
            self.is_playing = true;
            self.last_instant = Some(std::time::Instant::now());
        }
    }

    pub fn pause(&mut self) {
        if self.is_playing {
            self.tick();
            self.is_playing = false;
            self.last_instant = None;
        }
    }

    pub fn seek(&mut self, ms: u32) {
        self.position_ms = ms.min(self.duration_ms);
        if self.is_playing {
            self.last_instant = Some(std::time::Instant::now());
        }
    }

    pub fn set_speed(&mut self, s: f32) {
        self.tick();
        self.speed = s.max(0.1).min(4.0);
        if self.is_playing {
            self.last_instant = Some(std::time::Instant::now());
        }
    }

    pub fn tick(&mut self) {
        if self.is_playing {
            if let Some(last) = self.last_instant {
                let dt = last.elapsed();
                let add = (dt.as_secs_f32() * 1000.0 * self.speed) as u32;
                self.position_ms = (self.position_ms.saturating_add(add)).min(self.duration_ms);
                self.last_instant = Some(std::time::Instant::now());
                if self.position_ms >= self.duration_ms {
                    self.is_playing = false;
                }
            }
        }
    }

    pub fn active_dialogues(&self) -> Vec<&crate::model::Dialogue> {
        let Some(sub) = &self.subtitle else { return vec![] };
        let t = self.position_ms;
        // binary search on start_index
        let idx = match sub.start_index.binary_search(&t) {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        };
        // scan around idx
        let mut res = Vec::new();
        let mut i = idx;
        while i > 0 && sub.dialogues[i].start_ms > t { i -= 1; }
        for d in &sub.dialogues[i..] {
            if d.start_ms > t { break; }
            if d.end_ms > t { res.push(d); }
        }
        res
    }
}
