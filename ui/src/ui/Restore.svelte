<script lang="ts">
  // Pick a backup by date, browse it, tick what to bring back, then choose
  // where: a new folder in home (the default), a new folder inside a folder
  // the user chooses (a disk), or where it was. In the original
  // place nothing is replaced silently: what already exists is shown and
  // the user chooses to skip it, replace it or keep both.
  import { api } from '../lib/api'
  import type { EntryInfo, SnapInfo } from '../lib/api'
  import { formatBytes } from '../lib/format'
  import { fileCount, formatWhen, i18n, t } from '../lib/i18n.svelte'
  import { app, explain, restoreItems, stopJob } from '../state/app.svelte'
  import Icon from './Icon.svelte'
  import Loading from './Loading.svelte'
  import Row from './Row.svelte'
  import StatusCard from './StatusCard.svelte'
  import Unlock from './Unlock.svelte'

  interface Level {
    name: string
    /** Names in base64, from the backup's top. */
    path: string[]
    entries: EntryInfo[]
  }

  let list = $state.raw<SnapInfo[] | null>(null)
  let snapshot = $state.raw<SnapInfo | null>(null)
  let levels = $state.raw<Level[]>([])
  let ticked = $state<Record<string, boolean>>({})
  let loading = $state(false)
  let error = $state<string | null>(null)
  /** Where to: a new folder in home, a folder the user chose, or where it was. */
  let where = $state<'home' | 'other' | 'original'>('home')
  const original = $derived(where === 'original')
  let otherFolder = $state<string | null>(null)
  let existing = $state<string[] | null>(null)
  let conflict = $state('keep-both')
  /** The choice of where to is open. */
  let choosing = $state(false)
  let showHidden = $state(false)

  const status = $derived(app.status!)
  const level = $derived(levels.at(-1))
  const chosen = $derived(level ? level.entries.filter((e) => ticked[e.id]) : [])
  const working = $derived(app.job?.kind === 'restore' || app.job?.kind === 'check')

  // On its own, so that reading the state every 20 seconds does not ask for
  // the whole list again.
  const ready = $derived(status.open && !app.job)
  $effect(() => {
    void app.generation
    if (ready) {
      api.snapshots().then(
        (s) => {
          list = s
          const wanted = s.find((x) => x.time === app.restoreFrom)
          app.restoreFrom = null
          if (wanted) void open(wanted)
        },
        (err) => (error = explain(err)),
      )
    }
  })

  async function load(name: string, path: string[]) {
    if (!snapshot || loading) return
    loading = true
    error = null
    try {
      const entries = await api.entries(snapshot.id, path)
      levels = [...levels, { name, path, entries }]
      ticked = {}
      existing = null
    } catch (err) {
      error = explain(err)
    } finally {
      loading = false
    }
  }

  async function open(s: SnapInfo) {
    snapshot = s
    levels = []
    where = 'home'
    choosing = false
    await load(formatWhen(s.time), [])
  }

  function goTo(index: number) {
    levels = levels.slice(0, index + 1)
    ticked = {}
    existing = null
  }

  const isHidden = (e: EntryInfo) => e.name.startsWith('.')
  const visible = $derived(level ? level.entries.filter((e) => !isHidden(e)) : [])
  const hidden = $derived(level ? level.entries.filter(isHidden) : [])

  // The latest on its own, the others by month.
  const months = $derived.by(() => {
    const groups: { title: string; list: SnapInfo[] }[] = []
    const name = new Intl.DateTimeFormat(i18n.lang, { month: 'long', year: 'numeric' })
    for (const s of (list ?? []).slice(1)) {
      const title = capital(name.format(new Date(s.time)))
      if (groups.at(-1)?.title === title) groups.at(-1)!.list.push(s)
      else groups.push({ title, list: [s] })
    }
    return groups
  })
  const capital = (text: string) => text.charAt(0).toUpperCase() + text.slice(1)
  function dayOf(iso: string): string {
    const date = new Date(iso)
    // Today and yesterday by name; formatWhen knows them.
    const yesterday = new Date()
    yesterday.setDate(yesterday.getDate() - 1)
    yesterday.setHours(0, 0, 0, 0)
    if (date >= yesterday) return formatWhen(iso)
    const day = new Intl.DateTimeFormat(i18n.lang, { weekday: 'long', day: 'numeric' }).format(date)
    return `${capital(day)} · ${new Intl.DateTimeFormat(i18n.lang, { hour: '2-digit', minute: '2-digit' }).format(date)}`
  }
  /** Only said of other computers. */
  const other = (s: SnapInfo) => (s.device === status.device ? '' : s.device)

  function back() {
    if (levels.length > 1) goTo(levels.length - 2)
    else snapshot = null
  }

  const choosable = $derived(level ? level.entries.filter((e) => e.kind !== 'mount') : [])
  function toggleAll(on: boolean) {
    ticked = on ? Object.fromEntries(choosable.map((e) => [e.id, true])) : {}
    // What is chosen is always in sight.
    if (on) showHidden = true
  }

  // Going back to the original place: first see what is already there.
  $effect(() => {
    const ids = chosen.map((e) => e.id)
    if (!original || !snapshot || !level || ids.length === 0) {
      existing = null
      return
    }
    let cancelled = false
    api.restoreExisting(snapshot.id, level.path, ids).then(
      (names) => {
        if (!cancelled) existing = names
      },
      (err) => (error = explain(err)),
    )
    return () => {
      cancelled = true
    }
  })

  /** The system's folder chooser; going back to the default if nothing is chosen. */
  async function pickOther() {
    const picked = await api.pickFolder().catch(() => null)
    if (picked) otherFolder = picked
    else if (!otherFolder) where = 'home'
  }

  function restore() {
    if (!snapshot || !level) return
    void restoreItems(
      snapshot.id,
      level.path,
      chosen.map((e) => e.id),
      original,
      folderName,
      where === 'other' ? otherFolder : null,
      original ? conflict : 'keep-both',
    )
  }

  const icon = (e: EntryInfo) => (e.kind === 'dir' ? 'folder' : e.kind === 'symlink' ? 'link' : e.kind === 'mount' ? 'disk' : 'file')
  /** "2026-11-14 10.30": the backup's date and time here, safe as a folder name. */
  const folderName = $derived.by(() => {
    if (!snapshot) return ''
    const d = new Date(snapshot.time)
    const two = (n: number) => String(n).padStart(2, '0')
    return `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())} ${two(d.getHours())}.${two(d.getMinutes())}`
  })
  const newFolder = $derived(`~/XkyHold-restore/${folderName}/`)
  const destination = $derived(
    original
      ? t('Where they were, in your home folder')
      : t('A new folder: {path}', { path: where === 'other' && otherFolder ? `${otherFolder}/${folderName}/` : newFolder }),
  )
