// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

// The sound thread: a SID of its own, fed with the game's register writes.

const TICK = 1 / 60;
/// Ticks that may wait their turn before the oldest are hurried through.
const MOST_WAITING = 6;

class SidProcessor extends AudioWorkletProcessor {
  constructor({ processorOptions: { program } }) {
    super();
    const nothing = () => 0;
    this.sid = new WebAssembly.Instance(new WebAssembly.Module(program), {
      page: { now: nothing, save: nothing, sound: nothing, report: nothing },
    }).exports;
    this.sid.sid_open(sampleRate);
    this.waiting = [];
    this.pause = 0;
    this.port.onmessage = ({ data }) => this.waiting.push(data);
  }

  process(_inputs, [channels]) {
    const n = channels[0].length;
    // Ticks that arrive together are spread out, or the SID would never see a
    // note's gate close and open again. A little quicker than they are made,
    // so that they do not pile up.
    this.pause -= n / sampleRate;
    while (this.waiting.length && (this.pause <= 0 || this.waiting.length > MOST_WAITING)) {
      const writes = this.waiting.shift();
      for (let i = 0; i < writes.length; i += 2) this.sid.sid_write(writes[i], writes[i + 1]);
      this.pause = TICK * 0.8;
    }
    const at = this.sid.sid_sample(n);
    const samples = new Float32Array(this.sid.memory.buffer, at, n);
    for (const channel of channels) channel.set(samples);
    return true;
  }
}

registerProcessor('sid', SidProcessor);
