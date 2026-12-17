/** Reactive clock that ticks only while `active()` is true, so an idle screen costs nothing. */
export function useNow(active: () => boolean, intervalMs = 100) {
  let now = $state(performance.now())
  $effect(() => {
    if (!active()) return
    now = performance.now()
    const id = setInterval(() => (now = performance.now()), intervalMs)
    return () => clearInterval(id)
  })
  return {
    get value() {
      return now
    },
  }
}
