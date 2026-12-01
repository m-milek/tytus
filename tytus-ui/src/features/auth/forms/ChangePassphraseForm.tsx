import { useState } from 'react'
import type { FormEvent } from 'react'
import {
  Button,
  Form,
  InlineNotification,
  PasswordInput,
  Stack,
} from '@carbon/react'

import { AuthApi } from '@/features/auth/auth-api'
import { errorMessage } from '@/lib/api-client'
import { FormActions } from '@/components/form/FormActions'
import { FormError } from '@/components/form/FormError'
import { RequirementList } from '@/components/form/RequirementList'
import {
  checkConfirmationRequirements,
  checkPassphraseRequirements,
  validateNewPassphrase,
} from '@/features/auth/schema'

export function ChangePassphraseForm() {
  const [oldPassphrase, setOldPassphrase] = useState('')
  const [newPassphrase, setNewPassphrase] = useState('')
  const [newPassphraseConfirmation, setNewPassphraseConfirmation] = useState('')
  const [submitError, setSubmitError] = useState<string>()
  const [isSubmitting, setIsSubmitting] = useState(false)
  const [isSubmitted, setIsSubmitted] = useState(false)
  const [isChanged, setIsChanged] = useState(false)

  const newPassphraseError = validateNewPassphrase(
    newPassphrase,
    newPassphraseConfirmation,
  )

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    setIsSubmitted(true)
    setIsChanged(false)
    if (newPassphraseError) {
      return
    }
    setIsSubmitting(true)
    setSubmitError(undefined)
    try {
      await AuthApi.changePassphrase(oldPassphrase, newPassphrase)
      setOldPassphrase('')
      setNewPassphrase('')
      setNewPassphraseConfirmation('')
      setIsSubmitted(false)
      setIsChanged(true)
    } catch (error) {
      setSubmitError(errorMessage(error))
    } finally {
      setIsSubmitting(false)
    }
  }

  return (
    <Form onSubmit={handleSubmit}>
      <Stack gap={6}>
        <PasswordInput
          id="old-passphrase"
          labelText="Current passphrase"
          autoComplete="current-password"
          value={oldPassphrase}
          onChange={(event) => setOldPassphrase(event.target.value)}
          required
        />
        <PasswordInput
          id="new-passphrase"
          labelText="New passphrase"
          autoComplete="new-password"
          value={newPassphrase}
          onChange={(event) => setNewPassphrase(event.target.value)}
          required
        />
        <RequirementList
          requirements={checkPassphraseRequirements(newPassphrase)}
        />
        <PasswordInput
          id="new-passphrase-confirmation"
          labelText="Confirm new passphrase"
          autoComplete="new-password"
          value={newPassphraseConfirmation}
          onChange={(event) => setNewPassphraseConfirmation(event.target.value)}
          invalid={isSubmitted && newPassphraseError !== undefined}
          invalidText={newPassphraseError}
          required
        />
        <RequirementList
          requirements={checkConfirmationRequirements(
            newPassphrase,
            newPassphraseConfirmation,
          )}
        />
        <FormError message={submitError} />
        {isChanged && (
          <InlineNotification
            kind="success"
            title="Passphrase changed"
            lowContrast
            hideCloseButton
          />
        )}
        <FormActions>
          <Button type="submit" disabled={isSubmitting}>
            Change passphrase
          </Button>
        </FormActions>
      </Stack>
    </Form>
  )
}
