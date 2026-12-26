<script lang="ts">
  import { api } from '../../lib/api'
  import { t } from '../../lib/i18n.svelte'
  import { app, explain, refresh, signIn } from '../../state/app.svelte'
  import Row from '../Row.svelte'

  const s = $derived(app.status!.settings)
  const target = $derived(s.backup)
  let confirming = $state(false)
  let problem = $state('')

  async function run(action: () => Promise<void>, after?: () => void) {
    problem = ''
    try {
      await action()
      after?.()
    } catch (err) {
      problem = explain(err)
    }
    await refresh()
  }
</script>

<div class="group">
  {#if target?.kind === 'drive'}
    <Row icon="cloud" label={t('Google Drive · {name}', { name: target.name })} value={s.account ?? t('Not signed in')} warn={!s.account}>
      {#if s.account}
        <button class="btn" onclick={() => run(api.signOut)} disabled={!!app.job}>{t('Sign out')}</button>
      {:else}
        <button class="btn primary" onclick={signIn}>{t('Continue with Google')}</button>
      {/if}
    </Row>
  {:else if target}
    <Row icon="disk" label={t('A folder or a disk')} value={target.path} />
  {/if}
</div>

<h2 class="group-title">{t('This computer')}</h2>
{#if !confirming}
  <div><button class="btn danger" onclick={() => (confirming = true)} disabled={!!app.job}>{t('Remove from this computer…')}</button></div>
{:else}
  <div class="banner warn" role="alert">
    <span>
      {t('Removes XkyHold-lx’s settings, the key of your backup and the Google sign-in from this computer. Your backup stays where it is, and you can connect to it again with your password.')}
    </span>
    <button class="btn" onclick={() => (confirming = false)}>{t('Cancel')}</button>
    <button class="btn danger" onclick={() => run(api.forgetComputer, () => (app.page = null))}>{t('Yes, remove')}</button>
  </div>
{/if}
{#if problem}
  <div class="banner warn" role="alert"><span>{problem}</span></div>
{/if}