</script>

{#snippet line(entry: EntryInfo)}
  <div class="line entry">
    <input id="e-{entry.id}" type="checkbox" bind:checked={ticked[entry.id]} aria-label={entry.name} disabled={entry.kind === 'mount'} />
    <span class="icon"><Icon name={icon(entry)} /></span>
    {#if entry.kind === 'dir'}
      <button class="open" onclick={() => load(entry.name, [...level!.path, entry.id])} disabled={loading}>
        <span class="name">{entry.name}</span>
        <Icon name="next" size={18} />
      </button>
    {:else}
      <label class="name" for="e-{entry.id}">{entry.name}</label>
      {#if entry.kind === 'mount'}
        <span class="small muted">{t('another disk, not in the backup')}</span>
      {:else if entry.kind === 'file'}
        <span class="small muted">{formatBytes(entry.size)}</span>
      {/if}
    {/if}
  </div>
{/snippet}

{#if working && app.job}
  <StatusCard
    mark="busy"
    title={app.job.kind === 'check' ? t('Checking your backup…') : t('Restoring…')}
    line={app.job.kind === 'restore'
      ? `${fileCount(app.job.files)} · ${formatBytes(app.job.bytes)}`
      : t('{n} pieces of data checked', { n: app.job.files.toLocaleString() })}
  >
    {#if app.job.kind === 'restore'}<p class="small muted current">{app.job.current || ' '}</p>{/if}
    <div><button class="btn" onclick={stopJob}>{t('Stop')}</button></div>
  </StatusCard>
{:else if !status.open}
  {#if app.needsPassword}
    <Unlock />
  {:else}
    <div class="head">
      <h1>{t('Restore')}</h1>
      {#if app.opening}<Loading label={t('Opening your backup…')} />{:else}<p class="muted">{t('Open your backup first.')}</p>{/if}
    </div>
  {/if}
{:else if !snapshot}
  <div class="head">
    <h1>{t('Restore')}</h1>
    {#if list === null && !error}
      <Loading />
    {:else}
      <p class="muted">
        {#if list === null}{error}{:else if list.length === 0}{t('There is nothing to restore yet.')}{:else}{t('Pick a date to see what is inside.')}{/if}
      </p>
    {/if}
  </div>
  {#if list && list.length > 0}
    {@const latest = list[0]}
    <div class="group">
      <Row
        icon="clock"
        label={formatWhen(latest.time)}
        value={[t('The latest'), fileCount(latest.files), formatBytes(latest.bytes), other(latest)].filter(Boolean).join(' · ')}
        open={() => open(latest)}
      />
    </div>
    {#each months as month (month.title)}
      <section class="stack tight">
        <h2 class="group-title">{month.title}</h2>
        <div class="group">
          {#each month.list as s (s.id)}
            <button class="line day" onclick={() => open(s)}>
              <span class="name">{dayOf(s.time)}{#if other(s)}<span class="small muted device">{other(s)}</span>{/if}</span>
              <span class="small muted">{formatBytes(s.bytes)}</span>
              <Icon name="next" size={18} />
            </button>
          {/each}
        </div>
      </section>
    {/each}
  {/if}
{:else}
  <div class="head">
    <button class="back" onclick={back}><Icon name="back" size={18} />{levels.length > 1 ? levels.at(-2)!.name : t('Restore')}</button>
    <h1>{level?.name ?? formatWhen(snapshot.time)}</h1>
    {#if levels.length > 2}
      <nav class="crumbs small" aria-label={t('Location')}>
        {#each levels as crumb, i (i)}
          {#if i > 0}<span class="muted">›</span>{/if}
          {#if i < levels.length - 1}
            <button class="link" onclick={() => goTo(i)}>{crumb.name}</button>
          {:else}
            <strong>{crumb.name}</strong>
          {/if}
        {/each}
      </nav>
    {/if}
  </div>

  {#if error}<div class="banner warn" role="alert"><span>{error}</span></div>{/if}

  {#if !level}
    {#if loading}<Loading />{/if}
  {:else if level.entries.length === 0}
    <p class="muted">{t('This folder is empty.')}</p>
  {:else}
    <section class="stack tight">
      <div class="row between small">
        {#if loading}<Loading />{:else}<span class="muted hint">{t('Tick the files and folders you want back.')}</span>{/if}
        <button class="link" onclick={() => toggleAll(chosen.length < choosable.length)}>
          {chosen.length < choosable.length ? t('Select all') : t('Select none')}
        </button>
      </div>
      <div class="group">
        {#each visible as entry (entry.id)}{@render line(entry)}{/each}
        {#if hidden.length > 0}
          {#if showHidden || visible.length === 0 || hidden.some((e) => ticked[e.id])}
            {#each hidden as entry (entry.id)}{@render line(entry)}{/each}
          {:else}
            <Row label={hidden.length === 1 ? t('Show 1 hidden') : t('Show {n} hidden', { n: hidden.length })} open={() => (showHidden = true)} />
          {/if}
        {/if}
      </div>
    </section>
  {/if}

  {#if chosen.length > 0}
    <section class="card bar stack">
      {#if choosing}
        <fieldset class="stack tight">
          <legend>{t('Restore to')}</legend>
          <label class="check"><input type="radio" bind:group={where} value="home" /> {t('A new folder: {path}', { path: newFolder })}</label>
          <label class="check">
            <input type="radio" bind:group={where} value="other" onchange={pickOther} />
            {otherFolder ? t('A new folder: {path}', { path: `${otherFolder}/${folderName}/` }) : t('Another folder, such as a disk…')}
          </label>
          {#if where === 'other' && otherFolder}
            <div><button class="link small" onclick={pickOther}>{t('Choose another folder…')}</button></div>
          {/if}
          {#if snapshot.home}
            <label class="check"><input type="radio" bind:group={where} value="original" /> {t('Where they were, in your home folder')}</label>
          {/if}
          <p class="small muted">{t('Restored files keep their dates and permissions.')}</p>
        </fieldset>
      {/if}

      {#if original && existing && existing.length > 0}
        <div class="banner warn stack tight">
          <span>
            {t('Already in your home folder: {list}', { list: existing.slice(0, 5).join(', ') + (existing.length > 5 ? '…' : '') })}
          </span>
          <label class="check"><input type="radio" bind:group={conflict} value="keep-both" /> {t('Keep both: put the restored copy next to it')}</label>
          <label class="check"><input type="radio" bind:group={conflict} value="skip" /> {t('Skip: leave what is there')}</label>
          <label class="check"><input type="radio" bind:group={conflict} value="replace" /> {t('Replace it with the backup’s version')}</label>
        </div>
      {/if}

      <div class="do">
        <div class="name">
          <strong>{chosen.length === 1 ? t('1 selected') : t('{n} selected', { n: chosen.length })}</strong>
          {#if !choosing}
            <span class="small muted to">{destination}</span>
            <button class="link small" onclick={() => (choosing = true)}>{t('Restore to another place')}</button>
          {/if}
        </div>
        <button
          class="btn primary"
          onclick={restore}
          disabled={!!app.job || (original && existing === null) || (where === 'other' && !otherFolder)}
        >
          {t('Restore')}
        </button>
      </div>
    </section>
  {/if}
{/if}

<style>
  .crumbs {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .current,
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .name {
    flex: 1;
    min-width: 0;
    margin: 0;
    font-size: inherit;
    font-weight: 500;
  }

  .hint {
    margin-left: 4px;
  }

  .day {
    min-height: 48px;
  }

  .device,
  .to {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .entry {
    min-height: 48px;
    padding-block: 0;
  }

  .entry:hover {
    background: var(--surface-2);
  }

  .entry label {
    padding: 12px 0;
    cursor: pointer;
  }

  .icon {
    display: flex;
    color: var(--accent);
  }

  .open {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 12px 0;
    font: inherit;
    color: inherit;
    text-align: left;
    background: none;
    border: 0;
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  .open:focus-visible {
    outline: 2px solid var(--accent);
  }

  /* In sight however long the list is. */
  .bar {
    position: sticky;
    bottom: 12px;
    max-height: 80vh;
    overflow: auto;
    padding: 14px 16px;
    border-color: var(--accent);
  }

  .do {
    display: flex;
    align-items: center;
    gap: 14px;
  }

  fieldset {
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    margin-bottom: 6px;
    font-weight: 600;
  }

  .check {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0;
    font-weight: 400;
    cursor: pointer;
  }

  .banner.stack {
    flex-direction: column;
    align-items: stretch;
  }
</style>
