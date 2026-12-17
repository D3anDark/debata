<script lang="ts">
  let {
    value,
    max,
    label,
    onpick,
  }: { value: number | null; max: number; label: string; onpick: (v: number | null) => void } = $props()

  const name = $props.id()
  const points = $derived(Array.from({ length: max + 1 }, (_, i) => i))
</script>

<!-- Native radios give arrow-key navigation; a click on the chosen value clears it. -->
<div class="picker" role="radiogroup" aria-label={label}>
  {#each points as p (p)}
    <label class="chip">
      <input
        class="visually-hidden"
        type="radio"
        {name}
        value={p}
        checked={value === p}
        onclick={() => onpick(value === p ? null : p)}
      />
      <span>{p}</span>
    </label>
  {/each}
</div>

<style>
  .picker {
    display: flex;
    flex-wrap: wrap;
    gap: 2px;
  }
  .chip span {
    display: grid;
    place-items: center;
    min-width: 30px;
    height: 30px;
    padding: 0 var(--space-1);
    border-radius: var(--radius-s);
    background: var(--surface-2);
    color: var(--text-muted);
    font-size: 0.875rem;
    font-weight: 550;
    font-variant-numeric: tabular-nums;
    cursor: pointer;
    transition:
      background-color var(--duration-fast) var(--ease-out),
      color var(--duration-fast) var(--ease-out);
  }
  .chip:hover span {
    color: var(--text);
  }
  .chip input:checked + span {
    background: var(--side, var(--text));
    color: var(--bg);
  }
  .chip input:focus-visible + span {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }
</style>
