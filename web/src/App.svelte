<script lang="ts">
  import { locale } from './lib/i18n.svelte'
  import Display from './pages/Display.svelte'
  import Home from './pages/Home.svelte'
  import Panel from './pages/Panel.svelte'

  const ROOM_ROUTE = /^\/d\/([0-9A-Z]{8})\/(ekran|panel)$/

  function parse() {
    const [path, query = ''] = location.hash.replace(/^#/, '').split('?')
    const m = ROOM_ROUTE.exec(path ?? '')
    return {
      path: path || '/',
      room: m?.[1] ?? '',
      page: m?.[2] ?? '',
      key: new URLSearchParams(query).get('klucz'),
      preview: new URLSearchParams(query).has('podglad'),
    }
  }

  let route = $state(parse())

  // The key travels in the fragment so it never reaches server logs; drop it
  // from the address bar once read so it is not left on screen or in history.
  function consumeKey() {
    if (route.key) history.replaceState(null, '', `#${route.path}`)
  }
  consumeKey()

  $effect(() => {
    const onHash = () => {
      route = parse()
      consumeKey()
    }
    window.addEventListener('hashchange', onHash)
    return () => window.removeEventListener('hashchange', onHash)
  })

  $effect(() => {
    const name = locale.lang === 'pl' ? 'Debata oksfordzka' : 'Oxford debate'
    const page = route.page === 'ekran' ? (locale.lang === 'pl' ? 'Ekran' : 'Screen') : route.page === 'panel' ? 'Panel' : ''
    document.title = page ? `${page} · ${name}` : name
  })
</script>

{#if route.page === 'ekran'}
  {#key route.room}
    <Display room={route.room} preview={route.preview} />
  {/key}
{:else if route.page === 'panel'}
  {#key `${route.room}|${route.key}`}
    <Panel room={route.room} initialKey={route.key} />
  {/key}
{:else}
  <Home />
{/if}
