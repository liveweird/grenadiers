import { Button, Modal } from '@mantine/core'
import type { ReactNode } from 'react'
import type { GameCopy } from './locale'

export function MatchPanelToggle({ active, opened, panelId, copy, onToggle }: {
  active: boolean
  opened: boolean
  panelId: string
  copy: GameCopy
  onToggle: () => void
}) {
  if (!active) return null
  return <Button className="match-panel-toggle compact-toolbar-action" variant="subtle" color="dark" size="compact-sm"
    aria-controls={panelId} aria-expanded={opened}
    aria-label={opened ? copy.panel.closeMatch : copy.panel.openMatch}
    onClick={onToggle}><span className="compact-action-icon" aria-hidden="true">☰</span>
    <span className="compact-action-label">{copy.panel.match}</span></Button>
}

export function MatchPanel({ active, opened, panelId, copy, onClose, children }: {
  active: boolean
  opened: boolean
  panelId: string
  copy: GameCopy
  onClose: () => void
  children: ReactNode
}) {
  if (!active) return <aside className="control-column">{children}</aside>
  return <Modal opened={opened} onClose={onClose} title={copy.panel.matchTitle} keepMounted
    closeButtonProps={{ 'aria-label': copy.panel.closeMatch }}
    classNames={{ inner: 'match-panel-shell', content: 'match-panel', header: 'match-panel-header',
      body: 'match-panel-body' }}>
    <aside id={panelId} className="control-column match-panel-column">{children}</aside>
  </Modal>
}
