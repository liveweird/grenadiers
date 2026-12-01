import { render, screen, within } from '@testing-library/react'
import { expect, it } from 'vitest'
import { defaultKeyboardBindings } from '../arena/bindings'
import { en } from '../../i18n'
import { KeyboardHints } from './KeyboardHints'

it('shows compact arrow symbols and the primary default bomb binding', () => {
  render(<KeyboardHints bindings={defaultKeyboardBindings} copy={en.game} />)

  const movement = screen.getByText('Move').parentElement!
  expect(within(movement).getByText('↑')).toBeVisible()
  expect(within(movement).getByText('←')).toBeVisible()
  expect(within(movement).getByText('↓')).toBeVisible()
  expect(within(movement).getByText('→')).toBeVisible()
  expect(movement.closest('.arena-key-hints')).toHaveAttribute('aria-hidden', 'true')
  expect(screen.getByText('Bomb').parentElement).toHaveTextContent('Space')
})

it('derives every visible hint from the primary remapped bindings', () => {
  render(<KeyboardHints copy={en.game} bindings={{
    north: ['KeyI'], west: ['KeyJ'], south: ['KeyK'], east: ['KeyL'], bomb: ['Enter'],
  }} />)

  const hints = screen.getByText('Move').closest('.arena-key-hints')!
  expect(hints).toHaveTextContent('MoveIJKLBombEnter')
  expect(hints).not.toHaveTextContent('↑')
  expect(hints).not.toHaveTextContent('Space')
})
