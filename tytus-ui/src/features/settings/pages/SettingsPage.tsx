import { Column, Grid, Heading, Section } from '@carbon/react'

import { ChangePassphraseForm } from '@/features/auth/forms/ChangePassphraseForm'
import './SettingsPage.scss'

export function SettingsPage() {
  return (
    <Grid>
      <Column sm={4} md={6} lg={8}>
        <Section>
          <Heading className="settings-page__title">Passphrase</Heading>
          <ChangePassphraseForm />
        </Section>
      </Column>
    </Grid>
  )
}
