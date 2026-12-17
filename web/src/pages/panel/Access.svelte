<script lang="ts">
  import { copyText } from '../../lib/clipboard'
  import Icon from '../../lib/Icon.svelte'
  import { codesApi, deleteDebate, forgetRoom, inviteLink, session } from '../../lib/sync.svelte'
  import { localized, locale } from '../../lib/i18n.svelte'
  import { formatCode } from '../../lib/timing'
  import { toast } from '../../lib/toast.svelte'
  import type { AccessCode } from '../../lib/types'

  const MAX_CODES = 50
  const date = $derived(
    new Intl.DateTimeFormat(locale.lang === 'en' ? 'en-GB' : 'pl-PL', { dateStyle: 'medium', timeStyle: 'short' }),
  )

  const T = localized({
    pl: {
      yourLinks: 'Twoje linki',
      yourLinksHint:
        'Link administratora otwiera ten panel na innym urządzeniu. Zachowaj go: bez niego nie odzyskasz dostępu do debaty. Link do ekranu możesz dać każdemu, pozwala tylko oglądać.',
      admin: 'Administrator',
      adminHint: 'Pełny dostęp, w tym zaproszenia i usunięcie debaty',
      copied: 'Skopiowano',
      copyLink: 'Kopiuj link',
      screen: 'Ekran dla publiczności',
      screenHint: 'Projektor, telewizor albo telefon widza',
      invites: 'Zaproszenia dla marszałków',
      invitesHint:
        'Każde zaproszenie to osobny kod, który pozwala prowadzić debatę z innego urządzenia: zegar, mówcy, drużyny i wyniki. Sędziowie dostają własne linki w zakładce Jury.',
      forWhom: 'Dla kogo (opcjonalnie)',
      forWhomPlaceholder: 'Np. Marszałek, sala 12',
      create: 'Utwórz zaproszenie',
      retry: 'Spróbuj ponownie',
      loading: 'Wczytywanie…',
      empty: 'Nie ma jeszcze żadnych zaproszeń.',
      noLabel: 'Bez opisu',
      revoke: 'Unieważnij',
      deleteTitle: 'Usuń debatę',
      deleteHint: 'Usuwa wszystko: drużyny, wyniki, karty jury i zaproszenia. Nieużywana debata znika sama po 30 dniach.',
      confirmRevoke: (code: string, label: string) =>
        `Unieważnić kod ${code}${label ? ` (${label})` : ''}? Osoba z tym kodem zostanie wylogowana.`,
      confirmDelete: 'Usunąć tę debatę na zawsze? Ekran, marszałkowie i sędziowie stracą dostęp. Tego nie da się cofnąć.',
    },
    en: {
      yourLinks: 'Your links',
      yourLinksHint:
        'The admin link opens this panel on another device. Keep it: without it you cannot regain access to the debate. You can give the screen link to anyone, it only allows watching.',
      admin: 'Admin',
      adminHint: 'Full access, including invites and deleting the debate',
      copied: 'Copied',
      copyLink: 'Copy link',
      screen: 'Audience screen',
      screenHint: "Projector, TV or a viewer's phone",
      invites: 'Invites for chairs',
      invitesHint:
        'Each invite is a separate code that lets someone run the debate from another device: clock, speakers, teams and results. Judges get their own links in the Jury tab.',
      forWhom: 'For whom (optional)',
      forWhomPlaceholder: 'E.g. Chair, room 12',
      create: 'Create invite',
      retry: 'Try again',
      loading: 'Loading…',
      empty: 'No invites yet.',
      noLabel: 'No label',
      revoke: 'Revoke',
      deleteTitle: 'Delete debate',
      deleteHint: 'Deletes everything: teams, results, jury ballots and invites. An unused debate disappears by itself after 30 days.',
      confirmRevoke: (code: string, label: string) =>
        `Revoke code ${code}${label ? ` (${label})` : ''}? The person using this code will be logged out.`,
      confirmDelete: 'Delete this debate forever? The screen, chairs and judges will lose access. This cannot be undone.',
    },
  })

  let codes = $state<AccessCode[] | null>(null)
  let loadError = $state('')
  let label = $state('')
  let busy = $state(false)
  let copied = $state<string | null>(null)
  let fresh = $state<string | null>(null)

  async function load() {
    const r = await codesApi.list()
    if (r.ok) {
      codes = r.value.filter((c) => c.judge == null)
      loadError = ''
    } else loadError = r.error
  }
  load()

  async function create() {
    busy = true
    const r = await codesApi.create(label.trim())
    busy = false
    if (!r.ok) return toast(r.error)
    codes = [...(codes ?? []), r.value]
    fresh = r.value.code
    label = ''
  }

  async function revoke(c: AccessCode) {
    if (!confirm(T.confirmRevoke(formatCode(c.code), c.label))) return
    const err = await codesApi.revoke(c.code)
    if (err) return toast(err)
    codes = codes?.filter((x) => x.code !== c.code) ?? null
  }

  const screenLink = `${location.origin}/#/d/${session.room}/ekran`

  let copyTimer: ReturnType<typeof setTimeout> | undefined
  /** `id` marks which button shows the confirmation. */
  async function copy(id: string, text: string) {
    if (!(await copyText(text))) return
    copied = id
    clearTimeout(copyTimer)
    copyTimer = setTimeout(() => (copied = null), 2000)
  }
  $effect(() => () => clearTimeout(copyTimer))

  let deleting = $state(false)
  async function remove() {
    if (!confirm(T.confirmDelete)) return
    deleting = true
    const err = await deleteDebate()
    deleting = false
    if (err) return toast(err)
    forgetRoom(session.room)
    location.hash = '#/'
  }
