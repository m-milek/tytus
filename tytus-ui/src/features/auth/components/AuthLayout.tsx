import type { ReactNode } from 'react'
import { Column, Grid, Heading, Layer, Section, Tile } from '@carbon/react'
import './AuthLayout.scss'

export function AuthLayout({
  title,
  children,
}: {
  title: string
  children: ReactNode
}) {
  return (
    <Grid className="auth-layout">
      <Column sm={4} md={{ span: 6, offset: 1 }} lg={{ span: 6, offset: 5 }}>
        <Section>
          <Layer>
            <Tile className="auth-layout__tile">
              <Heading className="auth-layout__title">{title}</Heading>
              {children}
            </Tile>
          </Layer>
        </Section>
      </Column>
    </Grid>
  )
}
