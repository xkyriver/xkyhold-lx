<script lang="ts">
  // While something loads: a spinner, and words that turn if it takes a
  // while, so the window does not look frozen (as XkyNext does when it
  // syncs). A quick load only ever shows the first; screen readers hear
  // that one alone. Never where files are being written or repaired. With the
  // backup in Google Drive and no connection, the words stop and say so.
  import { t } from '../lib/i18n.svelte'
  import { app } from '../state/app.svelte'

  let { label, local = false }: { label?: string; /** Nothing here needs the connection. */ local?: boolean } = $props()

  let online = $state(navigator.onLine)
  const stopped = $derived(!local && !online && app.status?.settings.backup?.kind !== 'local')

  const EVERY_MS = 1500
  const words = $derived([
    label ?? t('Loading…'),
    t('Opening the vault…'),
    t('Looking for the right key…'),
    t('Leafing through old backups…'),
    t('Traveling in time…'),
    t('Dusting the archive…'),
    t('Reading the labels…'),
    t('Counting the boxes…'),
    t('Waking the archivist…'),
    t('Turning the clock back…'),
    t('Polishing the padlock…'),
    t('Following the breadcrumbs…'),
    t('Looking under the mattress…'),
  ])
  let index = $state(0)

  $effect(() => {
    index = 0
    if (stopped) return
    const timer = setInterval(() => {
      // Any but the one showing.
      const pick = Math.floor(Math.random() * (words.length - 1))
      index = pick >= index ? pick + 1 : pick
    }, EVERY_MS)
    return () => clearInterval(timer)
  })
</script>

<svelte:window ononline={() => (online = true)} onoffline={() => (online = false)} />

{#if stopped}
  <p class="offline" role="status">{t('There is no internet connection. Check it to continue.')}</p>
{:else}
  <p class="loading muted">
    <span class="spin" aria-hidden="true"></span>
    <span class="sr-only" role="status">{words[0]}</span>
    {#key index}<span class="word" aria-hidden="true">{words[index]}</span>{/key}
  </p>
{/if}

<style>
  .offline {
    color: var(--warn);
  }

  .loading {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .spin {
    flex: none;
    width: 16px;
    height: 16px;
    border: 2px solid var(--accent);
    border-right-color: transparent;
    border-radius: 50%;
    animation: spin 0.9s linear infinite;
  }

  .word {
    animation: appear 0.3s ease;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  @keyframes appear {
    from {
      opacity: 0;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .spin {
      animation-duration: 4s;
    }

    .word {
      animation: none;
    }
  }
</style>
