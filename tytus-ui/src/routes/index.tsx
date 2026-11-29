import { createFileRoute } from '@tanstack/react-router'
import { Button } from '@carbon/react'
import { Add } from '@carbon/react/icons'

export const Route = createFileRoute('/')({ component: Home })

function Home() {
  return (
    <div style={{ padding: '2rem' }}>
      <h1>Tytus</h1>
      <Button renderIcon={Add}>Carbon works</Button>
    </div>
  )
}
