import { MantineProvider } from '@mantine/core'
import { fireEvent, render, screen } from '@testing-library/react'
import { beforeEach, expect, it, vi } from 'vitest'
import type { GameArenaProps } from '../arena/types'
import i18n from '../../i18n'
import { initialGameClientState } from './client'
import { GamePanelView, type GameActions } from './GamePanel'
import { snapshot } from './testSupport'

vi.mock('../arena/GameArena', () => ({
  GameArena: ({ label, instructionsId }: GameArenaProps) => (
    <div role="region" aria-label={label} aria-describedby={instructionsId} />
  ),
}))

const actions = (): GameActions => ({
  admit: vi.fn(() => true), ready: vi.fn(() => true), updateSettings: vi.fn(() => true),
  rematch: vi.fn(() => true), movement: vi.fn(() => true), placeBomb: vi.fn(() => true),
  leave: vi.fn(() => true),
})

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
