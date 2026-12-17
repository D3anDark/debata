<script lang="ts">
  import { locale } from './i18n.svelte'
  import { formatSecs, parseClock } from './timing'

  let {
    secs,
    onchange,
    label,
    hideLabel = false,
  }: {
    secs: number
    /** Resolving to false rolls the field back to `secs`. */
    onchange: (secs: number) => boolean | Promise<boolean>
    label: string
    hideLabel?: boolean
  } = $props()

  let invalid = $state(false)
</script>

<label class="field">
  <span class:visually-hidden={hideLabel}>{label}</span>
  <input
    class="input clock"
    value={formatSecs(secs)}
    inputmode="numeric"
    placeholder="m:ss"
    aria-invalid={invalid}
    title={locale.lang === 'pl' ? 'Minuty i sekundy, np. 4:00' : 'Minutes and seconds, e.g. 4:00'}
    onchange={async (e) => {
      const el = e.currentTarget
      const v = parseClock(el.value)
      invalid = v === null
      if (v === null) return
      el.value = formatSecs(v)
      if (!(await onchange(v))) el.value = formatSecs(secs)
    }}
  />
</label>

<style>
  .clock {
    width: 7ch;
    min-width: 88px;
    font-variant-numeric: tabular-nums;
  }
  .clock[aria-invalid='true'] {
    border-color: var(--danger);
  }
</style>
