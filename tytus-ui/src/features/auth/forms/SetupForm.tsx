import { useState } from 'react'
import type { FormEvent } from 'react'
import { Button, Form, PasswordInput, Stack, TextInput } from '@carbon/react'
import { useNavigate } from '@tanstack/react-router'

import { AuthApi } from '@/features/auth/auth-api'
import { errorMessage } from '@/lib/api-client'
import { FormActions } from '@/components/form/FormActions'
import { FormError } from '@/components/form/FormError'
import { RequirementList } from '@/components/form/RequirementList'
import {
  checkConfirmationRequirements,
  checkNodeNameRequirements,
  checkPassphraseRequirements,
  validateNewPassphrase,
  validateNodeName,
} from '@/features/auth/schema'

export function SetupForm() {
  const navigate = useNavigate()
  const [nodeName, setNodeName] = useState('')
  const [passphrase, setPassphrase] = useState('')
  const [passphraseConfirmation, setPassphraseConfirmation] = useState('')
  const [submitError, setSubmitError] = useState<string>()
  const [isSubmitting, setIsSubmitting] = useState(false)
  const [isSubmitted, setIsSubmitted] = useState(false)

  const nodeNameError = validateNodeName(nodeName)
  const passphraseError = validateNewPassphrase(
    passphrase,
    passphraseConfirmation,
  )

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    setIsSubmitted(true)
    if (nodeNameError || passphraseError) {
      return
    }
    setIsSubmitting(true)
    setSubmitError(undefined)
    try {
      await AuthApi.setUpNode(nodeName, passphrase)
      await navigate({ to: '/login' })
    } catch (error) {
      setSubmitError(errorMessage(error))
    } finally {
      setIsSubmitting(false)
    }
  }

  return (
    <Form onSubmit={handleSubmit}>
      <Stack gap={6}>
        <TextInput
          id="setup-node"
          labelText="Node name"
          autoComplete="off"
          value={nodeName}
          onChange={(event) => setNodeName(event.target.value)}
          invalid={isSubmitted && nodeNameError !== undefined}
          invalidText={nodeNameError}
          required
        />
        <RequirementList requirements={checkNodeNameRequirements(nodeName)} />
        <PasswordInput
          id="setup-passphrase"
          labelText="Passphrase"
          helperText="Without it, you cannot read your data."
          autoComplete="new-password"
          value={passphrase}
          onChange={(event) => setPassphrase(event.target.value)}
          required
        />
        <RequirementList
          requirements={checkPassphraseRequirements(passphrase)}
        />
        <PasswordInput
          id="setup-passphrase-confirmation"
          labelText="Confirm passphrase"
          autoComplete="new-password"
          value={passphraseConfirmation}
          onChange={(event) => setPassphraseConfirmation(event.target.value)}
          invalid={isSubmitted && passphraseError !== undefined}
          invalidText={passphraseError}
          required
        />
        <RequirementList
          requirements={checkConfirmationRequirements(
            passphrase,
            passphraseConfirmation,
          )}
        />
        <FormError message={submitError} />
        <FormActions>
          <Button type="submit" disabled={isSubmitting}>
            Set up node
          </Button>
        </FormActions>
      </Stack>
    </Form>
  )
}
