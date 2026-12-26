<script lang="ts">
  // The card that answers first: how things are, then what can be done.
  import type { Snippet } from 'svelte'

  let {
    mark,
    title,
    line = '',
    children,
  }: { mark: 'ok' | 'due' | 'busy' | 'none'; title: string; line?: string; children?: Snippet } = $props()
</script>

<section class="card stack">
  <div class="top">
    <div class="mark {mark}" aria-hidden="true">
      {#if mark === 'busy'}<span class="spinner"></span>{:else}{{ ok: '✓', due: '!', none: '↑' }[mark]}{/if}
    </div>
    <div class="words">
      <h1>{title}</h1>
      {#if line}<p class="muted">{line}</p>{/if}
    </div>
  </div>
  {@render children?.()}
</section>

<style>
  .top {
    display: flex;
    align-items: center;
    gap: 16px;
  }

  .words {
    flex: 1;
    min-width: 0;
  }

  h1 {
    font-size: 1.375rem;
  }

  .mark {
    flex: none;
    width: 48px;
    height: 48px;
    display: grid;
    place-items: center;
    font-size: 1.375rem;
    font-weight: 700;
    color: var(--muted);
    background: var(--surface-2);
    border-radius: 50%;
  }

  .mark.ok {
    color: var(--ok);
    background: var(--ok-soft);
  }

  .mark.due {
    color: var(--warn);
    background: var(--warn-soft);
  }

  .mark.busy {
    background: var(--accent-soft);
  }

  .spinner {
    width: 24px;
    height: 24px;
    border: 3px solid var(--accent);
    border-right-color: transparent;
    border-radius: 50%;
    animation: spin 0.9s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .spinner {
      animation-duration: 4s;
    }
  }
</style>
