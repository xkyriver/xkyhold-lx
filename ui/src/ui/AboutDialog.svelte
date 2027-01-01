<script lang="ts">
  // About, while there is no Settings to have it: setting up. The words at
  // the bottom of the screen open it.
  import { t } from '../lib/i18n.svelte'
  import { app } from '../state/app.svelte'
  import About from './settings/About.svelte'

  let { close }: { close: () => void } = $props()

  let dialog = $state<HTMLDialogElement>()
  let title = $state<HTMLElement>()
  $effect(() => {
    dialog?.showModal()
    title?.focus()
  })

  function report() {
    dialog?.close()
    app.reporting = true
  }
</script>

<dialog bind:this={dialog} onclose={close} aria-labelledby="about-title">
  <div class="stack">
    <h2 id="about-title" tabindex="-1" bind:this={title}>{t('About')}</h2>
    <About />
    <div class="row end">
      <button class="link" onclick={report}>{t('Report a problem')}</button>
      <button class="btn primary" onclick={() => dialog?.close()}>{t('Close')}</button>
    </div>
  </div>
</dialog>

<style>
  dialog {
    width: min(520px, calc(100vw - 32px));
    max-height: calc(100dvh - 32px);
    overflow: auto;
    padding: 24px;
    color: var(--text);
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 45%);
  }

  h2:focus {
    outline: none;
  }
</style>
