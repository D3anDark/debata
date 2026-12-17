let ctx: AudioContext | null = null

export function audioReady(): boolean {
  return ctx?.state === 'running'
}

/** Must run inside a user gesture the first time, browsers block autoplay otherwise. */
export async function unlockAudio(): Promise<boolean> {
  ctx ??= new AudioContext()
  if (ctx.state !== 'running') await ctx.resume().catch(() => {})
  return ctx.state === 'running'
}

function strike(at: number, out: AudioNode, c: AudioContext) {
  // Inharmonic partials of a small hand bell.
  for (const [ratio, gain, decay] of [
    [1, 0.5, 1.6],
    [2.76, 0.25, 0.9],
    [5.4, 0.12, 0.5],
  ]) {
    const osc = c.createOscillator()
    const env = c.createGain()
    osc.frequency.value = 880 * ratio
    env.gain.setValueAtTime(0, at)
    env.gain.linearRampToValueAtTime(gain, at + 0.005)
    env.gain.exponentialRampToValueAtTime(0.0001, at + decay)
    osc.connect(env).connect(out)
    osc.start(at)
    osc.stop(at + decay)
  }
}

export function ring(times: number) {
  if (!ctx || ctx.state !== 'running') return
  const master = ctx.createGain()
  master.gain.value = 0.6
  master.connect(ctx.destination)
  const t0 = ctx.currentTime + 0.02
  for (let i = 0; i < times; i++) strike(t0 + i * 0.4, master, ctx)
}