</script>

<div class="access">
  <section class="card">
    <div>
      <h2 class="eyebrow">{T.yourLinks}</h2>
      <p class="hint">
        {T.yourLinksHint}
      </p>
    </div>
    <ul class="codes">
      <li>
        <Icon name="key" size={18} />
        <span class="txt">
          <strong>{T.admin}</strong>
          <small>{T.adminHint}</small>
        </span>
        <button class="btn small" onclick={() => copy('admin', inviteLink(session.room, session.key))}>
          <Icon name={copied === 'admin' ? 'check' : 'copy'} size={16} />
          {copied === 'admin' ? T.copied : T.copyLink}
        </button>
      </li>
      <li>
        <Icon name="screen" size={18} />
        <span class="txt">
          <strong>{T.screen}</strong>
          <small>{T.screenHint}</small>
        </span>
        <button class="btn small" onclick={() => copy('screen', screenLink)}>
          <Icon name={copied === 'screen' ? 'check' : 'copy'} size={16} />
          {copied === 'screen' ? T.copied : T.copyLink}
        </button>
      </li>
    </ul>
  </section>

  <section class="card">
    <div>
      <h2 class="eyebrow">{T.invites}</h2>
      <p class="hint">
        {T.invitesHint}
      </p>
    </div>
    <form
      class="create"
      onsubmit={(e) => {
        e.preventDefault()
        create()
      }}
    >
      <label class="field grow">
        <span>{T.forWhom}</span>
        <input class="input" bind:value={label} maxlength="60" placeholder={T.forWhomPlaceholder} />
      </label>
      <button class="btn primary" disabled={busy || (codes?.length ?? 0) >= MAX_CODES}>
        <Icon name="plus" size={18} /> {T.create}
      </button>
    </form>

    {#if loadError}
      <p class="error" role="alert">{loadError} <button class="btn small" onclick={load}>{T.retry}</button></p>
    {:else if !codes}
      <p class="hint">{T.loading}</p>
    {:else if codes.length === 0}
      <p class="empty">{T.empty}</p>
    {:else}
      <ul class="codes">
        {#each codes as c (c.code)}
          <li class:fresh={fresh === c.code}>
            <Icon name="key" size={18} />
            <span class="txt">
              <code>{formatCode(c.code)}</code>
              <small>{c.label || T.noLabel} · {date.format(c.createdAt)}</small>
            </span>
            <button class="btn small" onclick={() => copy(c.code, inviteLink(session.room, c.code))}>
              <Icon name={copied === c.code ? 'check' : 'copy'} size={16} />
              {copied === c.code ? T.copied : T.copyLink}
            </button>
            <button class="btn small danger" onclick={() => revoke(c)}>{T.revoke}</button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <section class="card">
    <div>
      <h2 class="eyebrow">{T.deleteTitle}</h2>
      <p class="hint">{T.deleteHint}</p>
    </div>
    <div>
      <button class="btn danger" disabled={deleting} onclick={remove}>{T.deleteTitle}</button>
    </div>
  </section>
</div>

<style>
  .access {
    display: grid;
    gap: var(--space-4);
    padding: var(--space-5);
    max-width: 900px;
    width: 100%;
    margin: 0 auto;
  }
  .hint,
  .empty {
    margin-top: var(--space-1);
    font-size: 0.9rem;
    color: var(--text-muted);
  }
  .create {
    display: flex;
    align-items: flex-end;
    gap: var(--space-3);
  }
  .grow {
    flex: 1;
    min-width: 0;
  }
  .error {
    color: var(--danger);
    font-weight: 550;
  }
  .codes {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    gap: var(--space-2);
  }
  .codes li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border: 1px solid var(--border);
    border-radius: var(--radius-m);
    color: var(--text-muted);
    transition: border-color var(--duration-standard) ease;
  }
  .codes li.fresh {
    border-color: var(--ok);
  }
  .txt {
    flex: 1;
    min-width: 0;
    display: grid;
    color: var(--text);
  }
  code {
    font-family: var(--font-mono);
    font-size: 1.1rem;
    font-weight: 600;
    letter-spacing: 0.08em;
  }
  small {
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  @media (max-width: 640px) {
    .create,
    .codes li {
      flex-wrap: wrap;
    }
  }
</style>
