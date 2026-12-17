<script lang="ts">
  import { untrack } from 'svelte'
  import { localized, locale, setLang } from '../lib/i18n.svelte'
  import Icon from '../lib/Icon.svelte'
  import { createDebate, forgetRoom, join, roomExists, saveRoom, savedRooms, type SavedRoom } from '../lib/sync.svelte'

  const T = localized({
    pl: {
      roles: { admin: 'Administrator', marshal: 'Marszałek', judge: 'Sędzia' } as Record<SavedRoom['role'], string>,
      noRoom: 'Nie ma debaty z takim kodem.',
      forgetAdmin: 'To urządzenie zapomni klucz administratora. Wrócisz tylko z linkiem administratora. Usunąć z listy?',
      forget: 'Usunąć tę debatę z listy? Wrócisz do niej z linku z zaproszenia.',
      title: 'Debata oksfordzka',
      lead: 'Zegar, kolejność mówców, karty jury i wyniki debaty na jednym ekranie.',
      newTitle: 'Nowa debata',
      newText: 'Zostaniesz jej administratorem i zaprosisz marszałków, sędziów i publiczność linkami.',
      create: 'Stwórz debatę',
      inviteTitle: 'Mam zaproszenie',
      code: 'Kod z zaproszenia',
      enter: 'Wejdź',
      mine: 'Moje debaty',
      noMotion: 'Debata bez tezy',
      screen: 'Ekran',
      remove: 'Usuń z listy',
      switchLang: 'Switch to English',
    },
    en: {
      roles: { admin: 'Admin', marshal: 'Chair', judge: 'Judge' },
      noRoom: 'There is no debate with this code.',
      forgetAdmin: 'This device will forget the admin key. You can only come back with the admin link. Remove from the list?',
      forget: 'Remove this debate from the list? You can come back with the invite link.',
      title: 'Oxford debate',
      lead: 'Timer, speaking order, jury cards and results of a debate in one place.',
      newTitle: 'New debate',
      newText: 'You become its admin and invite chairs, judges and the audience with links.',
      create: 'Create debate',
      inviteTitle: 'I have an invite',
      code: 'Invite code',
      enter: 'Enter',
      mine: 'My debates',
      noMotion: 'Debate without a motion',
      screen: 'Screen',
      remove: 'Remove from list',
      switchLang: 'Przełącz na polski',
    },
  })
  const other = $derived(locale.lang === 'pl' ? 'en' : 'pl')
  const date = $derived(new Intl.DateTimeFormat(locale.lang === 'pl' ? 'pl-PL' : 'en-GB', { dateStyle: 'medium' }))

  let rooms = $state(savedRooms())
  // The server deletes debates left unused, so drop the ones it no longer has.
  // An unreachable server proves nothing and keeps the list as it is.
  $effect(() => {
    for (const r of untrack(() => rooms)) {
      roomExists(r.room).then((exists) => {
        if (exists !== false) return
        forgetRoom(r.room)
        rooms = savedRooms()
      })
    }
  })
  let creating = $state(false)
  let createError = $state('')
  let code = $state('')
  let joining = $state(false)
  let joinError = $state('')

  async function create() {
    creating = true
    createError = ''
    const r = await createDebate()
    creating = false
    if (!r.ok) {
      createError = r.error
      return
    }
    saveRoom({ room: r.value.id, key: r.value.key, role: 'admin' })
    location.hash = `#/d/${r.value.id}/panel`
  }

  async function enter(e: SubmitEvent) {
    e.preventDefault()
    const key = code.replace(/[\s-]/g, '').toUpperCase()
    joining = true
    joinError = ''
    const r = await join(key)
    joining = false
    if (!r.ok) {
      joinError = r.status === 401 ? T.noRoom : r.error
      return
    }
    saveRoom({ room: r.value.room, key, role: r.value.role, judge: r.value.judge })
    location.hash = `#/d/${r.value.room}/panel`
  }

  function forget(r: SavedRoom) {
    const warn =
      r.role === 'admin'
        ? T.forgetAdmin
        : T.forget
    if (!confirm(warn)) return
    forgetRoom(r.room)
    rooms = savedRooms()
  }
</script>

