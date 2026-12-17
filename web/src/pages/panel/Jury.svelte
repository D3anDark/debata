<script lang="ts">
  import { copyText } from '../../lib/clipboard'
  import Icon from '../../lib/Icon.svelte'
  import JuryCard from '../../lib/JuryCard.svelte'
  import QrCode from '../../lib/QrCode.svelte'
  import { codesApi, inviteLink, session } from '../../lib/sync.svelte'
  import { localized } from '../../lib/i18n.svelte'
  import { sideTeams } from '../../lib/timing'
  import { run, toast } from '../../lib/toast.svelte'
  import type { Judge, JuryMode, Side, Snapshot, Verdict } from '../../lib/types'

  /** Only the admin may hand out judge links. */
  let { snap, admin }: { snap: Snapshot; admin: boolean } = $props()

  const MAX_JUDGES = 15
  const SIDES: Side[] = [0, 1]
  const MODES: JuryMode[] = ['vote', 'simple', 'advanced']

  const T = localized({
    pl: {
      modes: {
        vote: { label: 'Bardzo prosty', hint: 'Każdy sędzia wskazuje tylko zwycięzcę.' },
        simple: {
          label: 'Prosty',
          hint: 'Ocena drużyn w 5 kategoriach po 0 do 10 pkt, bez ocen mówców. Wygrywa strona z większą sumą punktów.',
        },
        advanced: {
          label: 'Zaawansowany',
          hint: 'Pełna karta: ocena każdego mówcy i drużyny. Wygrywa strona z większą sumą punktów.',
        },
      } as Record<JuryMode, { label: string; hint: string }>,
      confirmRemove: (name: string) => `Usunąć sędziego ${name} razem z kartą? Jego link przestanie działać.`,
      wins: (team: string) => `Wygrywa ${team}`,
      draw: 'Remis',
      mode: 'Tryb oceniania',
      judges: 'Sędziowie',
      addJudges: 'Dodaj sędziów, by zbierać ich oceny.',
      linksHint: 'Każdy sędzia może dostać własny link albo zeskanować kod QR i wypełniać kartę na swoim telefonie. Ustawień debaty nie zmieni.',
      undecided: 'Brak decyzji',
      copyLinkFor: (name: string) => `Kopiuj link dla sędziego ${name}`,
      copyLink: 'Kopiuj link dla sędziego',
      qrFor: (name: string) => `Pokaż kod QR dla sędziego ${name}`,
      qr: 'Kod QR dla sędziego',
      qrTitle: 'Karta sędziego',
      qrHint: 'Niech sędzia zeskanuje kod aparatem telefonu. Otworzy się jego karta.',
      qrAlt: (name: string) => `Kod QR z linkiem dla sędziego ${name}`,
      qrOf: (n: number, total: number) => `${n} z ${total}`,
      prevJudge: 'Poprzedni sędzia',
      nextJudge: 'Następny sędzia',
      close: 'Zamknij',
      removeJudge: (name: string) => `Usuń sędziego ${name}`,
      judgeName: 'Imię sędziego',
      add: 'Dodaj',
      verdict: 'Werdykt jury',
      noJudges: 'Brak sędziów.',
      avg: (points: string) => `śr. ${points} pkt`,
      votes: (cast: number, judges: number) => `Głosy ${cast} z ${judges} sędziów.`,
      verdictSet: 'Werdykt ustawiony',
      setVerdict: 'Ustaw werdykt według jury',
      pick: 'Wybierz lub dodaj sędziego, by wypełnić kartę.',
    },
    en: {
      modes: {
        vote: { label: 'Very simple', hint: 'Each judge only picks the winner.' },
        simple: {
          label: 'Simple',
          hint: 'Teams are scored in 5 categories, 0 to 10 points each, with no speaker scores. The side with more points wins.',
        },
        advanced: {
          label: 'Advanced',
          hint: 'Full ballot: every speaker and both teams are scored. The side with more points wins.',
        },
      },
      confirmRemove: (name: string) => `Remove judge ${name} along with their ballot? Their link will stop working.`,
      wins: (team: string) => `${team} wins`,
      draw: 'Draw',
      mode: 'Scoring mode',
      judges: 'Judges',
      addJudges: 'Add judges to collect their scores.',
      linksHint: 'Each judge can get their own link or scan a QR code and fill in the ballot on their phone. They cannot change the debate settings.',
      undecided: 'No decision',
      copyLinkFor: (name: string) => `Copy link for judge ${name}`,
      copyLink: 'Copy link for judge',
      qrFor: (name: string) => `Show QR code for judge ${name}`,
      qr: 'QR code for judge',
      qrTitle: "Judge's ballot",
      qrHint: 'Have the judge scan the code with their phone camera. It opens their ballot.',
      qrAlt: (name: string) => `QR code with the link for judge ${name}`,
      qrOf: (n: number, total: number) => `${n} of ${total}`,
      prevJudge: 'Previous judge',
      nextJudge: 'Next judge',
      close: 'Close',
      removeJudge: (name: string) => `Remove judge ${name}`,
      judgeName: "Judge's name",
      add: 'Add',
      verdict: 'Jury verdict',
      noJudges: 'No judges.',
      avg: (points: string) => `avg. ${points} pts`,
      votes: (cast: number, judges: number) => `${cast} of ${judges} ${judges === 1 ? 'judge has' : 'judges have'} voted.`,
      verdictSet: 'Verdict set',
      setVerdict: 'Set verdict from jury',
      pick: 'Select or add a judge to fill in the ballot.',
    },
  })

  const teams = $derived(sideTeams(snap))
  const jury = $derived(snap.jury ?? { mode: 'vote' as JuryMode, judges: [] })
  const result = $derived(snap.juryResult)

  let selectedId = $state<number | null>(null)
  const judge = $derived(jury.judges.find((j) => j.id === selectedId) ?? jury.judges[0])

  let newName = $state('')
  /** Judge ids before an add, to select the new judge once its snapshot arrives. */
  let pendingSelect = $state<Set<number> | null>(null)

  async function addJudge(e: SubmitEvent) {
    e.preventDefault()
    const before = new Set(jury.judges.map((j) => j.id))
    if (await run({ type: 'saveJudge', id: null, name: newName })) {
      newName = ''
      pendingSelect = before
    }
  }
  $effect(() => {
    const before = pendingSelect
    if (!before) return
    const added = jury.judges.find((j) => !before.has(j.id))
    if (added) {
      selectedId = added.id
      pendingSelect = null
    }
  })

  function removeJudge(id: number, name: string) {
    if (confirm(T.confirmRemove(name))) run({ type: 'deleteJudge', id })
  }

  let copied = $state<number | null>(null)
  let copyTimer: ReturnType<typeof setTimeout> | undefined
  /** The server hands back the judge's existing code, so the link stays the same on every copy. */
  async function copyJudgeLink(j: Judge) {
    const r = await codesApi.create(j.name, j.id)
    if (!r.ok) return toast(r.error)
    if (!(await copyText(inviteLink(session.room, r.value.code)))) return
    copied = j.id
    clearTimeout(copyTimer)
    copyTimer = setTimeout(() => (copied = null), 2000)
  }
  $effect(() => () => clearTimeout(copyTimer))

  let qrDialog = $state<HTMLDialogElement>()
  let qrJudge = $state<number | null>(null)
  let qrLink = $state<string | null>(null)
  const qrIndex = $derived(jury.judges.findIndex((j) => j.id === qrJudge))

  /** Ignores a reply for a judge the dialog has already moved past. */
  async function showQr(j: Judge) {
    qrJudge = j.id
    qrLink = null
    if (!qrDialog?.open) qrDialog?.showModal()
    const r = await codesApi.create(j.name, j.id)
    if (qrJudge !== j.id) return
    if (!r.ok) {
      qrDialog?.close()
      return toast(r.error)
    }
    qrLink = inviteLink(session.room, r.value.code)
  }
  function stepQr(by: number) {
    const n = jury.judges.length
    if (n > 1 && qrIndex >= 0) showQr(jury.judges[(qrIndex + by + n) % n])
  }
  function qrKey(e: KeyboardEvent) {
    if (e.key === 'ArrowLeft') stepQr(-1)
    else if (e.key === 'ArrowRight') stepQr(1)
  }
  $effect(() => {
    if (qrJudge !== null && qrIndex < 0) qrDialog?.close()
  })

  const juryVerdict = $derived.by((): Verdict | null => {
    if (!result || result.votes[0] + result.votes[1] === 0) return null
    const [p, o] = result.votes
    return p > o ? 'proposition' : o > p ? 'opposition' : 'draw'
  })
  const VERDICT_LABEL = $derived<Record<Verdict, string>>({
    proposition: T.wins(teams[0].name),
    opposition: T.wins(teams[1].name),
    draw: T.draw,
  })
