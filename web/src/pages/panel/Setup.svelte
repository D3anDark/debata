<script lang="ts">
  import { untrack } from 'svelte'
  import ClockInput from '../../lib/ClockInput.svelte'
  import { LANG_NAME, LANGS, localized } from '../../lib/i18n.svelte'
  import { speakerName, turnRole } from '../../lib/timing'
  import { run } from '../../lib/toast.svelte'
  import type { Settings, Snapshot } from '../../lib/types'

  let { snap }: { snap: Snapshot } = $props()

  interface Draft {
    motion: string
    settings: Settings
  }

  const fromServer = (): Draft =>
    structuredClone({ motion: snap.motion, settings: snap.settings })

  const initial = fromServer()
  let draft = $state<Draft>(initial)
  let base = $state(JSON.stringify(initial))
  let saving = $state(false)
  const dirty = $derived(JSON.stringify(draft) !== base)

  // Follow server changes (another panel, or our own save) unless the user
  // is in the middle of editing.
  $effect(() => {
    const server = fromServer()
    const s = JSON.stringify(server)
    untrack(() => {
      const d = JSON.stringify(draft)
      if (d === base || d === s) {
        draft = server
        base = s
      }
    })
  })

  type NumKey = Exclude<keyof Settings, 'language'>
  type SecsKey = Exclude<NumKey, 'speechSecs' | 'adVocemLimit'>

  const T = localized({
    pl: {
      fields: {
        protectedSecs: { label: 'Czas chroniony', hint: 'na początku i na końcu mowy, bez informacji' },
        poiSecs: { label: 'Informacja', hint: 'maksymalna długość' },
        adVocemSecs: { label: 'Ad vocem', hint: '' },
        replySecs: { label: 'Odpowiedź na ad vocem', hint: '' },
        floorSecs: { label: 'Głos z sali', hint: '' },
        graceSecs: { label: 'Tolerancja po czasie', hint: 'potem ekran pokazuje koniec czasu' },
      } satisfies Record<SecsKey, { label: string; hint: string }>,
      resetConfirm:
        'Zresetować przebieg debaty? Czasy wystąpień, ad vocem, głosowania i werdykt zostaną usunięte. Teza, drużyny i ustawienia zostają.',
      motion: 'Teza debaty',
      motionPlaceholder: 'Np. Szkoła powinna zrezygnować z prac domowych.',
      language: 'Język debaty',
      languageHint:
        'Język ekranu dla publiczności i nazw nowych drużyn. Panel i karty sędziów mają własny przełącznik języka.',
      times: 'Czasy',
      speech: 'Mowa',
      speechHint: 'każdego mówcy, m:ss',
      adVocemLimit: 'Limit ad vocem',
      adVocemLimitHint: 'na stronę, 0 oznacza bez limitu',
      unsaved: 'Masz niezapisane zmiany.',
      saved: 'Wszystkie zmiany zapisane.',
      discard: 'Odrzuć',
      saving: 'Zapisywanie…',
      save: 'Zapisz',
      perTurn: 'Czas poszczególnych wystąpień',
      perTurnHint: 'Zmiana działa od razu. Domyślny czas mowy zmieniasz w sekcji Czasy.',
      turnTime: (n: number) => `Czas wystąpienia ${n}`,
      newDebate: 'Nowa debata',
      newDebateHint: 'Czyści czasy, wystąpienia dodatkowe, głosowania i werdykt. Teza, drużyny i ustawienia zostają.',
      reset: 'Resetuj przebieg debaty',
    },
    en: {
      fields: {
        protectedSecs: { label: 'Protected time', hint: 'at the start and end of a speech, no points of information' },
        poiSecs: { label: 'Point of information', hint: 'maximum length' },
        adVocemSecs: { label: 'Ad vocem', hint: '' },
        replySecs: { label: 'Reply to ad vocem', hint: '' },
        floorSecs: { label: 'Floor speech', hint: '' },
        graceSecs: { label: 'Grace period', hint: 'after it the screen shows time over' },
      },
      resetConfirm:
        'Reset the debate progress? Speech times, ad vocems, votes and the verdict will be removed. The motion, teams and settings stay.',
      motion: 'Motion',
      motionPlaceholder: 'E.g. Schools should abolish homework.',
      language: 'Debate language',
      languageHint:
        'Language of the audience screen and of new team names. The panel and judge ballots have their own language switch.',
      times: 'Times',
      speech: 'Speech',
      speechHint: 'per speaker, m:ss',
      adVocemLimit: 'Ad vocem limit',
      adVocemLimitHint: 'per side, 0 means no limit',
      unsaved: 'You have unsaved changes.',
      saved: 'All changes saved.',
      discard: 'Discard',
      saving: 'Saving…',
      save: 'Save',
      perTurn: 'Individual speech times',
      perTurnHint: 'Changes apply immediately. Set the default speech time in the Times section.',
      turnTime: (n: number) => `Time of speech ${n}`,
      newDebate: 'New debate',
      newDebateHint: 'Clears times, extra speeches, votes and the verdict. The motion, teams and settings stay.',
      reset: 'Reset debate progress',
    },
  })

  const SECONDS: { key: SecsKey; min: number }[] = [
    { key: 'protectedSecs', min: 0 },
    { key: 'poiSecs', min: 5 },
    { key: 'adVocemSecs', min: 5 },
    { key: 'replySecs', min: 5 },
    { key: 'floorSecs', min: 5 },
    { key: 'graceSecs', min: 0 },
  ]

  function numberSetter(key: NumKey) {
    return (v: number | null) => (draft.settings[key] = Math.max(0, Math.round(v ?? 0)))
  }

  async function save() {
    saving = true
    await run({ type: 'configure', ...draft })
    saving = false
  }

  function discard() {
    draft = fromServer()
    base = JSON.stringify(draft)
  }

  async function resetDebate() {
    if (
      !confirm(T.resetConfirm)
    )
      return
    await run({ type: 'resetDebate' })
  }
