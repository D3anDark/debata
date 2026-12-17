<script lang="ts">
  import { localized } from './i18n.svelte'
  import Icon from './Icon.svelte'
  import { formatRemaining, phaseOf, PHASE_LABEL, protectedMs } from './timing'
  import type { Settings, Turn } from './types'

  let {
    turn,
    settings,
    elapsed,
    running,
    compact = false,
  }: { turn: Turn; settings: Settings; elapsed: number; running: boolean; compact?: boolean } = $props()

  const phase = $derived(phaseOf(turn, settings, elapsed, running))
  const total = $derived(turn.durationSecs * 1000)
  const progress = $derived(Math.min(elapsed / total, 1))
  const zone = $derived((protectedMs(turn, settings) / total) * 100)
  const paused = $derived(!running && elapsed > 0)
  const locked = $derived(phase === 'protected' || phase === 'closing')

  const T = localized({ pl: { paused: 'Pauza' }, en: { paused: 'Paused' } })
</script>

<div class="timer phase-{phase}" class:compact class:paused>
  <div class="digits">{formatRemaining(turn, elapsed)}</div>
  <div class="bar" aria-hidden="true">
    {#if zone > 0}
      <div class="zone" style:left="0" style:width="{zone}%"></div>
      <div class="zone" style:right="0" style:width="{zone}%"></div>
    {/if}
    <div class="fill" style:transform="scaleX({progress})"></div>
  </div>
  <div class="status" role="status">
    {#if paused}
      <span class="badge">{T.paused}</span>
    {:else if locked}
      <Icon name="lock" size={compact ? 16 : 22} />
    {/if}
    <span>{PHASE_LABEL[phase]}</span>
  </div>
</div>

<style>
  .timer {
    display: grid;
    justify-items: center;
    gap: var(--space-4);
    width: 100%;
  }
  .digits {
    font-size: min(30vh, 20vw);
    font-weight: 650;
    line-height: 0.95;
    letter-spacing: -0.03em;
    font-variant-numeric: tabular-nums;
    font-feature-settings: 'tnum';
  }
  .compact .digits {
    font-size: clamp(3.5rem, 9vw, 6rem);
  }
  .bar {
    position: relative;
    width: 100%;
    height: 14px;
    border-radius: 999px;
    background: var(--surface-2);
    overflow: hidden;
  }
  .compact .bar {
    height: 10px;
  }
  .zone {
    position: absolute;
    top: 0;
    bottom: 0;
    background: repeating-linear-gradient(
      -45deg,
      color-mix(in srgb, var(--text) 14%, transparent) 0 4px,
      transparent 4px 8px
    );
  }
  .fill {
    position: absolute;
    inset: 0;
    background: var(--side, var(--text));
    opacity: 0.85;
    transform-origin: left;
    transition: transform 120ms linear;
  }
  .status {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: clamp(1rem, 2.6vw, 2rem);
    font-weight: 600;
    color: var(--text-muted);
  }
  .compact .status {
    font-size: 1rem;
  }
  .badge {
    padding: 2px var(--space-3);
    border-radius: 999px;
    background: var(--text);
    color: var(--bg);
    font-size: 0.85em;
  }

  .phase-open .status {
    color: var(--ok);
  }
  .phase-over .digits,
  .phase-over .status {
    color: var(--warn);
  }
  .phase-over .fill {
    background: var(--warn);
  }
  .phase-cut .digits,
  .phase-cut .status {
    color: var(--danger);
  }
  .phase-cut .fill {
    background: var(--danger);
  }
  .phase-cut:not(.paused) .digits {
    animation: pulse 1s ease-in-out infinite;
  }
  .paused .digits {
    opacity: 0.5;
  }

  @keyframes pulse {
    50% {
      opacity: 0.55;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .phase-cut:not(.paused) .digits {
      animation: none;
    }
    .fill {
      transition: none;
    }
  }
</style>
