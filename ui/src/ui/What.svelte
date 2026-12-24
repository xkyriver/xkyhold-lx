<script lang="ts">
  // What goes into the backup (PLAN.md 4.6): the whole home folder by
  // default, or chosen folders; folders, suggestions and patterns to leave
  // out; other disks mounted inside home.
  import { onMount, untrack } from 'svelte'
  import { api, on } from '../lib/api'
  import type { FolderInfo, Unsaved, What } from '../lib/api'
  import { formatBytes } from '../lib/format'
  import { t } from '../lib/i18n.svelte'
  import Tree from './Tree.svelte'

  let { what, change, fresh = false }: { what: What; change: (what: What) => void; fresh?: boolean } = $props()

  // One rule for the whole screen: ticked goes into the backup. What is
  // stored stays the other way round (`presets` are the ones left out).
  const LABELS: Record<string, string> = {
    // i18n-keys
    'node-modules': 'Node.js packages',
    'rust-target': 'Rust build folders',
    'maven-target': 'Maven build folders',
    'python-venv': 'Python environments',
    'browser-caches': 'Browser caches',
    'app-caches': 'Caches of other apps',
    'flatpak-caches': 'Flatpak app caches',
    steam: 'Steam games',
    containers: 'Containers',
    'vm-images': 'Virtual machine disks',
    downloads: 'The Downloads folder',
  }
  const HINTS: Record<string, string> = {
    // i18n-keys
    'node-modules': 'node_modules',
    'rust-target': 'target, next to Cargo.toml',
    'maven-target': 'target, next to pom.xml',
    'python-venv': '.venv and venv',
    'app-caches': 'Slack, VS Code, Discord…',
    containers: 'Podman images, and the data in their volumes',
  }
  const GROUPS = [
    {
      title: 'Things you can get again',
      about: 'Usually worth leaving out: programs download or build them again.',
      ids: ['node-modules', 'rust-target', 'maven-target', 'python-venv', 'browser-caches', 'app-caches', 'flatpak-caches', 'steam'],
    },
    {
      title: 'Large folders',
      about: 'They may hold things you cannot get again. Look before leaving them out.',
      ids: ['downloads', 'containers', 'vm-images'],
    },
  ]

  let browsing = $state(false)
  let sizes = $state<Record<string, number> | null>(null)
  let top = $state<FolderInfo[]>([])
  let mounts = $state<string[]>([])
  let patternText = $state('')
  // Follows the saved patterns; edits are saved when the field loses focus.
  $effect.pre(() => {
    patternText = what.patterns.join('\n')
  })

  // Stays on when the last chosen folder is taken off: ask for another, not
  // quietly go back to the whole home folder.
  let choosingOnly = $state(untrack(() => what.only.length > 0))
  const only = $derived(what.only.length > 0 || choosingOnly)
  const cloud = $derived(top.filter((f) => f.cloud && !what.leave_out.includes(f.name)))

  onMount(() => {
    let stop: (() => void) | undefined
    void on.sizes((s) => (sizes = s)).then((u) => (stop = u))
    void api.countSizes()
    void api.folders('').then((list) => (top = list), () => {})
    void api.mounts().then((list) => (mounts = list), () => {})
    return () => stop?.()
  })

  // Chosen folders that a backup would not save: gone (the list of folders
  // does not show those, so this is where they are taken off), or left out
  // by another choice.
  let unsaved = $state<Unsaved>({ missing: [], left_out: [] })
  $effect(() => {
    const now = $state.snapshot(what)
    let stale = false
    if (now.only.length === 0) unsaved = { missing: [], left_out: [] }
    else api.unsavedChosen(now).then((u) => !stale && (unsaved = u), () => {})
    return () => (stale = true)
  })
  const missing = $derived(unsaved.missing.filter((p) => what.only.includes(p)))
  const ruledOut = $derived(unsaved.left_out.filter((p) => what.only.includes(p)))
  const saved = $derived(what.only.filter((p) => !missing.includes(p) && !ruledOut.includes(p)))

  const update = (patch: Partial<What>) => change({ ...what, ...patch })

  function toggleIn(list: string[], path: string, on: boolean): string[] {
    const rest = list.filter((p) => p !== path && !p.startsWith(path + '/'))
    return on ? [...rest, path].sort() : rest
  }

  function setMode(toOnly: boolean) {
    choosingOnly = toOnly
    browsing = toOnly
    if (!toOnly) update({ only: [] })
  }

  function savePatterns() {
    const patterns = patternText
      .split('\n')
      .map((p) => p.trim())
      .filter(Boolean)
    if (patterns.join('\n') !== what.patterns.join('\n')) update({ patterns })
  }

  const presetSize = (id: string) => (sizes ? formatBytes(sizes[id] ?? 0) : t('counting…'))
  const isOut = (id: string) => what.presets.includes(id)

  // Suggestions in a fixed place (`PRESETS` in the engine) are also left out
  // when the folders leave their place out, whatever their tick. The other
  // suggestions can be anywhere in the home folder.
  const PLACES: Record<string, string[]> = {
    'browser-caches': ['.mozilla/firefox', '.config/google-chrome', '.config/chromium'],
    'app-caches': ['.config'],
    'flatpak-caches': ['.var/app'],
    steam: ['.local/share/Steam', '.steam'],
    containers: ['.local/share/containers'],
    downloads: ['Downloads'],
  }
  const inside = (path: string, folder: string) => `${path}/`.startsWith(`${folder}/`)
  // With only some folders chosen, the folders left out before still count
  // inside a chosen one (`exclusions` in crates/app).
  const leftOut = $derived(
    what.only.length > 0
      ? what.leave_out.filter((out) => what.only.some((f) => out !== f && inside(out, f)) && !what.only.some((f) => inside(f, out)))
      : what.leave_out,
  )
  // Ticking a folder saves all of it. Its own entry stays, for when the
  // whole home folder is chosen again.
  const chooseOnly = (path: string, on: boolean) =>
    update({
      only: toggleIn(what.only, path, on),
      leave_out: on ? what.leave_out.filter((out) => out === path || !inside(out, path)) : what.leave_out,
    })
  const outByFolders = (id: string) =>
    id in PLACES &&
    PLACES[id].every((place) =>
      what.only.length > 0
        ? !what.only.some((folder) => inside(place, folder) || inside(folder, place))
        : what.leave_out.some((folder) => inside(place, folder)),
    )
  // Other disks: a backup stops at each one that is not ticked, so one inside
  // another needs both. A chosen folder brings the disk it is on.
  const holds = (disk: string, path: string) => inside(path, disk)
  const diskReached = (m: string) =>
    mounts.every((d) => d === m || !holds(d, m) || what.cross_mounts.includes(d) || what.only.some((f) => holds(d, f))) &&
    (what.only.length > 0 ? what.only.some((f) => inside(m, f)) : true) &&
    !leftOut.some((f) => inside(m, f))
  const diskChosen = (m: string) => what.only.some((f) => holds(m, f))
  const diskKept = (m: string) => diskChosen(m) || (diskReached(m) && what.cross_mounts.includes(m))
  const isKept = (id: string) => !isOut(id) && !outByFolders(id)
  const covered = (f: FolderInfo) => {
    const id = f.presets.find(isOut)
    return id ? t(LABELS[id]) : null
  }

  // Suggestions this computer has nothing for stay folded.
  let showEmpty = $state(false)
  const isEmpty = (id: string) => !!sizes && !sizes[id]
  const emptyCount = $derived(Object.keys(LABELS).filter(isEmpty).length)
  const shown = (ids: string[]) => ids.filter((id) => showEmpty || !isEmpty(id))

  const outIds = $derived(Object.keys(LABELS).filter((id) => isOut(id) && !isEmpty(id)))
  // Sizes are of the whole home folder: no total when only part is saved.
  const outSize = $derived(sizes && what.only.length === 0 ? outIds.reduce((sum, id) => sum + (sizes![id] ?? 0), 0) : null)

  // Until 1.0.5 a tick on a suggestion meant the opposite: say so once.
  const SEEN = 'ticks-mean-saved'
  let changed = $state(untrack(() => !fresh && what.presets.length > 0 && !localStorage.getItem(SEEN)))
  onMount(() => {
    if (!changed) localStorage.setItem(SEEN, '1')
  })
  function gotIt() {
    localStorage.setItem(SEEN, '1')
    changed = false
  }
