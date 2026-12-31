<script lang="ts">
  import { untrack } from 'svelte'
  import { i18n, t } from '../lib/i18n.svelte'
  import { NEWS, type News } from '../lib/news'

  let { unseen, onlyUnseen, close }: { unseen: News[]; /** From the notice: what was read before is not repeated. */ onlyUnseen: boolean; close: () => void } = $props()

  let all = $state(untrack(() => !onlyUnseen))
  const shown = $derived(all ? NEWS : unseen)

  let dialog = $state<HTMLDialogElement>()
  let title = $state<HTMLElement>()
  $effect(() => {
    dialog?.showModal()
    // Otherwise the focus goes to the button at the end, and the list opens there.
    title?.focus()
  })

  function seeAll() {
    all = true
    // The link that had the focus is gone.
    title?.focus()
    dialog?.scrollTo(0, 0)
  }
</script>

<dialog bind:this={dialog} onclose={close} aria-labelledby="news-title">
  <div class="stack">
    <h2 id="news-title" tabindex="-1" bind:this={title}>{t('What’s new')}</h2>
    {#each shown as n (n.version)}
      <section>
        <h3>
          {n.version} <span class="date small muted">{n.date}</span>
          {#if all && unseen.includes(n)}<span class="new">{t('New')}</span>{/if}
        </h3>
        <ul>
          {#each n.items as item (item.en)}<li>{item[i18n.lang]}</li>{/each}
        </ul>
      </section>
    {/each}
    <div class="row end">
      {#if !all}<button class="link" onclick={seeAll}>{t('See all')}</button>{/if}
      <button class="btn primary" onclick={() => dialog?.close()}>{t('Close')}</button>
    </div>
  </div>
</dialog>

<style>
  dialog {
    width: min(560px, calc(100vw - 32px));
    max-height: calc(100dvh - 32px);
    overflow: auto;
    padding: 24px;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 45%);
  }

  h2:focus {
    outline: none;
  }

  h3 {
    margin: 0;
    font-size: 1rem;
  }

  .date {
    margin-left: 6px;
    font-weight: 400;
  }

  .new {
    margin-left: 6px;
    padding: 2px 10px;
    font-size: 0.8125rem;
    color: var(--accent);
    background: var(--accent-soft);
    border-radius: 999px;
  }

  ul {
    margin: 6px 0 0;
    padding-left: 20px;
  }

  li + li {
    margin-top: 4px;
  }
</style>
