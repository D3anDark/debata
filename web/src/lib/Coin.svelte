<script lang="ts">
  import { untrack, type Snippet } from 'svelte'
  import { initials } from './timing'

  /** Length of the flip; the reveal follows it. */
  const TOSS_MS = 2800
  const LAYERS = 9

  let {
    names,
    ageMs,
    size = 160,
    children,
  }: { names: [string, string]; ageMs: number; size?: number; children?: Snippet } = $props()

  // Fixed at mount: every screen joins the same flip at the same point, and a
  // later snapshot must not restart it. The parent keys this on the toss id.
  const age = untrack(() => ageMs)
</script>

<div class="toss" style:--size="{size}px" style:--delay="{-age}ms" style:--reveal="{TOSS_MS - age}ms" style:--toss="{TOSS_MS}ms">
  <div class="stage" aria-hidden="true">
    <div class="shadow"></div>
    <div class="ring side-0"></div>
    <div class="lift">
      <div class="coin">
        {#each { length: LAYERS }, i (i)}
          <div class="layer" style:--z={i / (LAYERS - 1) - 0.5}></div>
        {/each}
        <div class="face front side-0"><span>{initials(names[0])}</span></div>
        <div class="face back side-1"><span>{initials(names[1])}</span></div>
      </div>
    </div>
  </div>
  <div class="reveal" role="status">
    {@render children?.()}
  </div>
</div>

<style>
  .toss {
    display: grid;
    justify-items: center;
    gap: var(--space-5);
    --thick: calc(var(--size) * 0.09);
    --metal: oklch(78% 0.1 82);
  }
  .stage {
    position: relative;
    width: var(--size);
    height: calc(var(--size) * 1.25);
    display: grid;
    align-items: end;
    justify-items: center;
    perspective: calc(var(--size) * 5);
  }
  .lift {
    grid-area: 1 / 1;
    animation: lift var(--toss) linear var(--delay) both;
  }
  .coin {
    position: relative;
    width: var(--size);
    height: var(--size);
    transform-style: preserve-3d;
    animation: flip var(--toss) linear var(--delay) both;
  }
  .layer,
  .face {
    position: absolute;
    inset: 0;
    border-radius: 50%;
  }
  /* Stacked discs make the rim: an edge-on coin is a band, not a line. */
  .layer {
    transform: translateZ(calc(var(--thick) * var(--z)));
    background: color-mix(in oklab, var(--metal) 82%, black);
  }
  .face {
    display: grid;
    place-items: center;
    backface-visibility: hidden;
    background:
      radial-gradient(circle at 30% 24%, oklch(100% 0 0 / 0.45), transparent 42%),
      radial-gradient(circle, var(--side) 0 68%, color-mix(in oklab, var(--side) 60%, black) 68.5% 71%, transparent 71.5%),
      conic-gradient(from 210deg, var(--metal), color-mix(in oklab, var(--metal) 55%, black), var(--metal), oklch(96% 0.03 90), var(--metal));
    box-shadow: inset 0 0 0 calc(var(--size) * 0.012) color-mix(in oklab, var(--metal) 50%, black);
    color: oklch(99% 0 0);
  }
  .front {
    transform: translateZ(calc(var(--thick) / 2 + 0.5px));
  }
  .back {
    transform: rotateX(180deg) translateZ(calc(var(--thick) / 2 + 0.5px));
  }
  .face span {
    font-family: var(--font-display);
    font-size: calc(var(--size) * 0.3);
    font-weight: 750;
    letter-spacing: -0.02em;
    text-shadow:
      0 -1px 0 oklch(100% 0 0 / 0.35),
      0 2px 4px oklch(0% 0 0 / 0.35);
  }
  .shadow {
    grid-area: 1 / 1;
    width: calc(var(--size) * 0.8);
    height: calc(var(--size) * 0.12);
    margin-bottom: calc(var(--size) * -0.1);
    border-radius: 50%;
    background: oklch(0% 0 0 / 0.2);
    filter: blur(6px);
    animation: shadow var(--toss) linear var(--delay) both;
  }
  .ring {
    grid-area: 1 / 1;
    width: var(--size);
    height: var(--size);
    border-radius: 50%;
    border: calc(var(--size) * 0.03) solid var(--side);
    opacity: 0;
    animation: ring 800ms var(--ease-out) calc(var(--toss) * 0.64 + var(--delay)) forwards;
  }
  .reveal {
    text-align: center;
    animation: reveal 500ms var(--ease-enter) var(--reveal) both;
  }

  /* Ballistic: decelerate going up, accelerate coming down, two dying bounces. */
  @keyframes lift {
    0% {
      transform: translateY(0) scale(1);
      animation-timing-function: cubic-bezier(0.3, 0, 0.6, 1);
    }
    6% {
      transform: translateY(calc(var(--size) * 0.05)) scale(0.96);
      animation-timing-function: cubic-bezier(0.5, 1, 0.89, 1);
    }
    35% {
      transform: translateY(calc(var(--size) * -0.38)) scale(1.1);
      animation-timing-function: cubic-bezier(0.11, 0, 0.5, 0);
    }
    64% {
      transform: translateY(0) scale(1);
      animation-timing-function: cubic-bezier(0.5, 1, 0.89, 1);
    }
    72% {
      transform: translateY(calc(var(--size) * -0.16)) scale(1.02);
      animation-timing-function: cubic-bezier(0.11, 0, 0.5, 0);
    }
    80% {
      transform: translateY(0) scale(1);
      animation-timing-function: cubic-bezier(0.5, 1, 0.89, 1);
    }
    85% {
      transform: translateY(calc(var(--size) * -0.035)) scale(1);
      animation-timing-function: cubic-bezier(0.11, 0, 0.5, 0);
    }
    89%,
    100% {
      transform: translateY(0) scale(1);
    }
  }
  /* End over end at a steady rate in the air, starting on the opposition face
     and landing on the proposition face (1800deg = 5 turns), then a wobble. */
  @keyframes flip {
    0%,
    6% {
      transform: rotateZ(-8deg) rotateX(180deg);
    }
    64% {
      transform: rotateZ(4deg) rotateX(1800deg);
      animation-timing-function: var(--ease-out);
    }
    72% {
      transform: rotateZ(-2deg) rotateX(1772deg);
      animation-timing-function: var(--ease-in-out);
    }
    80% {
      transform: rotateZ(1deg) rotateX(1810deg);
      animation-timing-function: var(--ease-in-out);
    }
    88% {
      transform: rotateZ(0deg) rotateX(1797deg);
      animation-timing-function: var(--ease-out);
    }
    100% {
      transform: rotateZ(0deg) rotateX(1800deg);
    }
  }
  @keyframes shadow {
    0%,
    6%,
    64%,
    80%,
    100% {
      transform: scale(1);
      opacity: 1;
    }
    35% {
      transform: scale(0.4);
      opacity: 0.3;
    }
    72% {
      transform: scale(0.85);
      opacity: 0.8;
    }
  }
  @keyframes ring {
    from {
      opacity: 0.7;
      transform: scale(0.95);
    }
    to {
      opacity: 0;
      transform: scale(1.7);
    }
  }
  @keyframes reveal {
    from {
      opacity: 0;
      transform: translateY(10px);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .lift,
    .coin,
    .shadow,
    .ring,
    .reveal {
      animation: none;
    }
    .coin {
      transform: rotateX(0deg);
    }
  }
</style>