</script>

{#snippet state(kept: boolean)}
  <span class="state small" class:kept aria-hidden="true">{kept ? t('In the backup') : t('Left out')}</span>
{/snippet}

<div class="stack">
  <div class="stack tight" role="radiogroup" aria-label={t('What to save')}>
    <label class="option"><input type="radio" checked={!only} onchange={() => setMode(false)} /> {t('My whole home folder')}</label>
    <label class="option"><input type="radio" checked={only} onchange={() => setMode(true)} /> {t('Only some folders')}</label>
  </div>

  {#if changed}
    <div class="banner info" role="status">
      <span>{t('This screen changed: a tick now always means “goes into the backup”. Your choices are the same.')}</span>
      <button class="btn" onclick={gotIt}>{t('Got it')}</button>
    </div>
  {/if}

  <p class="small muted">{t('Ticked goes into the backup. Unticked stays out.')}</p>

  <dl class="summary small">
    {#if only}
      <dt>{t('In the backup')}</dt>
      <dd>{what.only.length === 0 ? t('Choose at least one folder. Until you do, the whole home folder is saved.') : saved.join(', ') || t('None of the folders you chose.')}</dd>
    {/if}
    <dt>{t('Left out')}</dt>
    <dd>
      {#if leftOut.length > 0}<div>{leftOut.join(', ')}</div>{/if}
      {#if outIds.length > 0}
        <div>
          {outIds.map((id) => t(LABELS[id])).join(', ')}
          {#if outSize !== null}<strong>· {formatBytes(outSize)}</strong>{/if}
        </div>
      {/if}
      {#if what.patterns.length > 0}<div>{what.patterns.join(', ')}</div>{/if}
      {#if leftOut.length === 0 && outIds.length === 0 && what.patterns.length === 0}{t('Nothing you chose.')}{/if}
    </dd>
  </dl>

  {#each missing as path (path)}
    <div class="banner warn" role="status">
      <span>{t('{name} is not in your home folder any more, so it is not saved. If you renamed or moved it, choose it again.', { name: path })}</span>
      <button class="btn" onclick={() => update({ only: toggleIn(what.only, path, false) })}>{t('Take it off')}</button>
    </div>
  {/each}

  {#each ruledOut as path (path)}
    <div class="banner warn" role="status">
      <span>{t('{name} is not saved: a suggestion or a pattern below leaves it out, or it is marked as a cache.', { name: path })}</span>
      <button class="btn" onclick={() => update({ only: toggleIn(what.only, path, false) })}>{t('Take it off')}</button>
    </div>
  {/each}

  {#if browsing}
    {#if only}
      <Tree mode="only" chosen={what.only} {leftOut} crossed={what.cross_mounts} {covered} toggle={chooseOnly} close={() => (browsing = false)} />
    {:else}
      <Tree
        mode="leave-out"
        chosen={what.leave_out}
        crossed={mounts.filter(diskKept)}
        {covered}
        toggle={(p, on) => update({ leave_out: toggleIn(what.leave_out, p, on) })}
        close={() => (browsing = false)}
      />
    {/if}
  {:else}
    <div><button class="btn" onclick={() => (browsing = true)}>{t('Choose folders…')}</button></div>
  {/if}

  {#each cloud as f (f.name)}
    <div class="banner info">
      <span>{t('{name} is already kept in the cloud. You may not need it in this backup too.', { name: f.name })}</span>
      <button class="btn" onclick={() => update({ leave_out: toggleIn(what.leave_out, f.name, true) })}>{t('Leave it out')}</button>
    </div>
  {/each}

  {#if what.only.length > 0}
    <p class="small muted">{t('Only what is inside the folders you chose is saved. The sizes below are for your whole home folder.')}</p>
  {/if}

  {#each GROUPS as group (group.title)}
    {#if shown(group.ids).length > 0}
      <fieldset>
        <legend>{t(group.title)}</legend>
        <p class="small muted about">{t(group.about)}</p>
        {#each shown(group.ids) as id (id)}
          <label class="check item">
            <input
              type="checkbox"
              checked={isKept(id)}
              disabled={outByFolders(id) && !isOut(id)}
              onchange={(e) => update({ presets: toggleIn(what.presets, id, !e.currentTarget.checked) })}
            />
            <span class="grow">
              {t(LABELS[id])}
              {#if HINTS[id]}<span class="hint small muted">{t(HINTS[id])}</span>{/if}
              {#if outByFolders(id) && !isOut(id)}
                <span class="hint small muted">{what.only.length > 0 ? t('not in the folders you chose') : t('left out above, with its folder')}</span>
              {/if}
            </span>
            <span class="small muted size">{presetSize(id)}</span>
            {@render state(isKept(id))}
          </label>
        {/each}
      </fieldset>
    {/if}
  {/each}
  {#if emptyCount > 0}
    <div>
      <button class="link small" aria-expanded={showEmpty} onclick={() => (showEmpty = !showEmpty)}>
        {showEmpty ? t('Show fewer') : t('Show {n} more, empty on this computer', { n: emptyCount })}
      </button>
    </div>
  {/if}

  {#if mounts.length > 0}
    <fieldset class="stack tight">
      <legend>{t('Other disks inside your home folder')}</legend>
      <p class="small muted">{t('They are not saved unless you tick them.')}</p>
      {#each mounts as m (m)}
        <label class="check item">
          <input
            type="checkbox"
            checked={diskKept(m)}
            disabled={diskChosen(m) || !diskReached(m)}
            onchange={(e) => update({ cross_mounts: toggleIn(what.cross_mounts, m, e.currentTarget.checked) })}
          />
          <span class="grow">
            {m}
            {#if diskChosen(m) && !what.only.includes(m)}
              <span class="hint small muted">{t('only the folders you chose in it')}</span>
            {:else if !diskChosen(m) && !diskReached(m)}
              <span class="hint small muted">{t('in a place that is left out')}</span>
            {/if}
          </span>
          {@render state(diskKept(m))}
        </label>
      {/each}
    </fieldset>
  {/if}

  <details>
    <summary class="small">{t('Leave out by pattern')}</summary>
    <div class="stack tight">
      <label for="patterns" class="small muted">{t('One pattern per line, from your home folder: Videos/*.iso. Start it with **/ to look in every folder: **/*.iso')}</label>
      <textarea id="patterns" rows="3" bind:value={patternText} onblur={savePatterns} spellcheck="false"></textarea>
    </div>
  </details>

  <p class="small muted">{t('Always left out: caches, the trash and folders marked as caches.')}</p>
</div>

<style>
  .option {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0;
    padding: 10px 12px;
    font-weight: 500;
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  .option:has(input:checked) {
    border-color: var(--accent);
    background: var(--accent-soft);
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

  .grow {
    flex: 1;
    min-width: 0;
  }

  .about {
    margin: 0 0 4px;
  }

  .item {
    padding: 8px 0;
    border-top: 1px solid var(--border);
  }

  .hint {
    display: block;
  }

  .size {
    white-space: nowrap;
  }

  .state {
    min-width: 96px;
    padding: 2px 8px;
    text-align: center;
    white-space: nowrap;
    color: var(--muted);
    background: var(--surface-2);
    border-radius: var(--radius-sm);
  }

  .state.kept {
    color: var(--ok);
    background: var(--ok-soft);
  }

  .summary {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 6px 14px;
    margin: 0;
    padding: 12px 14px;
    background: var(--surface-2);
    border-radius: var(--radius-sm);
  }

  .summary dt {
    font-weight: 600;
  }

  .summary dd {
    margin: 0;
    color: var(--muted);
    overflow-wrap: anywhere;
  }

  textarea {
    width: 100%;
    font: inherit;
    font-family: ui-monospace, monospace;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 8px 10px;
  }

  summary {
    cursor: pointer;
  }
</style>
