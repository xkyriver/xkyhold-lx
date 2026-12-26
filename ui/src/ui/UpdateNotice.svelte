<script lang="ts">
  // A newer version is out (docs/UPDATES.md 4.3): how important it is and
  // what it brings, Update and Not now; then the download, and Restart now.
  import type { ReleaseNote } from '../lib/api'
  import { formatBytes } from '../lib/format'
  import { i18n, t } from '../lib/i18n.svelte'
  import { app, restartAfterUpdate, skipUpdate, startUpdate, updatesInPlace } from '../state/app.svelte'

  let { withNotNow = true }: { withNotNow?: boolean } = $props()
  let showAll = $state(false)
  /** How many new things show before "Show more". */
  const FEW = 3
  const LEVELS: Record<ReleaseNote['importance'], string> = {
    // i18n-keys
    normal: 'Normal',
    recommended: 'Recommended',
    important: 'Important',
  }
  const RANK = { normal: 0, recommended: 1, important: 2 }

  const update = $derived(app.update!)
  const pt = $derived(i18n.lang === 'pt-PT')
  const all = $derived<ReleaseNote[]>(
    update.releases?.length
      ? update.releases
      : [{ version: update.version, importance: 'normal', why_en: '', why_pt: '', notes_en: update.notes_en, notes_pt: update.notes_pt }],
  )
  const releases = $derived(
    all.map((r) => ({ version: r.version, items: items((pt && r.notes_pt) || r.notes_en) })).filter((r) => r.items.length > 0),
  )
  const total = $derived(releases.reduce((n, r) => n + r.items.length, 0))
  const first = $derived(releases.flatMap((r) => r.items).slice(0, FEW))
  const shown = $derived(showAll ? releases : first.length ? [{ version: update.version, items: first }] : [])
  // Skipping a version does not make it matter less: the most important of
  // all of them counts, the newest when they are equal.
  const worst = $derived(all.reduce((a, b) => (RANK[b.importance] > RANK[a.importance] ? b : a)))
  const why = $derived((pt && worst.why_pt) || worst.why_en)

  /** The bullet points of the notes, each on one line. */
  function items(notes: string): string[] {
    return notes
      .split(/^- /m)
      .map((item) => item.replace(/\s+/g, ' ').trim())
      .filter(Boolean)
  }
  const inPlace = $derived(updatesInPlace())
</script>

{#if app.updating?.ready}
  <div class="banner ok" role="status">
    <span>{t('XkyHold-lx {version} is installed. Restart to use it.', { version: update.version })}</span>
    <button class="btn primary" onclick={restartAfterUpdate} disabled={!!app.job}>{t('Restart now')}</button>
  </div>
{:else if app.updating}
  <div class="banner info" role="status">
    <span>
      {#if app.updating.total && app.updating.done >= app.updating.total}
        {t('Checking the signature…')}
      {:else if app.updating.total}
        {t('Downloading XkyHold-lx {version}: {done} of {total}', {
          version: update.version,
          done: formatBytes(app.updating.done),
          total: formatBytes(app.updating.total),
        })}
      {:else}
        {t('Getting ready…')}
      {/if}
    </span>
  </div>
{:else}
  <section class="card stack" aria-label={t('XkyHold-lx {version} is available.', { version: update.version })}>
    <div>
      <div class="row">
        <h2>{t('XkyHold-lx {version} is available.', { version: update.version })}</h2>
        {#if worst.importance !== 'normal'}
          <span class="tag" class:strong={worst.importance === 'important'}>{t(LEVELS[worst.importance])}</span>
        {/if}
      </div>
      {#if why}<p class="small muted">{why}</p>{/if}
    </div>
    {#each shown as release (release.version)}
      {#if shown.length > 1}<h3 class="small muted">{release.version}</h3>{/if}
      <ul class="small">
        {#each release.items as item, i (i)}<li>{item}</li>{/each}
      </ul>
    {/each}
    {#if total > first.length}
      <div>
        <button class="link small" onclick={() => (showAll = !showAll)}>
          {#if showAll}
            {t('Show less')}
          {:else if releases.length > 1}
            {t('Show {n} more, since version {version}', { n: total - first.length, version: app.status!.version })}
          {:else}
            {t('Show {n} more', { n: total - first.length })}
          {/if}
        </button>
      </div>
    {/if}
    {#if app.job}<p class="small muted">{t('You can update when this finishes.')}</p>{/if}
    {#if !inPlace}<p class="small muted">{t('Download it from the release page and install it as you did before.')}</p>{/if}
    <div class="row">
      <button class="btn primary" onclick={startUpdate} disabled={!!app.job}>{inPlace ? t('Update') : t('Open the release page')}</button>
      {#if withNotNow}<button class="btn" onclick={skipUpdate}>{t('Not now')}</button>{/if}
    </div>
  </section>
{/if}

<style>
  ul {
    margin: 0;
    padding-left: 18px;
  }

  li + li {
    margin-top: 6px;
  }

  .tag {
    padding: 2px 10px;
    font-size: 0.8125rem;
    font-weight: 600;
    color: var(--accent);
    background: var(--accent-soft);
    border-radius: 999px;
  }

  .tag.strong {
    color: var(--warn);
    background: var(--warn-soft);
  }
</style>
