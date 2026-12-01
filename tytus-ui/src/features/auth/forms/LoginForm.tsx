import { useState } from 'react'
import type { FormEvent } from 'react'
import { Button, Form, PasswordInput, Stack } from '@carbon/react'
import { useNavigate } from '@tanstack/react-router'

import { AuthApi } from '@/features/auth/auth-api'
import { errorMessage } from '@/lib/api-client'
import { FormActions } from '@/components/form/FormActions'
import { FormError } from '@/components/form/FormError'

export function LoginForm() {
  const navigate = useNavigate()
  const [passphrase, setPassphrase] = useState('')
  const [submitError, setSubmitError] = useState<string>()
  const [isSubmitting, setIsSubmitting] = useState(false)

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    setIsSubmitting(true)
    setSubmitError(undefined)
    try {
      await AuthApi.logIn(passphrase)
      await navigate({ to: '/' })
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
          id="login-passphrase"
          labelText="Passphrase"
          autoComplete="current-password"
          value={passphrase}
          onChange={(event) => setPassphrase(event.target.value)}
          required
        />
        <FormError message={submitError} />
        <FormActions>
          <Button type="submit" disabled={isSubmitting}>
            Log in
          </Button>
        </FormActions>
      </Stack>
    </Form>
  )
}