<main class="home">
  <button class="btn small ghost lang" lang={other} aria-label={T.switchLang} title={T.switchLang} onclick={() => setLang(other)}>
    {other.toUpperCase()}
  </button>
  <img class="mark enter" src="/favicon.svg" alt="" />
  <h1 class="enter">{T.title}</h1>
  <p class="lead enter">{T.lead}</p>

  <div class="choices enter">
    <section class="choice">
      <Icon name="plus" size={28} />
      <strong>{T.newTitle}</strong>
      <span>{T.newText}</span>
      <button class="btn primary" disabled={creating} onclick={create}>{T.create}</button>
      {#if createError}<p class="error" role="alert">{createError}</p>{/if}
    </section>
    <form class="choice" onsubmit={enter}>
      <Icon name="key" size={28} />
      <strong>{T.inviteTitle}</strong>
      <label class="field">
        <span>{T.code}</span>
        <input
          class="input code"
          bind:value={code}
          autocomplete="off"
          autocapitalize="characters"
          spellcheck="false"
          aria-invalid={!!joinError}
          aria-describedby={joinError ? 'join-error' : undefined}
        />
      </label>
      <button class="btn" disabled={joining || !code.trim()}>{T.enter}</button>
      {#if joinError}<p id="join-error" class="error" role="alert">{joinError}</p>{/if}
    </form>
  </div>

  {#if rooms.length}
    <section class="mine enter">
      <h2 class="eyebrow">{T.mine}</h2>
      <ul>
        {#each rooms as r (r.room)}
          <li>
            <a class="open" href="#/d/{r.room}/panel">
              <strong class:placeholder={!r.motion}>{r.motion || T.noMotion}</strong>
              <small>{T.roles[r.role]} · {date.format(r.savedAt)}</small>
            </a>
            {#if r.role !== 'judge'}
              <a class="btn small" href="#/d/{r.room}/ekran" target="_blank" rel="noopener">
                <Icon name="screen" size={16} /> {T.screen}
              </a>
            {/if}
            <button class="btn ghost icon small" aria-label={T.remove} title={T.remove} onclick={() => forget(r)}>
              <Icon name="close" />
            </button>
          </li>
        {/each}
      </ul>
    </section>
  {/if}
</main>

<style>
  .home {
    min-height: 100vh;
    display: grid;
    align-content: center;
    justify-items: center;
    gap: var(--space-4);
    padding: var(--space-6) var(--space-4);
    text-align: center;
  }
  .lang {
    position: absolute;
    top: var(--space-4);
    right: var(--space-4);
  }
  .mark {
    width: 56px;
    height: 56px;
    border-radius: 22%;
    box-shadow: var(--shadow-raised);
  }
  h1 {
    font-family: var(--font-display);
    font-size: clamp(2.2rem, 5vw, 3.6rem);
    letter-spacing: -0.03em;
    line-height: 1.05;
  }
  .lead {
    color: var(--text-muted);
    font-size: 1.1rem;
  }
  .choices {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: var(--space-4);
    width: min(720px, 100%);
    margin-top: var(--space-5);
  }
  .choice {
    display: grid;
    justify-items: start;
    gap: var(--space-2);
    padding: var(--space-5);
    border: 1px solid var(--border);
    border-radius: var(--radius-l);
    background: var(--surface);
    box-shadow: var(--shadow-resting);
    text-align: left;
  }
  .choice .btn,
  .choice .field {
    align-self: end;
    width: 100%;
  }
  .choice .btn {
    margin-top: var(--space-2);
  }
  .code {
    font-family: var(--font-mono);
    letter-spacing: 0.1em;
    text-transform: uppercase;
  }
  .error {
    color: var(--danger);
    font-weight: 550;
    font-size: 0.9rem;
  }
  .mine {
    display: grid;
    gap: var(--space-3);
    width: min(720px, 100%);
    margin-top: var(--space-5);
    text-align: left;
  }
  .mine ul {
    display: grid;
    gap: var(--space-2);
    padding: 0;
    list-style: none;
  }
  .mine li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-2) var(--space-2) var(--space-4);
    border: 1px solid var(--border);
    border-radius: var(--radius-m);
    background: var(--surface);
  }
  .open {
    flex: 1;
    min-width: 0;
    display: grid;
    color: inherit;
    text-decoration: none;
  }
  .open strong {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .open strong.placeholder {
    color: var(--text-muted);
  }
  .open:hover strong {
    text-decoration: underline;
  }
  .open small {
    color: var(--text-muted);
  }
  .mine .btn {
    text-decoration: none;
  }
  .choice strong {
    font-size: 1.15rem;
  }
  .choice > span {
    color: var(--text-muted);
    font-size: 0.95rem;
  }
</style>
