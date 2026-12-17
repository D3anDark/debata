<script lang="ts">
  import { onDestroy, untrack } from 'svelte'
  import { localized, locale, setLang } from '../lib/i18n.svelte'
  import Icon from '../lib/Icon.svelte'
  import { forgetRoom, rememberMotion, roomExists, saveRoom, savedRooms, session, Sync, whoAmI } from '../lib/sync.svelte'
  import { toasts } from '../lib/toast.svelte'
  import type { Role } from '../lib/types'
  import JudgeView from './JudgeView.svelte'
  import Access from './panel/Access.svelte'
  import Jury from './panel/Jury.svelte'
  import Live from './panel/Live.svelte'
  import Results from './panel/Results.svelte'
  import Setup from './panel/Setup.svelte'
  import Teams from './panel/Teams.svelte'

  type Tab = 'live' | 'teams' | 'setup' | 'jury' | 'results' | 'access'
  const TABS: { id: Tab; admin?: true }[] = [
    { id: 'live' },
    { id: 'teams' },
    { id: 'setup' },
    { id: 'jury' },
    { id: 'results' },
    { id: 'access', admin: true },
  ]

  const T = localized({
    pl: {
      tabs: { live: 'Prowadzenie', teams: 'Drużyny', setup: 'Ustawienia', jury: 'Jury', results: 'Wyniki', access: 'Zaproszenia' } as Record<Tab, string>,
      badCode: 'Nieprawidłowy kod dostępu.',
      leaveAdmin: 'To urządzenie zapomni klucz administratora. Wrócisz tylko z linkiem z zakładki Zaproszenia. Wylogować?',
      revoked: 'Kod dostępu został unieważniony.',
      checking: 'Sprawdzanie dostępu…',
      missingTitle: 'Nie ma takiej debaty',
      missingText: 'Mogła zostać usunięta przez organizatora albo link jest niepełny.',
      home: 'Strona główna',
      loginTitle: 'Wejście do debaty',
      loginText: 'Wpisz kod z zaproszenia od organizatora.',
      code: 'Kod dostępu',
      enter: 'Wejdź',
      toScreen: 'Przejdź do ekranu dla publiczności',
      brand: 'Debata oksfordzka',
      admin: 'Administrator',
      marshal: 'Marszałek',
      offline: 'Brak połączenia, ponawiam…',
      sections: 'Sekcje panelu',
      openScreen: 'Otwórz ekran',
      logout: 'Wyloguj',
      connecting: 'Łączenie z serwerem…',
      switchLang: 'Switch to English',
    },
    en: {
      tabs: { live: 'Run', teams: 'Teams', setup: 'Settings', jury: 'Jury', results: 'Results', access: 'Invites' },
      badCode: 'Invalid access code.',
      leaveAdmin: 'This device will forget the admin key. You can only come back with the link from the Invites tab. Log out?',
      revoked: 'The access code has been revoked.',
      checking: 'Checking access…',
      missingTitle: 'No such debate',
      missingText: 'It may have been deleted by the organizer, or the link is incomplete.',
      home: 'Home',
      loginTitle: 'Join the debate',
      loginText: "Enter the code from the organizer's invite.",
      code: 'Access code',
      enter: 'Enter',
      toScreen: 'Go to the audience screen',
      brand: 'Oxford debate',
      admin: 'Admin',
      marshal: 'Chair',
      offline: 'No connection, retrying…',
      sections: 'Panel sections',
      openScreen: 'Open screen',
      logout: 'Log out',
      connecting: 'Connecting to the server…',
      switchLang: 'Przełącz na polski',
    },
  })

  const other = $derived(locale.lang === 'pl' ? 'en' : 'pl')

  let { room, initialKey }: { room: string; initialKey: string | null } = $props()

  let auth = $state<'checking' | 'ok' | 'login' | 'missing'>('checking')
  let role = $state<Role>('marshal')
  let judgeId = $state<number | null>(null)
  let keyInput = $state('')
  let loginError = $state('')
  let tab = $state<Tab>('live')
  let sync = $state<Sync | null>(null)
  const tabs = $derived(TABS.filter((t) => !t.admin || role === 'admin'))

  // One pill under the tabs slides to the active one. ResizeObserver keeps it
  // fitted when the label changes width (language switch, late web font).
  let nav = $state<HTMLElement>()
  let pill = $state<{ x: number; y: number; w: number; h: number } | null>(null)
  $effect(() => {
    void tab
    const el = nav?.querySelector<HTMLElement>('.tab[aria-current="page"]')
    if (!el) return
    const place = () => (pill = { x: el.offsetLeft, y: el.offsetTop, w: el.offsetWidth, h: el.offsetHeight })
    const observer = new ResizeObserver(place)
    observer.observe(el)
    return () => observer.disconnect()
  })

  async function login(input: string, silent = false) {
    loginError = ''
    const key = input.replace(/[\s-]/g, '').toUpperCase()
    if (!key) {
      auth = (await roomExists(room)) === false ? 'missing' : 'login'
      return
    }
    const r = await whoAmI(room, key)
    if (r.ok) {
      saveRoom({ room, key, role: r.value.role, judge: r.value.judge })
      session.room = room
      session.key = key
      session.lost = false
      role = r.value.role
      judgeId = r.value.judge ?? null
      auth = 'ok'
      sync ??= new Sync(room, key)
      return
    }
    if (r.status === 404) {
      forgetRoom(room)
      auth = 'missing'
      return
    }
    auth = 'login'
    if (!silent || r.status !== 401) {
      loginError = r.status === 401 ? T.badCode : r.error
    }
  }

  function logout(reason = '') {
    forgetRoom(room)
    session.key = ''
    sync?.close()
    sync = null
    keyInput = ''
    tab = 'live'
    auth = 'login'
    loginError = reason
  }

  function leave() {
    if (
      role === 'admin' &&
      !confirm(T.leaveAdmin)
    )
      return
    logout()
  }

  // The admin revoked this code while the panel was open.
  $effect(() => {
    if (session.lost && auth === 'ok') untrack(() => logout(T.revoked))
  })

  $effect(() => {
    const motion = sync?.snap?.motion
    if (motion !== undefined) rememberMotion(room, motion)
  })

  // The debate was deleted while the panel was open.
  $effect(() => {
    if (sync?.missing) untrack(() => {
      forgetRoom(room)
      auth = 'missing'
    })
  })

  untrack(() => login(initialKey ?? savedRooms().find((r) => r.room === room)?.key ?? '', true))
  onDestroy(() => sync?.close())
