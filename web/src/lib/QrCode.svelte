<script lang="ts">
  import { encode } from 'uqr'

  let { text, label }: { text: string; label: string } = $props()

  /** One path for all dark modules; the white quiet zone is part of the matrix border. */
  const qr = $derived.by(() => {
    const { size, data } = encode(text, { ecc: 'M', border: 3 })
    let d = ''
    data.forEach((row, y) => row.forEach((dark, x) => dark && (d += `M${x} ${y}h1v1h-1z`)))
    return { size, d }
  })
</script>

<svg viewBox="0 0 {qr.size} {qr.size}" role="img" aria-label={label} shape-rendering="crispEdges">
  <rect width={qr.size} height={qr.size} fill="#fff" />
  <path d={qr.d} fill="#000" />
</svg>

<style>
  svg {
    display: block;
    width: 100%;
    height: auto;
    border-radius: var(--radius-m);
  }
</style>