</script>

<div class="setup">
  <form
    class="card"
    onsubmit={(e) => {
      e.preventDefault()
      save()
    }}
  >
    <section>
      <h2>{T.motion}</h2>
      <label class="field">
        <span class="visually-hidden">{T.motion}</span>
        <textarea class="input motion" bind:value={draft.motion} maxlength="300" rows="2" placeholder={T.motionPlaceholder}></textarea>
      </label>
    </section>

    <section>
      <h2 id="language-title">{T.language}</h2>
      <div class="segmented language" role="radiogroup" aria-labelledby="language-title">
        {#each LANGS as lang (lang)}
          <button
            type="button"
            role="radio"
            lang={lang}
            aria-checked={draft.settings.language === lang}
            onclick={() => (draft.settings.language = lang)}>{LANG_NAME[lang]}</button
          >
        {/each}
      </div>
      <p class="hint">{T.languageHint}</p>
    </section>

    <section>
      <h2>{T.times}</h2>
      <div class="times">
        <div class="time-field">
          <ClockInput label={T.speech} secs={draft.settings.speechSecs} onchange={(v) => ((draft.settings.speechSecs = v), true)} />
          <p class="hint">{T.speechHint}</p>
        </div>
        {#each SECONDS as f (f.key)}
          <div class="time-field">
            <label class="field">
              <span>{T.fields[f.key].label}</span>
              <span class="unit">
                <input
                  class="input"
                  type="number"
                  min={f.min}
                  max="1800"
                  bind:value={() => draft.settings[f.key], numberSetter(f.key)}
                />
                <span>s</span>
              </span>
            </label>
            {#if T.fields[f.key].hint}<p class="hint">{T.fields[f.key].hint}</p>{/if}
          </div>
        {/each}
        <div class="time-field">
          <label class="field">
            <span>{T.adVocemLimit}</span>
            <input class="input" type="number" min="0" max="20" bind:value={() => draft.settings.adVocemLimit, numberSetter('adVocemLimit')} />
          </label>
          <p class="hint">{T.adVocemLimitHint}</p>
        </div>
      </div>
    </section>

    <div class="savebar" class:dirty>
      <span>{dirty ? T.unsaved : T.saved}</span>
      <button type="button" class="btn" disabled={!dirty || saving} onclick={discard}>{T.discard}</button>
      <button class="btn primary" disabled={!dirty || saving}>{saving ? T.saving : T.save}</button>
    </div>
  </form>

  <div class="side-col">
    <section class="card">
      <h2>{T.perTurn}</h2>
      <p class="hint">{T.perTurnHint}</p>
      <ol class="durations">
        {#each snap.turns as t, i (t.id)}
          <li class="side-{t.side ?? 'none'}">
            <span class="dot"></span>
            <span class="txt">
              <strong>{i + 1}. {speakerName(snap, t)}</strong>
              <small>{turnRole(snap, t)}</small>
            </span>
            <ClockInput
              label={T.turnTime(i + 1)}
              hideLabel
              secs={t.durationSecs}
              onchange={(v) => run({ type: 'setDuration', id: t.id, secs: v })}
            />
          </li>
        {/each}
      </ol>
    </section>

    <section class="card danger-zone">
      <h2>{T.newDebate}</h2>
      <p class="hint">{T.newDebateHint}</p>
      <button type="button" class="btn danger" onclick={resetDebate}>{T.reset}</button>
    </section>
  </div>
</div>

<style>
  .setup {
    display: grid;
    grid-template-columns: minmax(0, 1.5fr) minmax(320px, 1fr);
    gap: var(--space-5);
    padding: var(--space-5);
    align-items: start;
    max-width: 1500px;
    width: 100%;
    margin: 0 auto;
  }
  form.card {
    gap: var(--space-6);
    padding-bottom: 0;
  }
  section {
    display: grid;
    gap: var(--space-3);
  }
  .side-col {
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
  .language {
    max-width: 320px;
  }
  .motion {
    font-size: 1.15rem;
    font-weight: 600;
  }
  .times {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(170px, 1fr));
    gap: var(--space-4);
  }
  .time-field {
    display: grid;
    gap: var(--space-1);
    align-content: start;
  }
  .unit {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .unit input {
    width: 100px;
  }
  .hint {
    font-size: 0.8rem;
    color: var(--text-muted);
  }
  .savebar {
    position: sticky;
    bottom: 0;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0 calc(-1 * var(--space-5));
    padding: var(--space-3) var(--space-5);
    border-top: 1px solid var(--border);
    border-radius: 0 0 var(--radius-l) var(--radius-l);
    background: var(--surface);
  }
  .savebar span {
    flex: 1;
    color: var(--text-muted);
    font-size: 0.9rem;
  }
  .savebar.dirty span {
    color: var(--warn);
    font-weight: 600;
  }
  .durations {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    gap: var(--space-2);
  }
  .durations li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }
  .dot {
    flex: none;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--side);
  }
  .txt {
    flex: 1;
    min-width: 0;
    display: grid;
    line-height: 1.25;
  }
  .txt strong,
  .txt small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .txt small {
    color: var(--text-muted);
  }
  .danger-zone {
    border-color: color-mix(in srgb, var(--danger) 35%, var(--border));
  }
  .danger-zone .btn {
    justify-self: start;
  }

  @media (max-width: 960px) {
    .setup {
      grid-template-columns: 1fr;
      padding: var(--space-3);
    }
  }
</style>
