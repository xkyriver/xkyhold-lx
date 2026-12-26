<script lang="ts">
  // Where the backup is, on every screen: the Google account, with the way
  // to sign out or move to another one, or the folder.
  import { t } from '../lib/i18n.svelte'
  import { app, backupAccount, signIn, signOut } from '../state/app.svelte'
  import Icon from './Icon.svelte'

  let { change }: { change: () => void } = $props()

  let open = $state(false)
  let box = $state<HTMLElement>()
  let button = $state<HTMLElement>()
  const target = $derived(app.status?.settings.backup)
  const connected = $derived(!!app.status?.settings.account)
  const label = $derived(backupAccount() ?? t('Not signed in'))
  // A backup by the timer uses the account too.
  const working = $derived(!!app.job || app.opening || !!app.status?.running_here || app.signinUrl !== null)

  function run(action: () => unknown) {
    open = false
    void action()
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key !== 'Escape' || !open) return
    open = false
    button?.focus()
  }
</script>

<svelte:window {onkeydown} onpointerdown={(e) => !box?.contains(e.target as Node) && (open = false)} />

{#if target?.kind === 'local'}
  <span class="place" title={target.path}><Icon name="disk" size={16} /><span class="email">{target.path}</span></span>
{:else if target}
  <div class="box" bind:this={box}>
    <button class="who" bind:this={button} aria-expanded={open} aria-label={`${t('Google account')}: ${label}`} title={label} onclick={() => (open = !open)}>
      <span class="dot" class:on={connected} aria-hidden="true"></span>
      <span class="email">{label}</span>
      <svg width="14" height="14" viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9.500l6 6 6-6" /></svg>
    </button>
    {#if open}
      <div class="panel">
        <div>
          <p class="small muted">{t('Google account')}</p>
          <p class="full">{label}</p>
          {#if backupAccount()}<p class="small muted">{connected ? t('Signed in') : t('Not signed in')}</p>{/if}
        </div>
        <div>
          <p class="small muted">{t('Backup')}</p>
          <p class="full">{target.name}</p>
        </div>
        <div class="actions">
          {#if !connected}
            <button onclick={() => run(signIn)} disabled={working}>{t('Continue with Google')}</button>
          {/if}
          <button onclick={() => run(change)} disabled={working}>{t('Change account…')}</button>
          {#if connected}
            <button onclick={() => run(signOut)} disabled={working}>{t('Sign out')}</button>
          {/if}
          {#if app.job || app.status?.running_here}<p class="small muted note">{t('You can change account when this finishes.')}</p>{/if}
        </div>
      </div>
    {/if}
  </div>
{/if}

<style>
  .box {
    position: relative;
    min-width: 0;
  }

  .who {
    display: flex;
    align-items: center;
    gap: 8px;
    max-width: 240px;
    padding: 6px 12px;
    font: inherit;
    font-size: 0.875rem;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 999px;
    cursor: pointer;
  }

  .place {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    max-width: 240px;
    font-size: 0.875rem;
    color: var(--muted);
  }

  .who:hover,
  .who[aria-expanded='true'] {
    background: var(--surface-2);
  }

  .dot {
    flex: none;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--border);
  }

  .dot.on {
    background: var(--ok);
  }

  .email {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  svg {
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .panel {
    position: absolute;
    top: calc(100% + 8px);
    right: 0;
    z-index: 10;
    display: flex;
    flex-direction: column;
    gap: 12px;
    width: max-content;
    min-width: 240px;
    max-width: min(340px, calc(100vw - 24px));
    padding: 14px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    box-shadow: var(--shadow);
  }

  .full {
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  .actions {
    display: flex;
    flex-direction: column;
    padding-top: 8px;
    border-top: 1px solid var(--border);
  }

  .actions button {
    margin: 0 -6px;
    padding: 9px 6px;
    font: inherit;
    color: var(--text);
    text-align: left;
    background: none;
    border: 0;
    border-radius: 6px;
    cursor: pointer;
  }

  .actions button:hover:not(:disabled) {
    background: var(--surface-2);
  }

  .actions button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .note {
    padding-top: 6px;
  }
</style>
