<script lang="ts">
  import { api } from '../lib/api'
  import { i18n, t } from '../lib/i18n.svelte'
  import { app, explain } from '../state/app.svelte'

  const SUPPORT = 'support@xkyhold.xkyriver.com'

  let { close }: { close: () => void } = $props()

  let dialog = $state<HTMLDialogElement>()
  let message = $state('')
  let include = $state(true)
  let technical = $state('')
  let said = $state('')
  const body = $derived(include && technical ? `${message.trim()}\n\n---\n${technical}` : message.trim())

  $effect(() => dialog?.showModal())
  void api.reportDetails(i18n.lang).then((d) => (technical = d), () => {})

  async function copy() {
    try {
      await navigator.clipboard.writeText(body)
      said = t('Report copied.')
    } catch {
      said = t('The report could not be copied. Select the text and copy it yourself.')
    }
  }

  async function email() {
    said = ''
    try {
      await api.reportEmail(`XkyHold-lx ${app.status?.version ?? ''}: ${t('problem')}`, body)
    } catch (err) {
      said = explain(err)
    }
  }
</script>

<dialog bind:this={dialog} onclose={close} aria-labelledby="report-title">
  <div class="stack">
    <h2 id="report-title">{t('Report a problem')}</h2>
    <p class="small muted">{t('The report goes by email, from your own address, so we can answer you. Nothing is sent until you send it.')}</p>
    <div>
      <label for="report-message">{t('What happened, and what were you doing?')}</label>
      <textarea id="report-message" rows="5" maxlength="4000" bind:value={message}></textarea>
    </div>
    <div>
      <label class="check"><input type="checkbox" bind:checked={include} /> {t('Include technical details')}</label>
      <p class="small muted">{t('They help find the cause. They never have names of files or folders, your account, your password or your keys.')}</p>
      {#if include && technical}
        <details class="small">
          <summary>{t('See the technical details')}</summary>
          <pre>{technical}</pre>
        </details>
      {/if}
    </div>
    <p class="small muted">{t('If your email does not open, copy the report and send it to {address}.', { address: SUPPORT })}</p>
    {#if said}<div class="banner info" role="status"><span>{said}</span></div>{/if}
    <div class="row end">
      <button class="btn" onclick={() => dialog?.close()}>{t('Close')}</button>
      <button class="btn" onclick={copy} disabled={!message.trim()}>{t('Copy report')}</button>
      <button class="btn primary" onclick={email} disabled={!message.trim()}>{t('Open in email')}</button>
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

  textarea {
    display: block;
    width: 100%;
    padding: 10px 12px;
    font: inherit;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    resize: vertical;
  }

  textarea:focus-visible,
  summary:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }

  .check {
    display: flex;
    gap: 8px;
    align-items: center;
  }

  summary {
    cursor: pointer;
  }

  pre {
    margin: 8px 0 0;
    padding: 10px 12px;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    background: var(--surface-2);
    border-radius: var(--radius-sm);
  }
</style>
