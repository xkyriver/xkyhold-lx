<script lang="ts">
  // Where the backup is, on every screen: a letter for the Google account,
  // with its address and the way to sign out or move to another one one click
  // away, or a disk for a folder.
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
  /** Google Drive gives the address only, so the letter is the address's. */
  const initial = $derived((backupAccount() ?? 'G').charAt(0).toUpperCase())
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
  <!-- The path is on Home and in Settings. -->
  <span class="place" role="img" title={target.path} aria-label={target.path}><Icon name="disk" size={20} /></span>
{:else if target}
  <div class="box" bind:this={box}>
    <button class="who" class:out={!connected} bind:this={button} aria-expanded={open} aria-label={`${t('Google account')}: ${label}${connected ? '' : ` · ${t('Sign in')}`}`} title={label} onclick={() => (open = !open)}>
      <span class="avatar" aria-hidden="true">{initial}</span>
      {#if !connected}<span>{t('Sign in')}</span>{/if}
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
            <button onclick={() => run(signOut)} disabled={working}>{t('Sign out of Google')}</button>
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
    padding: 0;
    font: inherit;
    font-size: 0.875rem;
    color: var(--text);
    white-space: nowrap;
    background: none;
    border: 0;
    border-radius: 999px;
    cursor: pointer;
  }

  /* Signed out is a problem to see: the words come back. */
  .who.out {
    padding: 3px 12px 3px 3px;
    background: var(--surface);
    border: 1px solid var(--border);
  }

  .avatar {
    display: grid;
    flex: none;
    place-items: center;
    width: 34px;
    height: 34px;
    font-size: 1rem;
    font-weight: 700;
    line-height: 1;
    color: var(--accent);
    background: var(--accent-soft);
    border-radius: 50%;
  }

  .out .avatar {
    width: 28px;
    height: 28px;
    font-size: 0.875rem;
    color: var(--muted);
    background: var(--surface-2);
  }

  .who:hover .avatar,
  .who[aria-expanded='true'] .avatar {
    box-shadow: 0 0 0 2px var(--accent);
  }

  .place {
    display: flex;
    color: var(--muted);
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
