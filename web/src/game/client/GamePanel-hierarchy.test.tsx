import { MantineProvider } from '@mantine/core'
import { fireEvent, render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { beforeEach, expect, it, vi } from 'vitest'
import type { GameArenaProps } from '../arena/types'
import i18n from '../../i18n'
import { initialGameClientState } from './client'
import { GamePanelView, type GameActions } from './GamePanel'
import { snapshot } from './testSupport'

vi.mock('../arena/GameArena', () => ({
  GameArena: ({ label, instructionsId, enabled }: GameArenaProps) => (
    <div role="region" aria-label={label} aria-describedby={instructionsId}
      data-enabled={String(enabled)} />
  ),
}))

const actions = (): GameActions => ({
  admit: vi.fn(() => true), ready: vi.fn(() => true), updateSettings: vi.fn(() => true),
  rematch: vi.fn(() => true), movement: vi.fn(() => true), placeBomb: vi.fn(() => true),
  leave: vi.fn(() => true), restart: vi.fn(() => true),
})

const finishMatch = (current: ReturnType<typeof snapshot>) => {
  current.room.phase = { type: 'matchResult', endedAt: 20, rematchAt: 20,
    result: { type: 'winner', seat: 'one', reason: 'roundWins' } }
}

beforeEach(async () => { await i18n.changeLanguage('en') })

it.each([
  { language: 'en', quickPlay: 'Quick play', joinRoom: 'Join a room', create: 'Create room',
    playCpu: 'Play solo against CPU', roomCode: 'Room code' },
  { language: 'pl', quickPlay: 'Szybka gra', joinRoom: 'Dołącz do pokoju', create: 'Utwórz pokój',
    playCpu: 'Zagraj solo z komputerem', roomCode: 'Kod pokoju' },
] as const)('groups every lobby path semantically in $language', async ({
  language, quickPlay, joinRoom, create, playCpu, roomCode,
}) => {
  await i18n.changeLanguage(language)
  const controls = actions()
  const { container } = render(<MantineProvider env="test">
    <GamePanelView state={initialGameClientState()} actions={controls} />
  </MantineProvider>)

  expect(container.querySelector('.game-shell')).toHaveAttribute('data-in-room', 'false')
  expect(container.querySelector('.lobby-heading h2')).toBeVisible()
  expect(screen.getByRole('region', { name: quickPlay })).toHaveClass('quick-play')
  expect(screen.getByRole('group', { name: language === 'en' ? 'Solo match' : 'Mecz solo' }))
    .toHaveClass('cpu-play')
  expect(screen.getByRole('button', { name: create })).toBeVisible()
  expect(screen.getByRole('button', { name: playCpu })).toBeVisible()
  const joinForm = screen.getByRole('form', { name: joinRoom })
  expect(joinForm).toHaveClass('join-room')
  fireEvent.change(screen.getByRole('textbox', { name: roomCode }), { target: { value: 'ABCDEFGH' } })
  fireEvent.submit(joinForm)
  expect(controls.admit).toHaveBeenCalledWith({ type: 'join', roomCode: 'ABCDEFGH' })
})

it('reserves separate arena stage and toolbar regions and decorates every score', () => {
  const current = snapshot(20)
  const { container } = render(<MantineProvider env="test"><GamePanelView state={{
    ...initialGameClientState(), connection: 'authenticated', room: current.room,
    snapshot: current, youSeat: 'one',
  }} actions={actions()} /></MantineProvider>)

  expect(container.querySelector('.game-shell')).toHaveAttribute('data-in-room', 'true')
  const arena = screen.getByRole('region', { name: 'Grenadiers courtyard' })
  expect(arena.parentElement).toHaveClass('arena-stage')
  expect(container.querySelector('.arena-stage')?.children).toHaveLength(1)
  const toolbar = container.querySelector('.arena-toolbar')
  expect(toolbar).toContainElement(document.querySelector('#game-instructions'))
  expect(toolbar?.querySelector('.local-controls')).toBeVisible()
  for (const score of container.querySelectorAll('.match-score')) {
    expect(score.querySelector('.player-mark')).toHaveAttribute('aria-hidden', 'true')
  }
})

it('does not admit a valid join code through native submission while admission is pending', () => {
  const controls = actions()
  const pending = { ...initialGameClientState(), admissionPending: true }
  render(<MantineProvider env="test"><GamePanelView state={pending} actions={controls} /></MantineProvider>)

  fireEvent.change(screen.getByRole('textbox', { name: 'Room code' }), { target: { value: 'ABCDEFGH' } })
  fireEvent.submit(screen.getByRole('form', { name: 'Join a room' }))

  expect(controls.admit).not.toHaveBeenCalled()
})

it('uses a focus-restoring match drawer throughout active match phases', async () => {
  const user = userEvent.setup()
  const current = snapshot(20)
  current.room.phase = { type: 'running' }
  render(<MantineProvider env="test"><GamePanelView state={{
    ...initialGameClientState(), connection: 'authenticated', room: current.room,
    snapshot: current, youSeat: 'one',
  }} actions={actions()} /></MantineProvider>)

  expect(document.querySelector('.game-shell')).toHaveAttribute('data-play-mode', 'true')
  expect(screen.queryByRole('list', { name: 'Players' })).not.toBeInTheDocument()
  const arena = screen.getByRole('region', { name: 'Grenadiers courtyard' })
  expect(arena).toHaveAttribute('data-enabled', 'true')
  const toggle = screen.getByRole('button', { name: 'Open match panel' })
  await user.click(toggle)
  expect(screen.getByRole('dialog', { name: 'Match and players' })).toBeVisible()
  expect(screen.getByRole('list', { name: 'Players' })).toBeVisible()
  expect(arena).toHaveAttribute('data-enabled', 'false')
  await user.keyboard('{Escape}')
  expect(screen.queryByRole('dialog', { name: 'Match and players' })).not.toBeInTheDocument()
  await waitFor(() => expect(toggle).toHaveFocus())
  expect(arena).toHaveAttribute('data-enabled', 'true')
})

it('keeps the terminal result and both next actions in the active arena layout', () => {
  const current = snapshot(20)
  finishMatch(current)
  const { container } = render(<MantineProvider env="test"><GamePanelView state={{
    ...initialGameClientState(), connection: 'authenticated', room: current.room,
    snapshot: current, youSeat: 'one',
  }} actions={actions()} /></MantineProvider>)

  const shell = container.querySelector<HTMLElement>('.game-shell')
  const outcome = container.querySelector<HTMLElement>('.match-outcome')
  expect(shell).toHaveAttribute('data-play-mode', 'true')
  expect(container.querySelector('.arena-column')).toContainElement(outcome)
  expect(outcome).toContainElement(container.querySelector<HTMLElement>('.terminal-result-card'))
  expect(container.querySelector('.room-controls .terminal-result-card')).not.toBeInTheDocument()
  expect(screen.getByRole('button', { name: 'Play again' })).toBeVisible()
  expect(screen.getByRole('button', { name: 'Return to main menu' })).toBeVisible()
})

it('closes match, settings, and lifecycle overlays when the match becomes final', async () => {
  const user = userEvent.setup()
  const current = snapshot(20)
  current.room.phase = { type: 'running' }
  const stable = { ...initialGameClientState(), connection: 'authenticated' as const,
    room: current.room, snapshot: current, youSeat: 'one' as const }
  const view = render(<MantineProvider env="test">
    <GamePanelView state={stable} actions={actions()} />
  </MantineProvider>)
  const arena = screen.getByRole('region', { name: 'Grenadiers courtyard' })
  await user.click(screen.getByRole('button', { name: 'Open match panel' }))
  await user.click(screen.getByRole('button', { name: 'Open settings' }))
  await waitFor(() => expect(document.querySelector('.settings-pane')).toBeVisible())

  finishMatch(current)
  view.rerender(<MantineProvider env="test">
    <GamePanelView state={{ ...stable, room: current.room }} actions={actions()} />
  </MantineProvider>)

  await waitFor(() => expect(document.querySelector('.settings-pane')).not.toBeVisible())
  expect(screen.queryByRole('dialog', { name: 'Match and players' })).not.toBeInTheDocument()
  expect(screen.getByRole('region', { name: 'Grenadiers courtyard' })).toBe(arena)
  expect(screen.getByRole('button', { name: 'Play again' })).toBeVisible()
})

it('dismisses an active native lifecycle confirmation at match finality', async () => {
  const user = userEvent.setup()
  const current = snapshot(20)
  current.room.phase = { type: 'running' }
  const stable = { ...initialGameClientState(), connection: 'authenticated' as const,
    room: current.room, snapshot: current, youSeat: 'one' as const }
  const view = render(<MantineProvider env="test">
    <GamePanelView state={stable} actions={actions()} />
  </MantineProvider>)
  await user.click(screen.getByRole('button', { name: 'Exit match' }))
  expect(screen.getByRole('dialog', { name: 'Exit match' })).toBeVisible()

  finishMatch(current)
  view.rerender(<MantineProvider env="test">
    <GamePanelView state={{ ...stable, room: current.room }} actions={actions()} />
  </MantineProvider>)

  expect(screen.queryByRole('dialog', { name: 'Exit match' })).not.toBeInTheDocument()
  expect(screen.getByRole('button', { name: 'Play again' })).toBeVisible()
})

it('keeps reconnect and failure notices visible while the active match panel is closed', () => {
  const current = snapshot(20)
  current.room.phase = { type: 'running' }
  render(<MantineProvider env="test"><GamePanelView state={{
    ...initialGameClientState(), connection: 'reconnecting', admissionPending: true,
    failure: 'connectionFailed', room: current.room, snapshot: current, youSeat: 'one',
  }} actions={actions()} /></MantineProvider>)

  expect(screen.queryByRole('dialog', { name: 'Match and players' })).not.toBeInTheDocument()
  expect(screen.getAllByRole('alert')).toHaveLength(2)
  expect(screen.getByText(/Controls will return after a fresh game state arrives/)).toBeVisible()
})

it('does not reopen a match panel after the same room returns from waiting to countdown', async () => {
  const user = userEvent.setup()
  const first = snapshot(20)
  first.room.phase = { type: 'countdown', kind: 'initial', endsAt: 200 }
  const view = render(<MantineProvider env="test"><GamePanelView state={{
    ...initialGameClientState(), connection: 'authenticated', room: first.room,
    snapshot: first, youSeat: 'one',
  }} actions={actions()} /></MantineProvider>)
  const arena = screen.getByRole('region', { name: 'Grenadiers courtyard' })
  await user.click(screen.getByRole('button', { name: 'Open match panel' }))
  expect(screen.getByRole('dialog', { name: 'Match and players' })).toBeVisible()

  first.room.phase = { type: 'waiting' }
  view.rerender(<MantineProvider env="test"><GamePanelView state={{
    ...initialGameClientState(), connection: 'authenticated', room: first.room,
    snapshot: first, youSeat: 'one',
  }} actions={actions()} /></MantineProvider>)
  first.room.phase = { type: 'countdown', kind: 'initial', endsAt: 220 }
  view.rerender(<MantineProvider env="test"><GamePanelView state={{
    ...initialGameClientState(), connection: 'authenticated', room: first.room,
    snapshot: first, youSeat: 'one',
  }} actions={actions()} /></MantineProvider>)

  expect(screen.queryByRole('dialog', { name: 'Match and players' })).not.toBeInTheDocument()
  expect(screen.getByRole('button', { name: 'Open match panel' })).toHaveAttribute('aria-expanded', 'false')
  expect(screen.getByRole('region', { name: 'Grenadiers courtyard' })).toBe(arena)
})

it('closes an open match panel before exposing recovery alerts', async () => {
  const user = userEvent.setup()
  const current = snapshot(20)
  current.room.phase = { type: 'running' }
  const view = render(<MantineProvider env="test"><GamePanelView state={{
    ...initialGameClientState(), connection: 'authenticated', room: current.room,
    snapshot: current, youSeat: 'one',
  }} actions={actions()} /></MantineProvider>)
  const arena = screen.getByRole('region', { name: 'Grenadiers courtyard' })
  await user.click(screen.getByRole('button', { name: 'Open match panel' }))

  view.rerender(<MantineProvider env="test"><GamePanelView state={{
    ...initialGameClientState(), connection: 'reconnecting', admissionPending: true,
    failure: 'connectionFailed', room: current.room, snapshot: current, youSeat: 'one',
  }} actions={actions()} /></MantineProvider>)

  expect(screen.queryByRole('dialog', { name: 'Match and players' })).not.toBeInTheDocument()
  expect(screen.getAllByRole('alert')).toHaveLength(2)
  expect(screen.getByText(/Controls will return after a fresh game state arrives/)).toBeVisible()
  expect(screen.getByRole('region', { name: 'Grenadiers courtyard' })).toBe(arena)
})

it('closes keyboard controls on recovery without remounting the arena', async () => {
  const user = userEvent.setup()
  const current = snapshot(20)
  current.room.phase = { type: 'running' }
  const view = render(<MantineProvider env="test"><GamePanelView state={{
    ...initialGameClientState(), connection: 'authenticated', room: current.room,
    snapshot: current, youSeat: 'one',
  }} actions={actions()} /></MantineProvider>)
  const arena = screen.getByRole('region', { name: 'Grenadiers courtyard' })
  await user.click(screen.getByRole('button', { name: 'Keyboard controls' }))
  expect(screen.getByRole('dialog', { name: 'Keyboard controls' })).toBeVisible()

  view.rerender(<MantineProvider env="test"><GamePanelView state={{
    ...initialGameClientState(), connection: 'reconnecting', admissionPending: true,
    room: current.room, snapshot: current, youSeat: 'one',
  }} actions={actions()} /></MantineProvider>)

  expect(screen.queryByRole('dialog', { name: 'Keyboard controls' })).not.toBeInTheDocument()
  expect(screen.getByRole('alert')).toBeVisible()
  expect(screen.getByRole('region', { name: 'Grenadiers courtyard' })).toBe(arena)
})

it('clears an unfinished key capture across recovery', async () => {
  const user = userEvent.setup()
  const current = snapshot(20)
  current.room.phase = { type: 'running' }
  const stable = { ...initialGameClientState(), connection: 'authenticated' as const,
    room: current.room, snapshot: current, youSeat: 'one' as const }
  const view = render(<MantineProvider env="test">
    <GamePanelView state={stable} actions={actions()} />
  </MantineProvider>)
  await user.click(screen.getByRole('button', { name: 'Keyboard controls' }))
  await user.click(screen.getByRole('button', { name: 'Change North' }))
  expect(screen.getByRole('button', { name: 'Press a key for North' })).toHaveAttribute('aria-pressed', 'true')

  view.rerender(<MantineProvider env="test"><GamePanelView state={{
    ...stable, connection: 'reconnecting', admissionPending: true,
  }} actions={actions()} /></MantineProvider>)
  view.rerender(<MantineProvider env="test">
    <GamePanelView state={stable} actions={actions()} />
  </MantineProvider>)
  await user.click(screen.getByRole('button', { name: 'Keyboard controls' }))

  expect(screen.queryByRole('button', { name: 'Press a key for North' })).not.toBeInTheDocument()
  expect(screen.getByRole('button', { name: 'Change North' })).toBeVisible()
})