</script>

<div class="jury">
  <aside class="col">
    <section class="card">
      <h2>{T.mode}</h2>
      <div class="segmented modes" role="radiogroup" aria-label={T.mode}>
        {#each MODES as m (m)}
          <button role="radio" aria-checked={jury.mode === m} onclick={() => run({ type: 'setJuryMode', mode: m })}>
            {T.modes[m].label}
          </button>
        {/each}
      </div>
      <p class="hint">{T.modes[jury.mode]?.hint}</p>
    </section>

    <section class="card">
      <h2>{T.judges}</h2>
      {#if jury.judges.length === 0}
        <p class="hint">{T.addJudges}</p>
      {:else}
        {#if admin}
          <p class="hint">{T.linksHint}</p>
        {/if}
        <ul class="judges">
          {#each jury.judges as j (j.id)}
            {@const r = result?.judges.find((x) => x.id === j.id)}
            <li>
              <button class="judge" aria-current={judge?.id === j.id ? 'true' : undefined} onclick={() => (selectedId = j.id)}>
                <span class="name">{j.name}</span>
                {#if r?.winner != null}
                  <span class="pick side-{r.winner}">{teams[r.winner].name}</span>
                {:else}
                  <span class="pick pending">{T.undecided}</span>
                {/if}
              </button>
              {#if admin}
                <button
                  class="btn ghost icon small"
                  aria-label={T.copyLinkFor(j.name)}
                  title={T.copyLink}
                  onclick={() => copyJudgeLink(j)}
                >
                  <Icon name={copied === j.id ? 'check' : 'copy'} />
                </button>
                <button class="btn ghost icon small" aria-label={T.qrFor(j.name)} title={T.qr} onclick={() => showQr(j)}>
                  <Icon name="qr" />
                </button>
              {/if}
              <button class="btn ghost icon small" aria-label={T.removeJudge(j.name)} onclick={() => removeJudge(j.id, j.name)}>
                <Icon name="trash" />
              </button>
            </li>
          {/each}
        </ul>
      {/if}
      {#if jury.judges.length < MAX_JUDGES}
        <form class="add" onsubmit={addJudge}>
          <input class="input" placeholder={T.judgeName} maxlength="60" aria-label={T.judgeName} bind:value={newName} />
          <button class="btn" disabled={!newName.trim()}><Icon name="plus" />{T.add}</button>
        </form>
      {/if}
    </section>

    <section class="card">
      <h2>{T.verdict}</h2>
      {#if !result || result.judges.length === 0}
        <p class="hint">{T.noJudges}</p>
      {:else}
        <div class="votes">
          {#each SIDES as s (s)}
            <div class="vote side-{s}">
              <span class="count">{result.votes[s]}</span>
              <span class="who">{teams[s].name}</span>
              {#if result.points}
                <span class="avg">{T.avg(result.points[s].toFixed(1))}</span>
              {/if}
            </div>
          {/each}
        </div>
        <p class="hint">
          {T.votes(result.votes[0] + result.votes[1], result.judges.length)}
          {#if juryVerdict}{VERDICT_LABEL[juryVerdict]}.{/if}
        </p>
        <button
          class="btn primary"
          disabled={!juryVerdict || snap.verdict === juryVerdict}
          onclick={() => juryVerdict && run({ type: 'setVerdict', verdict: juryVerdict })}
        >
          {snap.verdict && snap.verdict === juryVerdict ? T.verdictSet : T.setVerdict}
        </button>
      {/if}
    </section>
  </aside>

  <section class="card sheet">
    {#if judge}
      <JuryCard {snap} {judge} renamable />
    {:else}
      <p class="hint">{T.pick}</p>
    {/if}
  </section>
</div>

<dialog bind:this={qrDialog} class="qr" onclose={() => (qrJudge = null)} onkeydown={qrKey} aria-labelledby="qr-title">
  {#if qrIndex >= 0}
    {@const j = jury.judges[qrIndex]}
    <div class="qr-body">
      <div>
        <p class="eyebrow" id="qr-title">{T.qrTitle}</p>
        <h3>{j.name}</h3>
      </div>
      <div class="qr-code">
        {#if qrLink}
          <QrCode text={qrLink} label={T.qrAlt(j.name)} />
        {/if}
      </div>
      <p class="hint">{T.qrHint}</p>
      <div class="qr-actions">
        {#if jury.judges.length > 1}
          <button class="btn icon" aria-label={T.prevJudge} title={T.prevJudge} onclick={() => stepQr(-1)}>
            <Icon name="prev" />
          </button>
          <span class="qr-count">{T.qrOf(qrIndex + 1, jury.judges.length)}</span>
          <button class="btn icon" aria-label={T.nextJudge} title={T.nextJudge} onclick={() => stepQr(1)}>
            <Icon name="next" />
          </button>
        {/if}
        <button class="btn primary close" onclick={() => qrDialog?.close()}>{T.close}</button>
      </div>
    </div>
  {/if}
</dialog>

<style>
  .qr {
    width: min(420px, calc(100% - 2 * var(--space-4)));
    padding: 0;
    border: 1px solid var(--border);
    border-radius: var(--radius-l);
    background: var(--surface);
    color: var(--text);
    box-shadow: var(--shadow-floating);
    outline: none;
  }
  .qr::backdrop {
    background: oklch(0% 0 0 / 0.35);
  }
  .qr[open],
  .qr[open]::backdrop {
    animation: fade var(--duration-standard) ease;
  }
  .qr-body {
    display: grid;
    gap: var(--space-4);
    padding: var(--space-5);
    text-align: center;
  }
  .qr-body h3 {
    font-size: 1.5rem;
    overflow-wrap: anywhere;
  }
  .qr-code {
    aspect-ratio: 1;
    width: min(100%, 320px);
    margin: 0 auto;
    border-radius: var(--radius-m);
    background: var(--surface-2);
  }
  .qr-actions {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .qr-count {
    min-width: 4em;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }
  .qr-actions .close {
    margin-left: auto;
  }
  @media (prefers-reduced-motion: reduce) {
    .qr[open],
    .qr[open]::backdrop {
      animation: none;
    }
  }
  .modes {
    flex-direction: column;
  }
  .jury {
    display: grid;
    grid-template-columns: minmax(280px, 360px) 1fr;
    gap: var(--space-5);
    padding: var(--space-5);
    align-items: start;
    max-width: 1500px;
    width: 100%;
    margin: 0 auto;
  }
  .col {
    display: grid;
    gap: var(--space-5);
  }
  h2 {
    font-size: 0.8rem;
    font-weight: 650;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-muted);
  }
  .hint {
    font-size: 0.875rem;
    color: var(--text-muted);
  }

  .judges {
    display: grid;
    gap: var(--space-1);
    padding: 0;
    list-style: none;
  }
  .judges li {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }
  .judge {
    flex: 1;
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--space-2);
    min-height: 40px;
    padding: 0 var(--space-3);
    border: 1px solid transparent;
    border-radius: var(--radius-s);
    background: transparent;
    color: var(--text);
    text-align: left;
    cursor: pointer;
  }
  .judge:hover {
    background: var(--surface-2);
  }
  .judge[aria-current='true'] {
    border-color: var(--border-strong);
    background: var(--surface-2);
  }
  .name {
    font-weight: 550;
  }
  .pick {
    font-size: 0.8rem;
    font-weight: 600;
    color: var(--side);
  }
  .pick.pending {
    color: var(--text-muted);
    font-weight: 500;
  }
  .add {
    display: flex;
    gap: var(--space-2);
  }
  .add .input {
    flex: 1;
    min-width: 0;
  }

  .votes {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-2);
  }
  .vote {
    display: grid;
    gap: 2px;
    padding: var(--space-3);
    border-radius: var(--radius-m);
    background: var(--side-soft);
  }
  .count {
    font-family: var(--font-display);
    font-size: 2rem;
    font-weight: 700;
    line-height: 1;
    color: var(--side);
    font-variant-numeric: tabular-nums;
  }
  .who {
    font-weight: 600;
  }
  .avg {
    font-size: 0.8rem;
    color: var(--text-muted);
  }

  .sheet {
    display: grid;
    gap: var(--space-5);
  }

  @media (max-width: 960px) {
    .jury {
      grid-template-columns: 1fr;
      padding: var(--space-3);
    }
  }
</style>
