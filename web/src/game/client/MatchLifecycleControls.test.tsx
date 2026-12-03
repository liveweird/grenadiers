import { MantineProvider } from '@mantine/core'
import { fireEvent, render, screen, within } from '@testing-library/react'
import { beforeEach, expect, it, vi } from 'vitest'
import i18n from '../../i18n'
import { useGameCopy } from './locale'
import { MatchLifecycleControls } from './MatchLifecycleControls'
import { room } from './testSupport'
import type { GameClientState } from './client'

function Subject({ state, actions = { leave: vi.fn(() => true), restart: vi.fn(() => true) } }: {
  state?: GameClientState
  actions?: { leave(): boolean; restart(): boolean }
}) {
  const copy = useGameCopy()
  const current = room(200, { type: 'running' }, 3)
  const defaultState: GameClientState = { connection: 'authenticated', room: current, snapshot: null,
    youSeat: 'one', failure: null, admissionPending: false, leavePending: false,
    settingsPending: false, reconnectAttempt: 0, admissionBaseline: null }
  return <MatchLifecycleControls state={state ?? defaultState} actions={actions} copy={copy} />
}

beforeEach(async () => { await i18n.changeLanguage('en') })

it('confirms active-match exit and initially focuses the safe action', () => {
  render(<MantineProvider env="test"><Subject /></MantineProvider>)
  fireEvent.click(screen.getByRole('button', { name: 'Exit match' }))
  const dialog = screen.getByRole('dialog', { name: 'Exit match' })
  expect(dialog).toHaveTextContent('Other human players remain in this room.')
  expect(screen.getByRole('button', { name: 'Cancel' })).toHaveFocus()
})

it.each([
  ['offline', { connection: 'reconnecting' as const }],
  ['admission pending', { admissionPending: true }],
  ['leave pending', { leavePending: true }],
])('disables lifecycle actions while %s', (_label, change) => {
  const current = room(200, { type: 'running' }, 3)
  const state: GameClientState = {
    connection: 'authenticated', room: current, snapshot: null, youSeat: 'one', failure: null,
    admissionPending: false, leavePending: false, settingsPending: false, reconnectAttempt: 0,
    admissionBaseline: null, ...change,
  }
  render(<MantineProvider env="test"><Subject state={state} /></MantineProvider>)
  expect(screen.getByRole('button', { name: 'Restart match' })).toBeDisabled()
  expect(screen.getByRole('button', { name: 'Exit match' })).toBeDisabled()
  fireEvent.click(screen.getByRole('button', { name: 'Exit match' }))
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument()
})

it('disables confirmation after an action becomes pending', () => {
  const current = room(200, { type: 'running' }, 3)
  const base: GameClientState = {
    connection: 'authenticated', room: current, snapshot: null, youSeat: 'one', failure: null,
    admissionPending: false, leavePending: false, settingsPending: false, reconnectAttempt: 0,
    admissionBaseline: null,
  }
  const actions = { leave: vi.fn(() => true), restart: vi.fn(() => true) }
  const view = render(<MantineProvider env="test"><Subject state={base} actions={actions} /></MantineProvider>)
  fireEvent.click(screen.getByRole('button', { name: 'Exit match' }))
  view.rerender(<MantineProvider env="test">
    <Subject state={{ ...base, leavePending: true }} actions={actions} />
  </MantineProvider>)
  const dialog = screen.getByRole('dialog', { name: 'Exit match' })
  expect(within(dialog).getByRole('button', { name: 'Exit match' })).toBeDisabled()
  expect(actions.leave).not.toHaveBeenCalled()
})