</script>

{#if auth === 'checking'}
  <p class="center-note">{T.checking}</p>
{:else if auth === 'missing'}
  <main class="login">
    <div class="box">
      <h1>{T.missingTitle}</h1>
      <p>{T.missingText}</p>
      <a class="btn primary home-link" href="#/">{T.home}</a>
    </div>
  </main>
{:else if auth === 'login' || !sync}
  <main class="login">
    <form
      onsubmit={(e) => {
        e.preventDefault()
        login(keyInput)
      }}
    >
      <img class="mark" src="/favicon.svg" alt="" />
      <h1>{T.loginTitle}</h1>
      <p>{T.loginText}</p>
      <label class="field">
        <span>{T.code}</span>
        <!-- svelte-ignore a11y_autofocus -->
        <input
          class="input"
          bind:value={keyInput}
          autocomplete="off"
          autocapitalize="characters"
          spellcheck="false"
          autofocus
          aria-invalid={!!loginError}
          aria-describedby={loginError ? 'login-error' : undefined}
        />
      </label>
      {#if loginError}<p id="login-error" class="error" role="alert">{loginError}</p>{/if}
      <button class="btn primary" disabled={!keyInput.trim()}>{T.enter}</button>
      <a href="#/d/{room}/ekran">{T.toScreen}</a>
    </form>
  </main>
{:else if role === 'judge'}
  <JudgeView {sync} {judgeId} onlogout={() => logout()} />
{:else}
  <div class="panel">
    <header>
      <div class="brand">
        <img class="mark" src="/favicon.svg" alt="" />
        <span class="brand-txt">
          <strong>{T.brand}</strong>
          <span class="status" class:on={sync.connected} role="status">
            <i></i>{sync.connected ? (role === 'admin' ? T.admin : T.marshal) : T.offline}
          </span>
        </span>
      </div>
      <nav aria-label={T.sections} bind:this={nav}>
        {#if pill}
          <span
            class="pill"
            aria-hidden="true"
            style:transform="translate({pill.x}px, {pill.y}px)"
            style:width="{pill.w}px"
            style:height="{pill.h}px"
          ></span>
        {/if}
        {#each tabs as t (t.id)}
          <button class="tab" aria-current={tab === t.id ? 'page' : undefined} onclick={() => (tab = t.id)}>
            {T.tabs[t.id]}
          </button>
        {/each}
      </nav>
      <div class="actions">
        <a class="btn small" href="#/d/{room}/ekran" target="_blank" rel="noopener">
          <Icon name="screen" size={18} /> {T.openScreen}
        </a>
        <button class="btn small ghost" lang={other} aria-label={T.switchLang} title={T.switchLang} onclick={() => setLang(other)}>
          {other.toUpperCase()}
        </button>
        <button class="btn small ghost" onclick={leave}>{T.logout}</button>
      </div>
    </header>

    {#if !sync.snap}
      <p class="center-note">{T.connecting}</p>
    {:else if tab === 'live'}
      <Live {sync} snap={sync.snap} />
    {:else if tab === 'teams'}
      <Teams {sync} snap={sync.snap} />
    {:else if tab === 'setup'}
      <Setup snap={sync.snap} />
    {:else if tab === 'jury'}
      <Jury snap={sync.snap} admin={role === 'admin'} />
    {:else if tab === 'results'}
      <Results snap={sync.snap} />
    {:else}
      <Access />
    {/if}
  </div>
{/if}

<div class="toasts" aria-live="assertive">
  {#each toasts as t (t.id)}
    <div class="toast" role="alert">{t.text}</div>
  {/each}
</div>

<style>
  .center-note {
    padding: var(--space-8);
    text-align: center;
    color: var(--text-muted);
  }
  .login {
    min-height: 100vh;
    display: grid;
    place-items: center;
    padding: var(--space-5);
  }
  .login form,
  .login .box {
    width: min(400px, 100%);
    display: grid;
    gap: var(--space-4);
    padding: var(--space-6);
    border: 1px solid var(--border);
    border-radius: var(--radius-l);
    background: var(--surface);
    box-shadow: var(--shadow-raised);
  }
  .login h1 {
    font-family: var(--font-display);
    font-size: 1.6rem;
    letter-spacing: -0.02em;
  }
  .mark {
    width: 44px;
    height: 44px;
  }
  .login p {
    color: var(--text-muted);
  }
  .login form a {
    color: var(--text-muted);
    font-size: 0.9rem;
    text-align: center;
  }
  .login input {
    font-family: var(--font-mono);
    letter-spacing: 0.1em;
    text-transform: uppercase;
  }
  .home-link {
    text-decoration: none;
  }
  .error {
    color: var(--danger);
    font-weight: 550;
  }

  .panel {
    min-height: 100vh;
    display: flex;
    flex-direction: column;
  }
  header {
    position: sticky;
    top: 0;
    z-index: var(--z-overlay);
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-3) var(--space-5);
    padding: var(--space-3) var(--space-5);
    border-bottom: 1px solid var(--border);
    background: color-mix(in oklab, var(--surface) 88%, transparent);
    backdrop-filter: blur(12px);
  }
  .brand {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }
  .brand .mark {
    width: 34px;
    height: 34px;
  }
  .brand-txt {
    display: grid;
    line-height: 1.25;
  }
  .status {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 0.8rem;
    color: var(--danger);
  }
  .status i {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: currentColor;
  }
  .status.on {
    color: var(--text-muted);
  }
  .status.on i {
    background: var(--ok);
  }
  nav {
    position: relative;
    display: flex;
    gap: var(--space-1);
    max-width: 100%;
    overflow-x: auto;
    scrollbar-width: none;
    padding: var(--space-1);
    border-radius: var(--radius-m);
    background: var(--surface-2);
  }
  .pill {
    position: absolute;
    top: 0;
    left: 0;
    border-radius: var(--radius-s);
    background: var(--surface);
    box-shadow: var(--shadow-resting), 0 0 0 1px var(--border);
    transition:
      transform 280ms var(--ease-out),
      width 280ms var(--ease-out);
  }
  .tab {
    position: relative;
    transition: color var(--duration-fast) ease;
    flex: none;
    white-space: nowrap;
    min-height: 36px;
    padding: 0 var(--space-4);
    border: 0;
    border-radius: var(--radius-s);
    background: transparent;
    font-weight: 550;
    color: var(--text-muted);
    cursor: pointer;
  }
  .tab:hover {
    color: var(--text);
  }
  .tab[aria-current='page'] {
    color: var(--text);
  }
  .actions {
    display: flex;
    gap: var(--space-2);
    margin-left: auto;
  }
  .actions a {
    text-decoration: none;
  }

  .toasts {
    position: fixed;
    left: 50%;
    bottom: var(--space-5);
    z-index: var(--z-toast);
    transform: translateX(-50%);
    display: grid;
    gap: var(--space-2);
    width: min(520px, calc(100% - 2 * var(--space-4)));
  }
  .toast {
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius-m);
    background: var(--danger);
    color: #fff;
    font-weight: 550;
    box-shadow: var(--shadow-floating);
    animation: toast-in 180ms var(--ease-out);
  }
  @keyframes toast-in {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .toast {
      animation: none;
    }
    .pill,
    .tab {
      transition: none;
    }
  }
</style>
