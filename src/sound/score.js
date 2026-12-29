// Optional user tracks are streamed. Only the current track and fading tails play.
export function cue({ chase, party, night, tension }, tracks) {
  return [chase && 'chase', party && 'party', tension && 'tension', night && 'jazz', 'day'].find(k => k && tracks[k]);
}

export class Score {
  constructor(mixer, tracks, zones = []) {
    this.m = mixer;
    this.zones = zones;
    this.tracks = tracks;
    this.voices = new Map();
    this.failed = new Set();
  }
  hit(d) {
    if (d >= 24 || !this.active) return;
    const c = this.m.c;
    if (!this.ball) {
      this.ball = fetch('./sound/ball.ogg').then(r=>r.arrayBuffer()).then(b=>c.decodeAudioData(b)).catch(()=>null);
    }
    this.ball.then(buffer => {
      if (!buffer || !this.active) return;
      const source = c.createBufferSource(), gain = c.createGain();
      source.buffer = buffer;
      gain.gain.value = .65 * (1-d/24)**2;
      source.connect(gain).connect(this.m.ui);
      source.start();
    });
  }
  play(key, file, gain, fade, pan = 0) {
    const { c, ui } = this.m;
    if (!file || this.failed.has(file)) return;
    let v = this.voices.get(key);
    if (!v) {
      const audio = new Audio(file), g = c.createGain(), stereo = c.createStereoPanner();
      audio.loop = true;
      g.gain.value = 0;
      c.createMediaElementSource(audio).connect(stereo).connect(g).connect(ui);
      v = { audio, g, stereo };
      this.voices.set(key, v);
      audio.play().catch(e => {
        if (e.name !== 'AbortError') this.failed.add(file);
        this.stop(key, v);
      });
    }
    v.until = 0;
    v.used = true;
    v.g.gain.setTargetAtTime(gain, c.currentTime, fade);
    v.stereo.pan.setTargetAtTime(pan, c.currentTime, .08);
  }
  stop(key, v) {
    v.audio.pause();
    v.g.disconnect();
    v.stereo.disconnect();
    if (this.voices.get(key) === v) this.voices.delete(key);
  }
  update(state, sounds, active) {
    this.active = active;
    const t = this.m.c.currentTime;
    for (const v of this.voices.values()) v.used = false;
    if (active) {
      const song = cue(state, this.tracks);
      const local = sounds.some(s => s.key === 'violin' || s.key === 'beat');
      if (song) this.play(song, this.tracks[song], local && !state.chase ? .065 : .26, state.chase ? .16 : .85);
      for (const s of sounds) this.play(s.key, this.tracks[s.key] || './sound/' + s.key + '.ogg', s.gain * (state.chase ? .28 : 1), .14, s.pan);
    }
    for (const [k,v] of this.voices) if (!v.used) {
      if (!v.until) {
        const fade = state.chase || !active ? .13 : .55;
        v.g.gain.setTargetAtTime(0, t, fade);
        v.until = t + fade * 6;
      } else if (t >= v.until) this.stop(k,v);
    }
  }
}
